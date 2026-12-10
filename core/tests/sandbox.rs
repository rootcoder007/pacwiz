//! The Windows sandbox end to end, through the real pacwiz binary (the launcher is pacwiz itself).
#![cfg(windows)]

use std::process::Command;

#[test]
fn appcontainer_keeps_code_in_its_lab() {
    let t = std::env::current_dir()
        .unwrap()
        .join("target")
        .join(format!("sbx-win-{}", std::process::id()));
    let (lab, home) = (t.join("lab"), t.join("home"));
    std::fs::create_dir_all(lab.join("old")).unwrap();
    std::fs::create_dir_all(home.join(".ssh")).unwrap();
    std::fs::write(home.join(".ssh").join("id"), "SECRET").unwrap();
    std::fs::write(home.join("notes.txt"), "mine").unwrap();
    // cmd.exe does not read C-runtime quoting (\"), so each word is its own argument and the
    // paths have no spaces
    let run = |net: bool, line: &str| {
        let pol = serde_json::json!({"write": [lab], "net": net}).to_string();
        let o = Command::new(env!("CARGO_BIN_EXE_pacwiz"))
            .args(["__sandbox", &pol, "--", "cmd", "/C"])
            .args(line.split(' '))
            .output()
            .unwrap();
        (
            o.status.success(),
            format!(
                "{}{}",
                String::from_utf8_lossy(&o.stdout),
                String::from_utf8_lossy(&o.stderr)
            ),
        )
    };
    let (ok, said) = run(false, &format!("echo ok> {}", lab.join("x").display()));
    assert!(ok, "the lab is writable: {said}");
    assert!(lab.join("x").exists());
    // a folder that was there before the sandbox started (R's library, a lab's lib) is writable too
    let (ok, said) = run(
        false,
        &format!("echo ok> {}", lab.join("old").join("y").display()),
    );
    assert!(
        ok,
        "a folder made before the sandbox is writable: {said}{}",
        acl(&lab.join("old"))
    );
    let _ = run(
        false,
        &format!("echo no> {}", home.join("notes.txt").display()),
    );
    assert_eq!(
        std::fs::read_to_string(home.join("notes.txt")).unwrap(),
        "mine",
        "home is not"
    );
    let (_, got) = run(
        false,
        &format!("type {}", home.join(".ssh").join("id").display()),
    );
    assert!(
        !got.contains("SECRET"),
        "outside folders are unreadable: {got:?}"
    );
    // API keys are removed by sandbox::wrap before the launcher starts (tested in sandbox.rs)
    if std::path::Path::new("C:\\Windows\\System32\\curl.exe").exists() {
        assert!(
            !run(false, "curl -s -m 10 -o NUL https://example.com").0,
            "no network without net"
        );
    }
    let _ = std::fs::remove_dir_all(&t);
}

/// A .cmd started in the sandbox gets its arguments as text: cmd.exe does not run what is in them
/// (CWE-78, the class of CVE-2024-24576), and ones it would expand are refused.
#[test]
fn batch_files_get_their_arguments_as_text() {
    let t = std::env::current_dir()
        .unwrap()
        .join("target")
        .join(format!("sbx-bat-{}", std::process::id()));
    let lab = t.join("lab");
    std::fs::create_dir_all(&lab).unwrap();
    let bat = lab.join("show.cmd");
    // %1 keeps the quotes the launcher put around the argument
    std::fs::write(&bat, "@echo off\r\necho [%1]\r\n").unwrap();
    let pol = serde_json::json!({"write": [lab], "net": false}).to_string();
    let run = |arg: &str| {
        Command::new(env!("CARGO_BIN_EXE_pacwiz"))
            .args(["__sandbox", &pol, "--"])
            .arg(&bat)
            .arg(arg)
            .current_dir(&lab)
            .output()
            .unwrap()
    };
    let o = run("a&echo PWNED>marker");
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(
        o.status.success(),
        "{out}{}",
        String::from_utf8_lossy(&o.stderr)
    );
    assert!(
        out.contains("[\"a&echo PWNED>marker\"]"),
        "one argument, as text: {out}"
    );
    assert!(!lab.join("marker").exists(), "nothing after & ran");
    let o = run("%PATH%");
    assert!(!o.status.success());
    assert!(
        String::from_utf8_lossy(&o.stderr).contains("cannot be passed safely"),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
    let _ = std::fs::remove_dir_all(&t);
}

/// A writable folder that holds a hidden or read-only one (`--here` in a folder holding pacwiz's
/// own or a credential folder) is refused before anything is granted or run.
#[test]
fn hidden_or_read_only_inside_a_writable_folder_is_refused() {
    let t = std::env::current_dir()
        .unwrap()
        .join("target")
        .join(format!("sbx-ro-{}", std::process::id()));
    for d in ["hide", "ro", "ro/lab"] {
        std::fs::create_dir_all(t.join(d)).unwrap();
    }
    for (k, inner) in [("hide", "hide"), ("ro", "ro")] {
        let mut pol = serde_json::json!({"write": [t.join("ro").join("lab"), &t], "net": false});
        pol[k] = serde_json::json!([t.join(inner)]);
        let o = Command::new(env!("CARGO_BIN_EXE_pacwiz"))
            .args(["__sandbox", &pol.to_string(), "--", "cmd", "/C"])
            .args(format!("echo no> {}", t.join("x").display()).split(' '))
            .output()
            .unwrap();
        let err = String::from_utf8_lossy(&o.stderr).to_string();
        assert!(
            !o.status.success() && err.contains("which model code may not"),
            "{k}: {err}"
        );
        assert!(!t.join("x").exists(), "{k}: nothing ran");
    }
    let _ = std::fs::remove_dir_all(&t);
}

/// What `icacls` says about a folder, for the failure message.
fn acl(p: &std::path::Path) -> String {
    Command::new("icacls")
        .arg(p)
        .output()
        .map(|o| format!("\nicacls: {}", String::from_utf8_lossy(&o.stdout)))
        .unwrap_or_default()
}

/// R inside the app container (winbox.rs gives its folders drive letters of their own).
#[test]
fn r_runs_inside_with_its_libraries() {
    if Command::new("Rscript").arg("--version").output().is_err() {
        eprintln!("skip: no Rscript");
        return;
    }
    let lab = std::env::current_dir()
        .unwrap()
        .join("target")
        .join(format!("sbx-win-r-{}", std::process::id()));
    std::fs::create_dir_all(lab.join("lib")).unwrap();
    std::fs::write(
        lab.join("t.R"),
        "cat('script ok', median(mtcars$mpg), '\\n')\n",
    )
    .unwrap();
    let pol = serde_json::json!({"write": [lab], "net": false}).to_string();
    let run = |args: &[&str]| {
        let o = Command::new(env!("CARGO_BIN_EXE_pacwiz"))
            .args(["__sandbox", &pol, "--", "Rscript"])
            .args(args)
            .env("PACWIZ_HOME", lab.join("home"))
            .env("R_LIBS", lab.join("lib"))
            .output()
            .unwrap();
        format!(
            "{}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        )
    };
    let a = run(&["-e", "library(stats); cat('R ok')"]);
    assert!(
        a.contains("R ok") && !a.contains("Error"),
        "R in the sandbox: {a}"
    );
    let b = run(&[lab.join("t.R").to_str().unwrap()]);
    assert!(b.contains("script ok 19.2"), "a script in the lab: {b}");
    let _ = std::fs::remove_dir_all(&lab);
}

/// The opt-in user sandbox (sandbox-runtime's srt-win), where CI installed it
/// (PACWIZ_TEST_WINUSER=1): code runs as the sandbox account, writes only to its lab, cannot read
/// a hidden folder or write a read-only one, and has no network of its own.
#[test]
fn windows_user_sandbox_keeps_code_in_its_lab() {
    if std::env::var("PACWIZ_TEST_WINUSER").as_deref() != Ok("1") {
        return;
    }
    let t = std::env::current_dir()
        .unwrap()
        .join("target")
        .join(format!("sbx-wu-{}", std::process::id()));
    for d in ["lab", "hide", "ro"] {
        std::fs::create_dir_all(t.join(d)).unwrap();
    }
    std::fs::write(t.join("hide").join("secret"), "SECRET").unwrap();
    let pol = serde_json::json!({
        "write": [t.join("lab")],
        "hide": [t.join("hide")],
        "ro": [t.join("ro")],
        "net": false,
    })
    .to_string();
    let run = |line: &str| {
        let o = Command::new(env!("CARGO_BIN_EXE_pacwiz"))
            .env("PACWIZ_SANDBOX", "windows-user")
            .args(["__sandbox", &pol, "--", "cmd", "/C"])
            .args(line.split(' '))
            .output()
            .unwrap();
        format!(
            "{}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        )
    };
    let who = run("whoami");
    assert!(
        who.to_lowercase().contains("srt-sandbox"),
        "runs as the sandbox account: {who}"
    );
    run(&format!("echo ok> {}", t.join("lab").join("x").display()));
    assert!(t.join("lab").join("x").exists(), "the lab is writable");
    run(&format!("echo no> {}", t.join("y").display()));
    assert!(!t.join("y").exists(), "a folder outside the lab is not");
    run(&format!("echo no> {}", t.join("ro").join("z").display()));
    assert!(
        !t.join("ro").join("z").exists(),
        "the read-only folder is not"
    );
    let got = run(&format!("type {}", t.join("hide").join("secret").display()));
    assert!(
        !got.contains("SECRET"),
        "the hidden folder is unreadable: {got}"
    );
    let got = run("curl.exe -s -m 10 -o NUL -w %{http_code} http://example.com");
    assert!(!got.contains("200"), "no network of its own: {got}");
    let _ = std::fs::remove_dir_all(&t);
}
