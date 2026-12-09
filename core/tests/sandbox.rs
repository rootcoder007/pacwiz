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

/// What `icacls` says about a folder, for the failure message.
fn acl(p: &std::path::Path) -> String {
    Command::new("icacls")
        .arg(p)
        .output()
        .map(|o| format!("\nicacls: {}", String::from_utf8_lossy(&o.stdout)))
        .unwrap_or_default()
}

#[test]
fn r_reads_its_own_library_in_the_sandbox() {
    let Ok(o) = Command::new("Rscript")
        .args(["-e", "cat(R.home())"])
        .output()
    else {
        eprintln!("skip: no Rscript");
        return;
    };
    let rhome = std::path::PathBuf::from(String::from_utf8_lossy(&o.stdout).to_string());
    let lab = std::env::current_dir()
        .unwrap()
        .join("target")
        .join(format!("sbx-win-r-{}", std::process::id()));
    std::fs::create_dir_all(lab.join("lib")).unwrap();
    let pol = serde_json::json!({"write": [lab], "net": false}).to_string();
    let o = Command::new(env!("CARGO_BIN_EXE_pacwiz"))
        .args(["__sandbox", &pol, "--", "Rscript", "-e"])
        .arg(format!(
            "library(stats); .libPaths('{}'); cat('R ok')",
            lab.join("lib").display().to_string().replace('\\', "/")
        ))
        .env("PACWIZ_HOME", lab.join("home"))
        .output()
        .unwrap();
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    assert!(
        said.contains("R ok"),
        "R in the sandbox: {said}{}",
        acl(&rhome.join("library"))
    );
    let _ = std::fs::remove_dir_all(&lab);
}
