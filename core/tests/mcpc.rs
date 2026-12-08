//! pacwiz as an MCP client, end to end: a second pacwiz (`pacwiz serve`) is the other server, and
//! `pacwiz call` reaches its tools as self-TOOL.
use std::process::Command;

#[test]
fn another_servers_tools_are_called_through_pacwiz() {
    let me = env!("CARGO_BIN_EXE_pacwiz");
    let home = std::env::temp_dir().join(format!("pacwiz-mcpc-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    let run = |args: &[&str]| {
        let o = Command::new(me)
            .args(args)
            .env("PACWIZ_HOME", &home)
            .env("PACWIZ_APPROVALS", "off")
            .output()
            .unwrap();
        String::from_utf8_lossy(&o.stdout).to_string() + &String::from_utf8_lossy(&o.stderr)
    };
    assert!(run(&["mcp", "add", "self", "--", me, "serve"]).contains("added self"));
    assert!(run(&["mcp", "list"]).contains("self"));
    let out = run(&["call", "self-skill", r#"{"name": "none-such"}"#]);
    assert!(out.contains("\"text\""), "{out}");
    assert!(!out.contains("no tool"), "{out}");
    let _ = std::fs::remove_dir_all(&home);
}
