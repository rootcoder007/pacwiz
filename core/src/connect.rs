//! `pacwiz connect`: register `pacwiz serve` with every agent on this machine, so its tools (find,
//! help, run in the sandbox, db, vulns, licenses, names, repos...) are there in Claude Code, Codex,
//! Cursor, VS Code and Copilot, Gemini CLI and Antigravity, OpenCode, Hermes, Zed, Goose and the
//! rest. The agents, their files and each file's dialect follow REA's tested catalog (github.com/
//! morluto/rea, src/application/SupportedClients.ts and ClientConfigurationDocument.ts, MIT).
//!
//! Where the agent has a command of its own for this (`claude mcp add`, `codex mcp add`,
//! `code --add-mcp`), that is used. Otherwise its file is changed: the one entry for pacwiz, every
//! other key kept, a backup first (FILE.pacwiz-backup). A file pacwiz cannot read as plain JSON
//! (one with comments, as Zed's and VS Code's often are) is left alone, with what to add printed.
//! The command written is this program's absolute path (apps started from a dock or menu do not
//! see your shell's PATH), or `pacwiz` with --use-path.

use serde_json::{json, Value};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dialect {
    /// "mcpServers": {"pacwiz": {"command", "args"}}
    Json,
    /// as Json, with "type": "stdio" (VS Code under "servers", Copilot CLI, OMP, Pi)
    Stdio,
    /// Copilot CLI: stdio, and "tools": ["*"]
    Copilot,
    /// Command Code: "transport": "stdio"
    Transport,
    /// OpenCode, Kilo, ZCode, fx: {"type": "local", "command": [...], "enabled": true}
    Local,
    /// Codex and Grok Build: [mcp_servers.pacwiz] in TOML
    Toml,
    /// Mistral Vibe: [[mcp_servers]] rows in TOML
    TomlRows,
    /// Hermes: mcp_servers in YAML
    Hermes,
    /// Goose: extensions in YAML
    Goose,
}

pub struct Agent {
    pub id: &'static str,
    pub name: &'static str,
    pub dialect: Dialect,
    /// the key servers sit under, for the JSON dialects
    pub key: &'static str,
    /// the file, relative to home, on Linux, macOS and Windows ("{appdata}" for %APPDATA%,
    /// "{config}" for $XDG_CONFIG_HOME or ~/.config)
    pub file: [&'static str; 3],
    /// the agent's own command for this, if it has one
    pub cli: Option<&'static str>,
}

const fn a(
    id: &'static str,
    name: &'static str,
    dialect: Dialect,
    key: &'static str,
    file: [&'static str; 3],
) -> Agent {
    Agent {
        id,
        name,
        dialect,
        key,
        file,
        cli: None,
    }
}

use Dialect::*;

/// From REA's catalog: ids, names, files on Linux, macOS and Windows, and dialects.
pub const AGENTS: &[Agent] = &[
    Agent { cli: Some("claude"), ..a("claude_code", "Claude Code", Json, "mcpServers", [".claude.json", ".claude.json", ".claude.json"]) },
    a("claude_desktop", "Claude Desktop", Json, "mcpServers", ["{config}/Claude/claude_desktop_config.json", "Library/Application Support/Claude/claude_desktop_config.json", "{appdata}/Claude/claude_desktop_config.json"]),
    Agent { cli: Some("codex"), ..a("codex", "Codex", Toml, "mcp_servers", [".codex/config.toml", ".codex/config.toml", ".codex/config.toml"]) },
    a("cursor", "Cursor", Json, "mcpServers", [".cursor/mcp.json", ".cursor/mcp.json", ".cursor/mcp.json"]),
    Agent { cli: Some("code"), ..a("vscode", "VS Code (and Copilot in it)", Stdio, "servers", ["{config}/Code/User/mcp.json", "Library/Application Support/Code/User/mcp.json", "{appdata}/Code/User/mcp.json"]) },
    a("copilot_cli", "GitHub Copilot CLI", Copilot, "mcpServers", [".copilot/mcp-config.json", ".copilot/mcp-config.json", ".copilot/mcp-config.json"]),
    a("gemini_cli", "Gemini CLI", Json, "mcpServers", [".gemini/settings.json", ".gemini/settings.json", ".gemini/settings.json"]),
    a("antigravity", "Antigravity", Json, "mcpServers", [".gemini/config/mcp_config.json", ".gemini/config/mcp_config.json", ".gemini/config/mcp_config.json"]),
    a("opencode", "OpenCode", Local, "mcp", ["{config}/opencode/opencode.json", ".config/opencode/opencode.json", ".config/opencode/opencode.json"]),
    a("hermes", "Hermes", Hermes, "mcp_servers", [".hermes/config.yaml", ".hermes/config.yaml", "AppData/Local/hermes/config.yaml"]),
    a("windsurf", "Windsurf and Devin", Json, "mcpServers", ["{config}/devin/mcp_config.json", ".config/devin/mcp_config.json", "{appdata}/devin/mcp_config.json"]),
    a("cline", "Cline CLI", Json, "mcpServers", [".cline/data/settings/cline_mcp_settings.json", ".cline/data/settings/cline_mcp_settings.json", ".cline/data/settings/cline_mcp_settings.json"]),
    a("cline_vscode", "Cline in VS Code", Json, "mcpServers", ["{config}/Code/User/globalStorage/saoudrizwan.claude-dev/settings/cline_mcp_settings.json", "Library/Application Support/Code/User/globalStorage/saoudrizwan.claude-dev/settings/cline_mcp_settings.json", "{appdata}/Code/User/globalStorage/saoudrizwan.claude-dev/settings/cline_mcp_settings.json"]),
    a("cline_cursor", "Cline in Cursor", Json, "mcpServers", ["{config}/Cursor/User/globalStorage/saoudrizwan.claude-dev/settings/cline_mcp_settings.json", "Library/Application Support/Cursor/User/globalStorage/saoudrizwan.claude-dev/settings/cline_mcp_settings.json", "{appdata}/Cursor/User/globalStorage/saoudrizwan.claude-dev/settings/cline_mcp_settings.json"]),
    a("zed", "Zed", Json, "context_servers", ["{config}/zed/settings.json", ".config/zed/settings.json", "{appdata}/Zed/settings.json"]),
    a("goose", "Goose", Goose, "extensions", ["{config}/goose/config.yaml", ".config/goose/config.yaml", "{appdata}/Block/goose/config/config.yaml"]),
    a("kiro", "Kiro", Json, "mcpServers", [".kiro/settings/mcp.json", ".kiro/settings/mcp.json", ".kiro/settings/mcp.json"]),
    a("qwen_code", "Qwen Code", Json, "mcpServers", [".qwen/settings.json", ".qwen/settings.json", ".qwen/settings.json"]),
    a("trae", "Trae", Json, "mcpServers", ["{config}/Trae/User/mcp.json", "Library/Application Support/Trae/User/mcp.json", "{appdata}/Trae/User/mcp.json"]),
    a("junie", "Junie", Json, "mcpServers", [".junie/mcp/mcp.json", ".junie/mcp/mcp.json", ".junie/mcp/mcp.json"]),
    a("droid", "Factory Droid", Json, "mcpServers", [".factory/mcp.json", ".factory/mcp.json", ".factory/mcp.json"]),
    a("amp", "Amp", Json, "amp.mcpServers", ["{config}/amp/settings.json", ".config/amp/settings.json", ".config/amp/settings.json"]),
    a("kilo", "Kilo Code", Local, "mcp", ["{config}/kilo/kilo.json", ".config/kilo/kilo.json", ".config/kilo/kilo.json"]),
    a("zcode", "ZCode", Local, "mcp", [".zcode/cli/config.json", ".zcode/cli/config.json", ".zcode/cli/config.json"]),
    a("grok_build", "Grok Build", Toml, "mcp_servers", [".grok/config.toml", ".grok/config.toml", ".grok/config.toml"]),
    a("vibe", "Mistral Vibe", TomlRows, "mcp_servers", [".vibe/config.toml", ".vibe/config.toml", ".vibe/config.toml"]),
    a("codebuddy", "CodeBuddy", Json, "mcpServers", [".codebuddy/mcp.json", ".codebuddy/mcp.json", ".codebuddy/mcp.json"]),
    a("workbuddy", "WorkBuddy", Json, "mcpServers", [".workbuddy/mcp.json", ".workbuddy/mcp.json", ".workbuddy/mcp.json"]),
    a("qoder", "Qoder", Json, "mcpServers", [".qoder/settings.json", ".qoder/settings.json", ".qoder/settings.json"]),
    a("commandcode", "Command Code", Transport, "mcpServers", [".commandcode/mcp.json", ".commandcode/mcp.json", ".commandcode/mcp.json"]),
    a("kimi", "Kimi Code", Json, "mcpServers", [".kimi-code/mcp.json", ".kimi-code/mcp.json", ".kimi-code/mcp.json"]),
    a("lm_studio", "LM Studio", Json, "mcpServers", [".lmstudio/mcp.json", ".lmstudio/mcp.json", ".lmstudio/mcp.json"]),
    a("omp", "OMP", Stdio, "mcpServers", [".omp/agent/mcp.json", ".omp/agent/mcp.json", ".omp/agent/mcp.json"]),
    a("pi", "Pi", Stdio, "mcpServers", [".pi/agent/mcp.json", ".pi/agent/mcp.json", ".pi/agent/mcp.json"]),
    a("mastracode", "Mastra Code", Json, "mcpServers", [".mastracode/mcp.json", ".mastracode/mcp.json", ".mastracode/mcp.json"]),
    a("freebuff", "FreeBuff", Json, "mcpServers", [".agents/mcp.json", ".agents/mcp.json", ".agents/mcp.json"]),
    a("mcporter", "MCPorter", Json, "mcpServers", [".mcporter/mcporter.json", ".mcporter/mcporter.json", ".mcporter/mcporter.json"]),
];

fn os_index() -> usize {
    if cfg!(target_os = "macos") {
        1
    } else if cfg!(windows) {
        2
    } else {
        0
    }
}

pub fn file(agent: &Agent, home: &Path) -> PathBuf {
    let f = agent.file[os_index()];
    if let Some(rest) = f.strip_prefix("{appdata}/") {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join("AppData/Roaming"));
        return base.join(rest);
    }
    if let Some(rest) = f.strip_prefix("{config}/") {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".config"));
        return base.join(rest);
    }
    home.join(f)
}

/// Is the agent on this machine: its folder there, or its command on PATH.
pub fn present(agent: &Agent, home: &Path) -> bool {
    let f = file(agent, home);
    f.exists()
        || f.parent().is_some_and(|p| p.is_dir() && p != home)
        || agent.cli.is_some_and(crate::prov::on_path)
}

/// The entry for pacwiz in this dialect (the JSON ones).
pub fn entry(d: Dialect, cmd: &str) -> Value {
    match d {
        Stdio => json!({"type": "stdio", "command": cmd, "args": ["serve"]}),
        Copilot => json!({"type": "stdio", "command": cmd, "args": ["serve"], "tools": ["*"]}),
        Transport => json!({"transport": "stdio", "command": cmd, "args": ["serve"]}),
        Local => json!({"type": "local", "command": [cmd, "serve"], "enabled": true}),
        _ => json!({"command": cmd, "args": ["serve"]}),
    }
}

/// What is there now: Some(true) registered, Some(false) not, None the file cannot be read as its
/// dialect (comments in JSON, say).
pub fn registered(agent: &Agent, home: &Path) -> Option<bool> {
    let f = file(agent, home);
    let Ok(t) = std::fs::read_to_string(&f) else {
        return Some(false);
    };
    match agent.dialect {
        Toml => Some(t.contains("[mcp_servers.pacwiz]")),
        TomlRows => Some(t.lines().any(|l| l.trim() == "name = \"pacwiz\"")),
        Hermes | Goose => Some(yaml_has(&t, agent.key)),
        _ => {
            let v: Value = if t.trim().is_empty() {
                json!({})
            } else {
                serde_json::from_str(&t).ok()?
            };
            Some(v.get(agent.key).and_then(|s| s.get("pacwiz")).is_some())
        }
    }
}

/// Under the top-level `key:`, a `  pacwiz:` entry.
fn yaml_has(t: &str, key: &str) -> bool {
    let mut on = false;
    for l in t.lines() {
        if !l.starts_with(' ') && !l.starts_with('#') && !l.trim().is_empty() {
            on = l.trim_end() == format!("{key}:");
        } else if on && l.trim_start().starts_with("pacwiz:") && l.len() - l.trim_start().len() == 2
        {
            return true;
        }
    }
    false
}

fn backup(f: &Path) -> Result<(), String> {
    if f.exists() {
        let b = PathBuf::from(format!("{}.pacwiz-backup", f.display()));
        std::fs::copy(f, &b).map_err(|e| format!("{}: {e}", b.display()))?;
    }
    Ok(())
}

fn write(f: &Path, t: &str) -> Result<(), String> {
    // a config kept as a link (dotfiles) stays one: the file it points to is written
    let f = &if std::fs::symlink_metadata(f).is_ok_and(|m| m.file_type().is_symlink()) {
        // a link to a file not made yet (a fresh dotfiles checkout) cannot be canonicalized:
        // its target, read relative to the link's folder, is made
        match std::fs::canonicalize(f) {
            Ok(p) => p,
            Err(_) => {
                let t = std::fs::read_link(f).map_err(|e| format!("{}: {e}", f.display()))?;
                f.parent().map_or(t.clone(), |p| p.join(&t))
            }
        }
    } else {
        f.to_path_buf()
    };
    if let Some(p) = f.parent() {
        std::fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    backup(f)?;
    // through a temporary file: the agent never reads a half-written file. It is made new with
    // the config's own mode (0600 for a new one): these files hold API keys, and a rename must
    // not leave them readable by others (CWE-732)
    let tmp = f.with_extension("pacwiz-tmp");
    let _ = std::fs::remove_file(&tmp);
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    let mode = {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        let m = std::fs::metadata(f).map_or(0o600, |m| m.permissions().mode() & 0o777);
        o.mode(m);
        m
    };
    let mut w = o
        .open(&tmp)
        .map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::io::Write::write_all(&mut w, t.as_bytes())
        .map_err(|e| format!("{}: {e}", tmp.display()))?;
    // the umask may have taken bits the original had
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = w.set_permissions(std::fs::Permissions::from_mode(mode));
    }
    drop(w);
    std::fs::rename(&tmp, f).map_err(|e| format!("{}: {e}", f.display()))
}

/// The text of the file with pacwiz added (add) or taken out (!add).
pub fn edited(agent: &Agent, old: &str, cmd: &str, add: bool) -> Result<String, String> {
    let q = |s: &str| serde_json::to_string(s).unwrap_or_default(); // a TOML and YAML string too
    match agent.dialect {
        Toml => {
            let block = format!(
                "\n\n[mcp_servers.pacwiz]\ncommand = {}\nargs = [\"serve\"]\n",
                q(cmd)
            );
            Ok(if add {
                if old.contains("[mcp_servers.pacwiz]") {
                    old.to_string()
                } else {
                    format!("{}{block}", old.trim_end_matches('\n')) + ""
                }
            } else {
                drop_toml_table(old, "[mcp_servers.pacwiz]")
            })
        }
        TomlRows => {
            let row = format!("\n[[mcp_servers]]\nname = \"pacwiz\"\ntransport = \"stdio\"\ncommand = {}\nargs = [\"serve\"]\n", q(cmd));
            Ok(if add {
                if old.lines().any(|l| l.trim() == "name = \"pacwiz\"") {
                    old.to_string()
                } else {
                    format!("{}{row}", old.trim_end_matches('\n'))
                }
            } else {
                drop_toml_row(old)
            })
        }
        Hermes | Goose => {
            let body = if agent.dialect == Hermes {
                format!(
                    "  pacwiz:\n    command: {}\n    args: [serve]\n    enabled: true\n",
                    q(cmd)
                )
            } else {
                format!("  pacwiz:\n    type: stdio\n    cmd: {}\n    args: [serve]\n    name: pacwiz\n    description: pacwiz's tools, in its sandbox\n    envs: {{}}\n    enabled: true\n", q(cmd))
            };
            if !add {
                return Ok(drop_yaml_entry(old, agent.key));
            }
            if yaml_has(old, agent.key) {
                return Ok(old.to_string());
            }
            let head = format!("{}:", agent.key);
            let mut out = String::new();
            let mut done = false;
            for l in old.split_inclusive('\n') {
                let t = l.trim_end();
                if !done && (t == head || t == format!("{head} {{}}")) {
                    out.push_str(&head);
                    out.push('\n');
                    out.push_str(&body);
                    done = true;
                } else {
                    out.push_str(l);
                }
            }
            if !done {
                if !out.is_empty() && !out.ends_with('\n') {
                    out.push('\n');
                }
                out.push_str(&head);
                out.push('\n');
                out.push_str(&body);
            }
            Ok(out)
        }
        d => {
            let mut v: Value = if old.trim().is_empty() {
                json!({})
            } else {
                serde_json::from_str(old)
                    .map_err(|e| format!("not plain JSON ({e}), so left as it is"))?
            };
            let o = v
                .as_object_mut()
                .ok_or("not a JSON object, so left as it is")?;
            let servers = o.entry(agent.key).or_insert_with(|| json!({}));
            let s = servers
                .as_object_mut()
                .ok_or_else(|| format!("{} is not an object, so left as it is", agent.key))?;
            if add {
                s.insert("pacwiz".into(), entry(d, cmd));
            } else {
                s.remove("pacwiz");
            }
            serde_json::to_string_pretty(&v)
                .map(|t| t + "\n")
                .map_err(|e| e.to_string())
        }
    }
}

fn drop_toml_table(t: &str, head: &str) -> String {
    let mut out = String::new();
    let mut skip = false;
    for l in t.split_inclusive('\n') {
        let s = l.trim();
        if s.starts_with('[') {
            skip = s == head;
        }
        if !skip {
            out.push_str(l);
        }
    }
    out
}

fn drop_toml_row(t: &str) -> String {
    // the [[mcp_servers]] row whose name is pacwiz
    let mut rows: Vec<String> = vec![String::new()];
    for l in t.split_inclusive('\n') {
        if l.trim().starts_with('[') {
            rows.push(String::new());
        }
        rows.last_mut().unwrap().push_str(l);
    }
    rows.into_iter()
        .filter(|r| {
            !(r.trim_start().starts_with("[[mcp_servers]]")
                && r.lines().any(|l| l.trim() == "name = \"pacwiz\""))
        })
        .collect()
}

fn drop_yaml_entry(t: &str, key: &str) -> String {
    let mut out = String::new();
    let (mut on, mut skip) = (false, false);
    for l in t.split_inclusive('\n') {
        let ind = l.len() - l.trim_start().len();
        if !l.starts_with(' ') && !l.trim().is_empty() {
            on = l.trim_end() == format!("{key}:");
            skip = false;
        } else if on && ind == 2 && !l.trim().is_empty() {
            skip = l.trim_start().starts_with("pacwiz:");
        }
        if !skip {
            out.push_str(l);
        }
    }
    out
}

/// The command written into the agents' settings.
pub fn command(use_path: bool) -> String {
    if use_path {
        return "pacwiz".into();
    }
    std::env::current_exe()
        .ok()
        .and_then(|p| std::fs::canonicalize(p).ok())
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "pacwiz".into())
}

/// Add (or remove) pacwiz for one agent; Ok says what was done.
pub fn apply(
    agent: &Agent,
    home: &Path,
    cmd: &str,
    add: bool,
    dry: bool,
) -> Result<String, String> {
    let f = file(agent, home);
    // the agent's own command, where it has one
    if let Some(c) = agent.cli.filter(|c| crate::prov::on_path(c)) {
        let argv: Vec<String> = match (c, add) {
            ("claude", true) => vec![
                "mcp", "add", "--scope", "user", "pacwiz", "--", cmd, "serve",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            ("claude", false) => vec!["mcp", "remove", "--scope", "user", "pacwiz"]
                .into_iter()
                .map(String::from)
                .collect(),
            ("codex", true) => vec!["mcp", "add", "pacwiz", "--", cmd, "serve"]
                .into_iter()
                .map(String::from)
                .collect(),
            ("codex", false) => vec!["mcp", "remove", "pacwiz"]
                .into_iter()
                .map(String::from)
                .collect(),
            ("code", true) => vec![
                "--add-mcp".to_string(),
                json!({"name": "pacwiz", "type": "stdio", "command": cmd, "args": ["serve"]})
                    .to_string(),
            ],
            _ => vec![],
        };
        if !argv.is_empty() {
            if dry {
                return Ok(format!("would run: {c} {}", argv.join(" ")));
            }
            let o = std::process::Command::new(c)
                .args(&argv)
                .output()
                .map_err(|e| format!("{c}: {e}"))?;
            return if o.status.success() {
                Ok(format!(
                    "{c} {}",
                    argv.iter().take(2).cloned().collect::<Vec<_>>().join(" ")
                ))
            } else {
                Err(format!(
                    "{c} said: {}",
                    String::from_utf8_lossy(&o.stderr).trim()
                ))
            };
        }
    }
    let old = std::fs::read_to_string(&f).unwrap_or_default();
    let new = edited(agent, &old, cmd, add).map_err(|e| {
        let hint = match agent.dialect {
            Hermes | Goose | Toml | TomlRows => String::new(),
            d => format!(
                "; add by hand under \"{}\": \"pacwiz\": {}",
                agent.key,
                entry(d, cmd)
            ),
        };
        format!("{}: {e}{hint}", f.display())
    })?;
    if new == old {
        return Ok(if add {
            "already there".into()
        } else {
            "was not there".into()
        });
    }
    if dry {
        return Ok(format!("would change {}", f.display()));
    }
    write(&f, &new)?;
    Ok(format!(
        "{} {}",
        if add { "added to" } else { "removed from" },
        f.display()
    ))
}

fn home() -> PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_default()
}

/// `pacwiz connect [AGENT... | all] [--use-path] [--dry-run]`, `pacwiz connect remove AGENT...`
pub fn cli(args: &[String]) -> Result<String, String> {
    let h = home();
    let flag = |f: &str| args.iter().any(|a| a == f);
    let names: Vec<&str> = args
        .iter()
        .map(String::as_str)
        .filter(|a| !a.starts_with("--"))
        .collect();
    let (add, names) = match names.first() {
        Some(&"remove") => (false, &names[1..]),
        _ => (true, &names[..]),
    };
    let cmd = command(flag("--use-path"));
    if names.is_empty() && add {
        // the list
        let mut s = format!("pacwiz for other agents: `pacwiz connect all`, or name them. The command written: {cmd}\n\n");
        for a in AGENTS {
            if !present(a, &h) {
                continue;
            }
            let st = match registered(a, &h) {
                Some(true) => "connected",
                Some(false) => "not connected",
                None => "its file is not plain JSON: see `pacwiz connect` for it",
            };
            s += &format!("  {:<14} {:<28} {st}\n", a.id, a.name);
        }
        let missing: Vec<&str> = AGENTS
            .iter()
            .filter(|a| !present(a, &h))
            .map(|a| a.id)
            .collect();
        s += &format!("\nnot found here: {}\n", missing.join(", "));
        return Ok(s);
    }
    let pick: Vec<&Agent> = if names == ["all"] {
        AGENTS.iter().filter(|a| present(a, &h)).collect()
    } else {
        let mut v = vec![];
        for n in names {
            v.push(AGENTS.iter().find(|a| a.id == *n).ok_or_else(|| {
                format!(
                    "{n}: not an agent pacwiz knows; these are: {}",
                    AGENTS.iter().map(|a| a.id).collect::<Vec<_>>().join(", ")
                )
            })?);
        }
        v
    };
    let mut out = String::new();
    for a in pick {
        match apply(a, &h, &cmd, add, flag("--dry-run")) {
            Ok(t) => out += &format!("  ✓ {:<28} {t}\n", a.name),
            Err(e) => out += &format!("  ✗ {:<28} {e}\n", a.name),
        }
    }
    if add {
        out += "\nRestart each agent to load pacwiz. `pacwiz connect remove AGENT` takes it out again.\n";
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn a_config_keeps_its_mode_and_its_link() {
        use std::os::unix::fs::PermissionsExt;
        let d = crate::sys::private_temp_dir("pacwiz-test-connect").unwrap();
        let real = d.join("real.json");
        std::fs::write(&real, "{}").unwrap();
        std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o600)).unwrap();
        let link = d.join("config.json");
        std::os::unix::fs::symlink(&real, &link).unwrap();
        write(&link, "{\"a\":1}").unwrap();
        assert!(std::fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink());
        assert_eq!(std::fs::read_to_string(&real).unwrap(), "{\"a\":1}");
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&real), 0o600);
        // a link to a file not there yet: the target is made, the link kept
        let dl = d.join("dangling.json");
        std::os::unix::fs::symlink("dots/later.json", &dl).unwrap();
        write(&dl, "{}").unwrap();
        assert_eq!(
            std::fs::read_to_string(d.join("dots/later.json")).unwrap(),
            "{}"
        );
        assert!(std::fs::symlink_metadata(&dl)
            .unwrap()
            .file_type()
            .is_symlink());
        let new = d.join("sub").join("new.json");
        write(&new, "{}").unwrap();
        assert_eq!(mode(&new), 0o600, "a new config is yours only");
        std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o640)).unwrap();
        write(&real, "{}").unwrap();
        assert_eq!(mode(&real), 0o640, "the original's mode is kept");
        let _ = std::fs::remove_dir_all(&d);
    }

    fn agent(id: &str) -> &'static Agent {
        AGENTS.iter().find(|a| a.id == id).unwrap()
    }

    #[test]
    fn json_dialects_keep_everything_else_and_take_their_shape() {
        let old = r#"{"theme": "dark", "mcpServers": {"other": {"command": "x"}}}"#;
        let t = edited(agent("cursor"), old, "/opt/pacwiz", true).unwrap();
        let v: Value = serde_json::from_str(&t).unwrap();
        assert_eq!(v["theme"], "dark");
        assert_eq!(v["mcpServers"]["other"]["command"], "x");
        assert_eq!(
            v["mcpServers"]["pacwiz"],
            json!({"command": "/opt/pacwiz", "args": ["serve"]})
        );
        let back = edited(agent("cursor"), &t, "/opt/pacwiz", false).unwrap();
        let v: Value = serde_json::from_str(&back).unwrap();
        assert!(
            v["mcpServers"].get("pacwiz").is_none() && v["mcpServers"]["other"]["command"] == "x"
        );
        // VS Code: "servers" and stdio; OpenCode: "mcp" and a local command list; Copilot: tools
        let v: Value =
            serde_json::from_str(&edited(agent("vscode"), "", "p", true).unwrap()).unwrap();
        assert_eq!(v["servers"]["pacwiz"]["type"], "stdio");
        let v: Value =
            serde_json::from_str(&edited(agent("opencode"), "{}", "p", true).unwrap()).unwrap();
        assert_eq!(
            v["mcp"]["pacwiz"],
            json!({"type": "local", "command": ["p", "serve"], "enabled": true})
        );
        let v: Value =
            serde_json::from_str(&edited(agent("copilot_cli"), "", "p", true).unwrap()).unwrap();
        assert_eq!(v["mcpServers"]["pacwiz"]["tools"], json!(["*"]));
        let v: Value =
            serde_json::from_str(&edited(agent("zed"), "{}", "p", true).unwrap()).unwrap();
        assert!(v["context_servers"]["pacwiz"].is_object());
        // a file with comments is left alone
        assert!(edited(agent("zed"), "// my settings\n{}", "p", true).is_err());
    }

    #[test]
    fn toml_and_yaml_get_one_entry_and_lose_only_it() {
        let codex = "model = \"o4\"\n\n[mcp_servers.other]\ncommand = \"x\"\n";
        let t = edited(agent("codex"), codex, "/opt/pacwiz", true).unwrap();
        assert!(
            t.contains("[mcp_servers.pacwiz]\ncommand = \"/opt/pacwiz\"\nargs = [\"serve\"]")
                && t.contains("[mcp_servers.other]")
        );
        assert_eq!(
            edited(agent("codex"), &t, "x", true).unwrap(),
            t,
            "twice changes nothing"
        );
        let back = edited(agent("codex"), &t, "x", false).unwrap();
        assert!(!back.contains("pacwiz") && back.contains("[mcp_servers.other]\ncommand = \"x\""));
        let vibe = edited(agent("vibe"), "x = 1\n", "p", true).unwrap();
        assert!(vibe.contains("[[mcp_servers]]\nname = \"pacwiz\""));
        assert!(!edited(agent("vibe"), &vibe, "p", false)
            .unwrap()
            .contains("pacwiz"));
        let hermes = "model: x\nmcp_servers:\n  other:\n    command: y\nlog: info\n";
        let t = edited(agent("hermes"), hermes, "/opt/pacwiz", true).unwrap();
        assert!(
            t.contains("mcp_servers:\n  pacwiz:\n    command: \"/opt/pacwiz\"\n    args: [serve]")
                && t.contains("  other:\n    command: y\nlog: info")
        );
        assert!(yaml_has(&t, "mcp_servers"));
        let back = edited(agent("hermes"), &t, "x", false).unwrap();
        assert_eq!(back, hermes);
        let goose = edited(agent("goose"), "extensions: {}\n", "p", true).unwrap();
        assert!(goose.starts_with("extensions:\n  pacwiz:\n    type: stdio\n    cmd: \"p\""));
        let none = edited(agent("goose"), "", "p", true).unwrap();
        assert!(none.starts_with("extensions:\n  pacwiz:"));
    }

    #[test]
    fn files_follow_each_system() {
        let h = Path::new("/home/u");
        let f = file(agent("cursor"), h);
        assert_eq!(f, h.join(".cursor/mcp.json"));
        assert!(AGENTS.iter().all(|a| !a.file.iter().any(|f| f.is_empty())));
        let ids: std::collections::BTreeSet<_> = AGENTS.iter().map(|a| a.id).collect();
        assert_eq!(ids.len(), AGENTS.len(), "ids are unique");
    }
}
