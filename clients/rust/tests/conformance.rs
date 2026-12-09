//! Conformance checks shared by every client. Skipped when the pacwiz program is missing.

use pacwiz::{aye, Client};

fn home() {
    let d = std::env::temp_dir().join(format!("jz-rs-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::env::set_var("PACWIZ_HOME", &d);
}

#[test]
fn conformance_and_que() {
    home();
    let Ok(mut j) = Client::start(false) else {
        eprintln!("skip: pacwiz program not found");
        return;
    };
    assert_eq!(
        j.tools().unwrap(),
        [
            "find",
            "help",
            "run",
            "names",
            "db",
            "licenses",
            "vulns",
            "skill",
            "updates",
            "repos",
            "remember",
            "permission"
        ]
    );
    let r = j.run("cat(6 * 7)").unwrap();
    assert_eq!((r.text.as_str(), r.is_error), ("42", false));
    let e = j.run("stop('boom')").unwrap();
    assert!(e.is_error && e.text.contains("boom"));
    assert!(j.install(&["x"]).unwrap().is_error);
    assert_eq!(
        j.run("cat('é ✓ \"q\" \\\\ \\n')").unwrap().text,
        "é ✓ \"q\" \\"
    );
    drop(j);

    let f = std::env::temp_dir().join(format!("jz-rs-mock-{}.json", std::process::id()));
    std::fs::write(
        &f,
        r#"[{"calls":[{"name":"run","args":{"code":"cat(1)"}}]},{"text":"done"}]"#,
    )
    .unwrap();
    std::env::set_var("PACWIZ_MOCK", &f);
    let a = aye("x", Some("mock"), false).unwrap();
    assert_eq!(a["answer"], "done");
    assert_eq!(a["steps"], 2);
}
