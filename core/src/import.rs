//! Bring over what other agents already know: Claude Code, Codex, Hermes Agent, Cursor, OpenCode,
//! Gemini CLI and Antigravity.
//!
//! - memories: ~/.claude/CLAUDE.md, ~/.codex/AGENTS.md, ~/.hermes/memories/{MEMORY,USER}.md, copied
//!   to PACWIZ_HOME/imported/ and shown to the model after its own notes;
//! - MCP servers: ~/.claude.json, ~/.codex/config.toml, ~/.hermes/config.yaml, into mcp.json;
//! - API keys pacwiz knows (provider keys only): ~/.hermes/.env, ~/.codex/auth.json,
//!   ~/.local/share/opencode/auth.json, into keys.env;
//! - the model, when pacwiz has none set: OpenCode's, Codex's or Hermes's.
//!
//! Cursor: its MCP servers (~/.cursor/mcp.json). OpenCode: also AGENTS.md and its local servers.
//! Gemini CLI: ~/.gemini/GEMINI.md, the servers in ~/.gemini/settings.json and a project's
//! .gemini/settings.json, and GEMINI_API_KEY from ~/.gemini/.env. Antigravity: the servers in
//! ~/.gemini/config/mcp_config.json and a project's .agents/mcp_config.json (it shares GEMINI.md).
//! Claude Desktop: its MCP servers (claude_desktop_config.json). Servers that belong to one project
//! (Claude Code's per-project list, a project's .mcp.json or .cursor/mcp.json) are tied to that
//! folder and start only when pacwiz runs inside it.
//!
//! Skills need no copy: pacwiz reads Claude Code's, Hermes's and Codex's skill folders where they
//! are. Nothing is copied without a yes; key values are never printed.

use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    Memory {
        from: &'static str,
        name: String,
        text: String,
    },
    Mcp {
        from: &'static str,
        name: String,
        spec: Value,
    },
    Key {
        from: &'static str,
        name: String,
        value: String,
    },
    Model {
        from: &'static str,
        model: String,
    },
}

impl Item {
    pub fn from(&self) -> &'static str {
        match self {
            Item::Memory { from, .. }
            | Item::Mcp { from, .. }
            | Item::Key { from, .. }
            | Item::Model { from, .. } => from,
        }
    }

    /// One line for the list; never a key's value.
    pub fn label(&self) -> String {
        match self {
            Item::Memory { name, text, .. } => {
                format!("memory   {name} ({} lines)", text.lines().count())
            }
            Item::Mcp { name, spec, .. } => format!(
                "MCP      {name}: {}{}",
                spec["command"].as_str().unwrap_or(""),
                spec["project"]
                    .as_str()
                    .map(|p| format!("  (only in {p})"))
                    .unwrap_or_default()
            ),
            Item::Key { name, .. } => format!("key      {name}"),
            Item::Model { model, .. } => format!("model    {model}"),
        }
    }
}

fn user_home() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
}

const MEM_BYTES: usize = 3000;

pub fn imported_dir(home: &Path) -> PathBuf {
    home.join("imported")
}

/// Imported memories for the system prompt, each cut to MEM_BYTES.
pub fn memories(home: &Path) -> String {
    let Ok(rd) = std::fs::read_dir(imported_dir(home)) else {
        return String::new();
    };
    let mut v: Vec<_> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "md"))
        .collect();
    v.sort();
    v.iter()
        .filter_map(|p| {
            let s = std::fs::read_to_string(p).ok()?;
            // another agent's notes go into the instructions: none that carry orders
            if !crate::guard::scan(&s).is_empty() {
                return None;
            }
            let s = crate::guard::clean(&s, true).0;
            let mut end = s.len().min(MEM_BYTES);
            while !s.is_char_boundary(end) {
                end -= 1;
            }
            Some(format!(
                "[{}]\n{}",
                p.file_stem()?.to_string_lossy(),
                s[..end].trim()
            ))
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Hermes's mcp_servers block: two-space names, four-space keys, `- ` list items, an env map.
pub fn hermes_mcp(yaml: &str) -> Map<String, Value> {
    let mut out = Map::new();
    let mut inside = false;
    let (mut name, mut key) = (String::new(), String::new());
    let unq = |s: &str| s.trim().trim_matches('"').trim_matches('\'').to_string();
    for l in yaml.lines() {
        if !l.starts_with(' ') && !l.trim().is_empty() {
            inside = l.trim_end() == "mcp_servers:";
            continue;
        }
        if !inside || l.trim().is_empty() || l.trim_start().starts_with('#') {
            continue;
        }
        let ind = l.len() - l.trim_start().len();
        let t = l.trim();
        if ind == 2 && t.ends_with(':') {
            name = t.trim_end_matches(':').to_string();
            out.insert(name.clone(), json!({"command": "", "args": [], "env": {}}));
        } else if ind == 4 {
            if let Some((k, v)) = t.split_once(':') {
                key = k.trim().to_string();
                if !v.trim().is_empty() {
                    if let Some(e) = out.get_mut(&name) {
                        e[&key] = if key == "args" {
                            json!([])
                        } else {
                            json!(unq(v))
                        };
                    }
                }
            }
        } else if ind >= 6 {
            if let Some(e) = out.get_mut(&name) {
                if let Some(item) = t.strip_prefix("- ") {
                    if let Some(a) = e[&key].as_array_mut() {
                        a.push(json!(unq(item)));
                    }
                } else if let Some((k, v)) = t.split_once(':') {
                    if key == "env" {
                        e["env"][k.trim()] = json!(unq(v));
                    }
                }
            }
        }
    }
    out.retain(|_, v| v["command"].as_str().is_some_and(|c| !c.is_empty()));
    out
}

/// Codex's [mcp_servers.NAME] tables (command, args, and [mcp_servers.NAME.env]) and its model.
pub fn codex_toml(toml: &str) -> (Map<String, Value>, Option<String>) {
    let mut out = Map::new();
    let mut model = None;
    let (mut name, mut env) = (String::new(), false);
    let unq = |s: &str| s.trim().trim_matches('"').to_string();
    for l in toml.lines().map(str::trim) {
        if l.starts_with('[') {
            let h = l.trim_matches(|c| c == '[' || c == ']');
            match h.strip_prefix("mcp_servers.") {
                Some(r) => {
                    env = r.ends_with(".env");
                    name = r.trim_end_matches(".env").trim_matches('"').to_string();
                    out.entry(name.clone())
                        .or_insert(json!({"command": "", "args": [], "env": {}}));
                }
                None => name.clear(),
            }
            continue;
        }
        let Some((k, v)) = l.split_once('=') else {
            continue;
        };
        let (k, v) = (k.trim(), v.trim());
        if name.is_empty() {
            if k == "model" && model.is_none() {
                model = Some(unq(v));
            }
            continue;
        }
        let e = out.get_mut(&name).unwrap();
        if env {
            e["env"][k.trim_matches('"')] = json!(unq(v));
        } else if k == "command" {
            e["command"] = json!(unq(v));
        } else if k == "args" {
            let a: Vec<String> = v
                .trim_matches(|c| c == '[' || c == ']')
                .split(',')
                .map(unq)
                .filter(|s| !s.is_empty())
                .collect();
            e["args"] = json!(a);
        }
    }
    out.retain(|_, v| v["command"].as_str().is_some_and(|c| !c.is_empty()));
    (out, model)
}

/// JSONC to JSON: whole-line // comments dropped (enough for opencode.jsonc).
fn uncomment(s: &str) -> String {
    s.lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// OpenCode's local servers ({"type": "local", "command": [cmd, args...], "environment": {...}})
/// in the shape mcp.json uses. Remote ones are left out.
pub fn opencode_mcp(m: &Map<String, Value>) -> Map<String, Value> {
    m.iter()
        .filter(|(_, v)| v["type"] == "local" && v["enabled"] != false)
        .filter_map(|(n, v)| {
            let cmd = v["command"].as_array()?;
            let (first, rest) = cmd.split_first()?;
            Some((n.clone(), json!({"command": first, "args": rest, "env": v.get("environment").cloned().unwrap_or(json!({}))})))
        })
        .collect()
}

/// MCP names pacwiz can use: letters, digits and _.
fn mcp_name(n: &str) -> String {
    n.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .take(24)
        .collect()
}

/// Everything found on this machine that pacwiz does not have yet.
pub fn found(home: &Path) -> Vec<Item> {
    let Some(h) = user_home() else { return vec![] };
    let mut v = vec![];
    let read = |p: PathBuf| {
        std::fs::read_to_string(p)
            .ok()
            .filter(|s| !s.trim().is_empty())
    };
    // memories
    for (from, name, p) in [
        ("Claude Code", "claude-CLAUDE", h.join(".claude/CLAUDE.md")),
        ("Codex", "codex-AGENTS", h.join(".codex/AGENTS.md")),
        (
            "Hermes",
            "hermes-MEMORY",
            h.join(".hermes/memories/MEMORY.md"),
        ),
        ("Hermes", "hermes-USER", h.join(".hermes/memories/USER.md")),
        (
            "OpenCode",
            "opencode-AGENTS",
            h.join(".config/opencode/AGENTS.md"),
        ),
        ("Gemini CLI", "gemini-GEMINI", h.join(".gemini/GEMINI.md")),
    ] {
        if let Some(text) = read(p) {
            let mine = imported_dir(home).join(format!("{name}.md"));
            if std::fs::read_to_string(mine).ok().as_deref() != Some(text.as_str()) {
                v.push(Item::Memory {
                    from,
                    name: name.into(),
                    text,
                });
            }
        }
    }
    // MCP servers
    let have = crate::mcpc::servers(home);
    let mut mcp = |from: &'static str, m: Map<String, Value>| {
        for (n, spec) in m {
            let mut n = mcp_name(&n);
            // only servers pacwiz can start (a command; remote ones it cannot use yet)
            if !spec["command"].is_string() {
                continue;
            }
            // the same server from two agents is offered once; a different one under a name
            // already taken is named after its project
            let same = |s: &Value| {
                s["command"] == spec["command"]
                    && s["args"] == spec["args"]
                    && s["project"] == spec["project"]
            };
            if have.get(&n).is_some_and(same)
                || v.iter()
                    .any(|i| matches!(i, Item::Mcp { name, spec: s, .. } if *name == n && same(s)))
            {
                continue;
            }
            let taken = |n: &str| {
                have.contains_key(n)
                    || v.iter()
                        .any(|i| matches!(i, Item::Mcp { name, .. } if name == n))
            };
            if taken(&n) {
                let tail = spec["project"]
                    .as_str()
                    .and_then(|p| Path::new(p).file_name())
                    .map(|f| mcp_name(&f.to_string_lossy()))
                    .unwrap_or_else(|| mcp_name(from));
                n = format!("{n}_{tail}");
                if taken(&n) {
                    continue;
                }
            }
            v.push(Item::Mcp {
                from,
                name: n,
                spec,
            });
        }
    };
    let claude = read(h.join(".claude.json")).and_then(|s| serde_json::from_str::<Value>(&s).ok());
    if let Some(m) = claude
        .as_ref()
        .and_then(|j| j["mcpServers"].as_object().cloned())
    {
        mcp("Claude Code", m);
    }
    // servers that belong to one project: Claude Code's own per-project list, and the project's
    // .mcp.json and .cursor/mcp.json, for every project Claude Code knows and the current folder.
    // They are tied to that folder and start only when pacwiz runs inside it.
    let mut projects: Vec<String> = claude
        .as_ref()
        .and_then(|j| j["projects"].as_object())
        .map(|o| o.keys().cloned().collect())
        .unwrap_or_default();
    if let Ok(here) = std::env::current_dir() {
        projects.push(here.display().to_string());
    }
    projects.sort();
    projects.dedup();
    for p in &projects {
        let tie = |m: Map<String, Value>| -> Map<String, Value> {
            m.into_iter()
                .map(|(n, mut s)| {
                    s["project"] = json!(p);
                    (n, s)
                })
                .collect()
        };
        if let Some(m) = claude
            .as_ref()
            .and_then(|j| j["projects"][p.as_str()]["mcpServers"].as_object().cloned())
        {
            mcp("Claude Code", tie(m));
        }
        for (from, f) in [
            ("Claude Code", ".mcp.json"),
            ("Cursor", ".cursor/mcp.json"),
            ("Gemini CLI", ".gemini/settings.json"),
            ("Antigravity", ".agents/mcp_config.json"),
        ] {
            if let Some(m) = read(Path::new(p).join(f))
                .and_then(|s| serde_json::from_str::<Value>(&s).ok())
                .and_then(|j| j["mcpServers"].as_object().cloned())
            {
                mcp(from, tie(m));
            }
        }
    }
    // Claude Desktop
    let desktop = if cfg!(target_os = "macos") {
        h.join("Library/Application Support/Claude/claude_desktop_config.json")
    } else if cfg!(windows) {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| h.join("AppData/Roaming"))
            .join("Claude/claude_desktop_config.json")
    } else {
        h.join(".config/Claude/claude_desktop_config.json")
    };
    if let Some(m) = read(desktop)
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .and_then(|j| j["mcpServers"].as_object().cloned())
    {
        mcp("Claude Desktop", m);
    }
    for (from, f) in [
        ("Cursor", ".cursor/mcp.json"),
        ("Gemini CLI", ".gemini/settings.json"),
        ("Antigravity", ".gemini/config/mcp_config.json"),
    ] {
        if let Some(m) = read(h.join(f))
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
            .and_then(|j| j["mcpServers"].as_object().cloned())
        {
            mcp(from, m);
        }
    }
    let opencode = ["opencode.json", "opencode.jsonc"]
        .iter()
        .find_map(|f| read(h.join(".config/opencode").join(f)))
        .and_then(|s| serde_json::from_str::<Value>(&uncomment(&s)).ok());
    if let Some(m) = opencode.as_ref().and_then(|j| j["mcp"].as_object()) {
        mcp("OpenCode", opencode_mcp(m));
    }
    let codex = read(h.join(".codex/config.toml")).map(|t| codex_toml(&t));
    if let Some((m, _)) = &codex {
        mcp("Codex", m.clone());
    }
    let hermes = read(h.join(".hermes/config.yaml"));
    if let Some(y) = &hermes {
        mcp("Hermes", hermes_mcp(y));
    }
    // provider keys pacwiz does not hold yet
    let mine: Vec<String> = crate::secrets::read(home)
        .unwrap_or_default()
        .into_iter()
        .map(|(k, _)| k)
        .collect();
    let mut key = |from: &'static str, name: &str, value: &str| {
        let value = value.trim().trim_matches('"').trim_matches('\'');
        if crate::secrets::NAMES.contains(&name)
            && crate::secrets::valid(value)
            && !mine.iter().any(|m| m == name)
            && !v
                .iter()
                .any(|i| matches!(i, Item::Key { name: n, .. } if n == name))
        {
            v.push(Item::Key {
                from,
                name: name.into(),
                value: value.into(),
            });
        }
    };
    for (from, f) in [("Hermes", ".hermes/.env"), ("Gemini CLI", ".gemini/.env")] {
        if let Some(env) = read(h.join(f)) {
            for (k, val) in env.lines().filter_map(|l| l.split_once('=')) {
                key(from, k.trim().trim_start_matches("export "), val);
            }
        }
    }
    if let Some(a) =
        read(h.join(".codex/auth.json")).and_then(|s| serde_json::from_str::<Value>(&s).ok())
    {
        if let Some(k) = a["OPENAI_API_KEY"].as_str() {
            key("Codex", "OPENAI_API_KEY", k);
        }
    }
    // OpenCode: {"anthropic": {"type": "api", "key": "..."}, ...}
    if let Some(a) = read(h.join(".local/share/opencode/auth.json"))
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
    {
        for (prov, name) in [
            ("anthropic", "ANTHROPIC_API_KEY"),
            ("openai", "OPENAI_API_KEY"),
            ("openrouter", "OPENROUTER_API_KEY"),
            ("google", "GEMINI_API_KEY"),
            ("deepseek", "DEEPSEEK_API_KEY"),
        ] {
            if a[prov]["type"] == "api" {
                if let Some(k) = a[prov]["key"].as_str() {
                    key("OpenCode", name, k);
                }
            }
        }
    }
    // a model, only when pacwiz has none
    if std::env::var("PACWIZ_MODEL").is_err() && !crate::config::read(home).contains_key("model") {
        let oc = opencode
            .as_ref()
            .and_then(|j| j["model"].as_str())
            .and_then(|m| {
                let (p, name) = m.split_once('/')?;
                let p = if p == "google" { "gemini" } else { p };
                matches!(
                    p,
                    "anthropic" | "openai" | "openrouter" | "ollama" | "gemini" | "deepseek"
                )
                .then(|| format!("{p}:{name}"))
            });
        if let Some(m) = oc {
            v.push(Item::Model {
                from: "OpenCode",
                model: m,
            });
        } else if let Some(m) = codex.and_then(|c| c.1) {
            v.push(Item::Model {
                from: "Codex",
                model: format!("openai:{m}"),
            });
        } else if let Some(y) = &hermes {
            let block: Vec<&str> = y
                .lines()
                .skip_while(|l| l.trim_end() != "model:")
                .skip(1)
                .take_while(|l| l.starts_with(' '))
                .collect();
            let get = |k: &str| {
                block.iter().find_map(|l| {
                    l.trim()
                        .strip_prefix(k)
                        .map(|v| v.trim().trim_matches('"').to_string())
                })
            };
            if let (Some(d), Some(p)) = (get("default:"), get("provider:")) {
                let kind = if p.starts_with("ollama") {
                    "ollama"
                } else if p.starts_with("openrouter") {
                    "openrouter"
                } else if p.starts_with("anthropic") {
                    "anthropic"
                } else if p.starts_with("gemini") || p.starts_with("google") {
                    "gemini"
                } else if p.starts_with("deepseek") {
                    "deepseek"
                } else {
                    "openai"
                };
                v.push(Item::Model {
                    from: "Hermes",
                    model: format!("{kind}:{d}"),
                });
            }
        }
    }
    v
}

pub fn apply(home: &Path, it: &Item) -> Result<(), String> {
    match it {
        Item::Memory { name, text, .. } => {
            let d = imported_dir(home);
            std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
            std::fs::write(d.join(format!("{name}.md")), text).map_err(|e| e.to_string())
        }
        Item::Mcp { name, spec, .. } => {
            let mut s = crate::mcpc::servers(home);
            s.insert(name.clone(), spec.clone());
            crate::mcpc::save(home, s)
        }
        Item::Key { name, value, .. } => crate::secrets::set(home, name, value),
        Item::Model { model, .. } => {
            // written as is: `config set` would check it, and for Ollama that means a download
            let mut c = crate::config::read(home);
            c.insert("model".into(), json!(model));
            crate::config::write(home, &c)
        }
    }
}

/// `pacwiz import [--yes]`: list what other agents have, then bring it over (asking per source
/// in a terminal, everything with --yes).
pub fn cli(home: &Path, yes: bool) -> Result<String, String> {
    let items = found(home);
    // what was shown here counts as offered: the interactive screen then names only what is new
    let (_, all) = offered(home, &items);
    let _ = std::fs::create_dir_all(home);
    let _ = std::fs::write(home.join(".import-offered"), all.join("\n") + "\n");
    if items.is_empty() {
        return Ok(
            "nothing new to bring over from Claude Code, Claude Desktop, Codex, Hermes, Cursor, OpenCode, Gemini CLI or Antigravity".into(),
        );
    }
    let ask = !yes && crate::sys::interactive();
    if !yes && !ask {
        let list: Vec<String> = items
            .iter()
            .map(|i| format!("  {:<12} {}", i.from(), i.label()))
            .collect();
        return Ok(format!(
            "{}\n\nrun `pacwiz import --yes` to bring all of it over",
            list.join("\n")
        ));
    }
    let mut done = vec![];
    // every source found, in the order found
    let mut sources: Vec<&str> = vec![];
    for i in &items {
        if !sources.contains(&i.from()) {
            sources.push(i.from());
        }
    }
    if ask {
        eprintln!("\nComing from another agent?");
        eprintln!("  Found on this computer: {}.", sources.join(", "));
        eprintln!("  pacwiz can bring over its memories, MCP servers and API keys (skills are");
        eprintln!("  read where they are). You see the list and confirm before anything changes.");
    }
    for from in sources {
        let mine: Vec<&Item> = items.iter().filter(|i| i.from() == from).collect();
        if mine.is_empty() {
            continue;
        }
        eprintln!("\n  {from}: {} item(s) would be brought over", mine.len());
        for i in &mine {
            eprintln!("    {}", i.label());
        }
        if ask && !crate::sys::confirm(&format!("\n  Import your setup from {from}?")) {
            continue;
        }
        for i in mine {
            match apply(home, i) {
                Ok(()) => {
                    eprintln!("  ✓ {}", i.label());
                    done.push(i.label())
                }
                Err(e) => eprintln!("    {}: {e}", i.label()),
            }
        }
    }
    Ok(format!(
        "brought over {} item(s). MCP servers run as you: `pacwiz mcp` lists them.",
        done.len()
    ))
}

/// Of `items`, those not offered before, and the record with them added.
fn offered<'a>(home: &Path, items: &'a [Item]) -> (Vec<&'a Item>, Vec<String>) {
    let mut all: Vec<String> = std::fs::read_to_string(home.join(".import-offered"))
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect();
    let key = |i: &Item| format!("{}|{}", i.from(), i.label());
    let new: Vec<&Item> = items.iter().filter(|i| !all.contains(&key(i))).collect();
    all.extend(new.iter().map(|i| key(i)));
    (new, all)
}

/// The first time, offer what the other agents have; after that, say in one line when something
/// new has appeared there (pacwiz import brings it over), without asking again.
pub fn offer(home: &Path) {
    if !crate::sys::interactive() {
        return;
    }
    let mark = home.join(".import-offered");
    let first = !mark.exists();
    let items = found(home);
    let (new, all) = offered(home, &items);
    let _ = std::fs::create_dir_all(home);
    let _ = std::fs::write(&mark, all.join("\n") + "\n");
    if new.is_empty() {
        return;
    }
    let mut from: Vec<&str> = new.iter().map(|i| i.from()).collect();
    from.sort();
    from.dedup();
    if !first {
        let names: Vec<String> = new
            .iter()
            .map(|i| {
                i.label()
                    .split_whitespace()
                    .take(2)
                    .collect::<Vec<_>>()
                    .join(" ")
                    .trim_end_matches(':')
                    .to_string()
            })
            .collect();
        eprintln!(
            "\n  new in {}: {} (pacwiz import brings them over)",
            from.join(", "),
            names.join(", ")
        );
        return;
    }
    eprintln!(
        "\n  found {} thing(s) pacwiz could use in {}: memories, MCP servers, keys.",
        new.len(),
        from.join(", ")
    );
    if crate::sys::yes("  look through them now? (later: pacwiz import)") {
        match cli(home, false) {
            Ok(s) => eprintln!("  {s}"),
            Err(e) => eprintln!("  {e}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_hermes_and_codex_servers() {
        let y = "model:\n  default: x\nmcp_servers:\n  chrome-devtools:\n    args:\n      - -y\n      - chrome-devtools-mcp@latest\n    command: npx\n  gh:\n    command: \"gh-mcp\"\n    env:\n      TOKEN: abc\nmemory:\n  x: 1\n";
        let m = hermes_mcp(y);
        assert_eq!(m["chrome-devtools"]["command"], "npx");
        assert_eq!(
            m["chrome-devtools"]["args"],
            json!(["-y", "chrome-devtools-mcp@latest"])
        );
        assert_eq!(m["gh"]["env"]["TOKEN"], "abc");
        assert_eq!(m.len(), 2);
        let t = "model = \"gpt-5-codex\"\n[mcp_servers.docs]\ncommand = \"npx\"\nargs = [\"-y\", \"docs-mcp\"]\n[mcp_servers.docs.env]\nKEY = \"v\"\n[other]\nmodel = \"no\"\n";
        let (m, model) = codex_toml(t);
        assert_eq!(model.as_deref(), Some("gpt-5-codex"));
        assert_eq!(m["docs"]["args"], json!(["-y", "docs-mcp"]));
        assert_eq!(m["docs"]["env"]["KEY"], "v");
        assert_eq!(mcp_name("chrome-devtools"), "chrome_devtools");
        let oc: Value = serde_json::from_str(&uncomment("{\n// mine\n\"mcp\": {\"fs\": {\"type\": \"local\", \"command\": [\"npx\", \"-y\", \"fs-mcp\"], \"environment\": {\"A\": \"b\"}}, \"web\": {\"type\": \"remote\", \"url\": \"https://x\"}}}")).unwrap();
        let m = opencode_mcp(oc["mcp"].as_object().unwrap());
        assert_eq!(m.len(), 1);
        assert_eq!(m["fs"]["command"], "npx");
        assert_eq!(m["fs"]["args"], json!(["-y", "fs-mcp"]));
        assert_eq!(m["fs"]["env"]["A"], "b");
    }
}
