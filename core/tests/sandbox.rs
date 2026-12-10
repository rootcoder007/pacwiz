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

/// With a writable folder that holds hidden and read-only ones (`--here` in the home folder),
/// the hidden one cannot be read and the read-only one cannot be written; the rest can.
#[test]
fn hidden_and_read_only_inside_a_writable_folder() {
    let t = std::env::current_dir()
        .unwrap()
        .join("target")
        .join(format!("sbx-ro-{}", std::process::id()));
    for d in ["hide", "ro", "ro/lab"] {
        std::fs::create_dir_all(t.join(d)).unwrap();
    }
    std::fs::write(t.join("hide").join("secret"), "SECRET").unwrap();
    let pol = serde_json::json!({
        "write": [t.join("ro").join("lab"), &t],
        "hide": [t.join("hide")],
        "ro": [t.join("ro")],
        "net": false,
    })
    .to_string();
    let run = |line: &str| {
        let o = Command::new(env!("CARGO_BIN_EXE_pacwiz"))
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
    run(&format!("echo ok> {}", t.join("x").display()));
    assert!(t.join("x").exists(), "the writable folder is writable");
    run(&format!("echo no> {}", t.join("ro").join("y").display()));
    assert!(
        !t.join("ro").join("y").exists(),
        "the read-only folder is not"
    );
    run(&format!(
        "echo ok> {}",
        t.join("ro").join("lab").join("z").display()
    ));
    assert!(
        t.join("ro").join("lab").join("z").exists(),
        "the lab inside it is"
    );
    let got = run(&format!("type {}", t.join("hide").join("secret").display()));
    assert!(
        !got.contains("SECRET"),
        "the hidden folder is unreadable: {got}"
    );
    let _ = std::fs::remove_dir_all(&t);
}

/// A folder given for one launch (`--here`) is writable during it and not after: the container's
/// SID is shared by every launch, so its grant is taken back when the launch ends.
#[test]
fn here_folders_are_writable_only_during_their_launch() {
    let t = std::env::current_dir()
        .unwrap()
        .join("target")
        .join(format!("sbx-held-{}", std::process::id()));
    let (lab, here) = (t.join("lab"), t.join("here"));
    std::fs::create_dir_all(&lab).unwrap();
    std::fs::create_dir_all(&here).unwrap();
    let run = |write: serde_json::Value, line: &str| {
        let pol = serde_json::json!({"write": write, "net": false}).to_string();
        Command::new(env!("CARGO_BIN_EXE_pacwiz"))
            .args(["__sandbox", &pol, "--", "cmd", "/C"])
            .args(line.split(' '))
            .output()
            .unwrap()
    };
    run(
        serde_json::json!([lab, here]),
        &format!("echo ok> {}", here.join("a").display()),
    );
    assert!(
        here.join("a").exists(),
        "writable during its launch{}",
        acl(&here)
    );
    run(
        serde_json::json!([lab]),
        &format!("echo no> {}", here.join("b").display()),
    );
    assert!(!here.join("b").exists(), "not after it{}", acl(&here));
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
