//! The Linux sandbox without bubblewrap (llock.rs), end to end through the real pacwiz binary:
//! the launcher is pacwiz itself. Skipped where the kernel has no Landlock.
#![cfg(target_os = "linux")]

use std::process::Command;

#[test]
fn landlock_keeps_code_in_its_lab() {
    let me = env!("CARGO_BIN_EXE_pacwiz");
    // under the build folder: the temporary folder is writable by design
    let t = std::env::current_dir()
        .unwrap()
        .join("target")
        .join(format!("sbx-ll-{}", std::process::id()));
    let (lab, home) = (t.join("lab"), t.join("home"));
    std::fs::create_dir_all(&lab).unwrap();
    std::fs::create_dir_all(home.join(".ssh")).unwrap();
    std::fs::write(home.join(".ssh/id"), "SECRET").unwrap();
    std::fs::write(home.join("notes.txt"), "mine").unwrap();
    let run = |net: bool, sh: &str| {
        let pol = serde_json::json!({"write": [lab], "hide": [home.join(".ssh")], "net": net})
            .to_string();
        let o = Command::new(me)
            .args(["__landlock", &pol, "--", "/bin/sh", "-c", sh])
            .output()
            .unwrap();
        (
            o.status.success(),
            String::from_utf8_lossy(&o.stdout).to_string(),
        )
    };
    if !run(false, "echo pacwiz-landlock-ok")
        .1
        .starts_with("pacwiz-landlock-ok")
    {
        eprintln!("no Landlock on this kernel: skipped");
        return;
    }
    let l = lab.display();
    assert!(
        run(false, &format!("echo ok > '{l}/x'")).0,
        "the lab is writable"
    );
    let notes = home.join("notes.txt");
    assert!(
        !run(false, &format!("echo no > '{}'", notes.display())).0,
        "home is not"
    );
    assert_eq!(std::fs::read_to_string(&notes).unwrap(), "mine");
    let (_, got) = run(
        false,
        &format!("cat '{}' 2>/dev/null; true", home.join(".ssh/id").display()),
    );
    assert!(!got.contains("SECRET"), "credentials are hidden: {got:?}");
    let (_, got) = run(false, &format!("cat '{}'", notes.display()));
    assert_eq!(got, "mine", "what is not hidden stays readable");
    // no internet socket without the network; one with it
    if Command::new("python3")
        .arg("-c")
        .arg("1")
        .status()
        .is_ok_and(|s| s.success())
    {
        let probe = "python3 -c 'import socket\ntry:\n socket.socket(socket.AF_INET, socket.SOCK_DGRAM); print(\"made\")\nexcept OSError as e: print(\"refused\", e.errno)'";
        assert!(run(false, probe).1.starts_with("refused"), "no network");
        assert!(
            run(true, probe).1.starts_with("made"),
            "network when allowed"
        );
    }
    let _ = std::fs::remove_dir_all(&t);
}
