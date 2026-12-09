//! `pacwiz import`, end to end, against a home folder made up for the test: what Gemini CLI and
//! Antigravity keep in ~/.gemini (formats from their documentation) is found and offered.
use std::process::Command;

#[test]
fn finds_gemini_cli_and_antigravity() {
    let me = env!("CARGO_BIN_EXE_pacwiz");
    let base = std::env::temp_dir().join(format!("pacwiz-import-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let (h, proj) = (base.join("home"), base.join("proj"));
    let w = |p: std::path::PathBuf, s: &str| {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, s).unwrap();
    };
    w(h.join(".gemini/GEMINI.md"), "Answer in metric units.\n");
    w(
        h.join(".gemini/.env"),
        "GEMINI_API_KEY=AIzaTestKeyForPacwiz0123456789abcdef\n",
    );
    w(
        h.join(".gemini/settings.json"),
        r#"{"mcpServers": {"gfiles": {"command": "npx", "args": ["files-mcp"]}, "web": {"httpUrl": "https://example.com/mcp"}}}"#,
    );
    w(
        h.join(".gemini/config/mcp_config.json"),
        r#"{"mcpServers": {"sqlite-explorer": {"command": "node", "args": ["/usr/local/bin/sqlite-mcp-server.js"], "env": {"SQLITE_DB_PATH": "/var/data/app.db"}}, "remote": {"serverUrl": "https://api.example.com/mcp/"}}}"#,
    );
    w(
        proj.join(".agents/mcp_config.json"),
        r#"{"mcpServers": {"projtool": {"command": "uvx", "args": ["proj-mcp"]}}}"#,
    );
    let o = Command::new(me)
        .arg("import")
        .current_dir(&proj)
        .env("HOME", &h)
        .env("USERPROFILE", &h)
        .env("PACWIZ_HOME", base.join("pacwiz"))
        .env_remove("PACWIZ_MODEL")
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&o.stdout).to_string();
    for want in [
        "gemini-GEMINI",
        "GEMINI_API_KEY",
        "gfiles",
        "sqlite_explorer",
        "projtool",
        "Antigravity",
        "Gemini CLI",
    ] {
        assert!(out.contains(want), "missing {want} in:\n{out}");
    }
    // remote servers pacwiz cannot start are not offered, and key values are never printed
    for not in ["https://", "AIzaTestKey"] {
        assert!(!out.contains(not), "{not} shown in:\n{out}");
    }
    let _ = std::fs::remove_dir_all(&base);
}
