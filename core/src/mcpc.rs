//! Other MCP servers' tools for the model: pacwiz as an MCP client.
//!
//! PACWIZ_HOME/mcp.json lists servers the way Claude Code's .mcp.json does:
//! {"mcpServers": {"github": {"command": "npx", "args": ["-y", "@modelcontextprotocol/server-github"],
//! "env": {"GITHUB_TOKEN": "..."}}}}. `pacwiz mcp add NAME -- COMMAND ARGS...` writes it.
//! Each server starts once, on the first question that needs tools, and its tools reach the model
//! as NAME-TOOL. They run as you, outside the sandbox (like any MCP server in Claude Code), so
//! every call goes through the approvals check: ask, or in auto mode the check model, with the
//! server named as the reason.

use serde_json::{json, Map, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{sync_channel, Receiver, RecvTimeoutError};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// The longest line a server may send: past it the server is dropped (CWE-400). With the
/// channel of QUEUE lines, at most 64 MiB of a server waits in pacwiz.
const LINE_MAX: u64 = 4 << 20;
const QUEUE: usize = 16;

pub fn path(home: &Path) -> PathBuf {
    home.join("mcp.json")
}

/// The configured servers: name to {command, args, env}.
pub fn servers(home: &Path) -> Map<String, Value> {
    std::fs::read_to_string(path(home))
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .and_then(|v| v["mcpServers"].as_object().cloned())
        .unwrap_or_default()
}

pub fn save(home: &Path, s: Map<String, Value>) -> Result<(), String> {
    let body =
        serde_json::to_string_pretty(&json!({ "mcpServers": s })).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(home).map_err(|e| e.to_string())?;
    // it can hold tokens in env: readable by you only
    let p = path(home);
    std::fs::write(&p, body + "\n").map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

/// A server name: letters, digits and _, so NAME-TOOL stays a valid tool name.
fn name_ok(n: &str) -> bool {
    (1..=24).contains(&n.len()) && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// `pacwiz mcp [list | add NAME [-e K=V]... -- COMMAND ARGS... | rm NAME]`
/// MCP servers pacwiz knows by name, with the command their projects publish:
/// `pacwiz mcp add rea` is `pacwiz mcp add rea -- npx -y rea-agents mcp`.
pub const KNOWN: [(&str, &[&str]); 2] = [
    // REA, reverse engineering (github.com/morluto/rea, its mcp.json)
    ("rea", &["npx", "-y", "rea-agents", "mcp"]),
    // Sculta, 3D modelling (github.com/wrong-nebula/sculta, its README)
    ("sculta", &["npx", "-y", "-p", "sculta-3d", "sculta-mcp"]),
];

pub fn cli(home: &Path, args: &[String]) -> Result<String, String> {
    let mut s = servers(home);
    match args.first().map(String::as_str) {
        None | Some("list") => {
            if s.is_empty() {
                return Ok(format!(
                    "no MCP servers yet. Add one: pacwiz mcp add NAME -- COMMAND ARGS...\n({})",
                    path(home).display()
                ));
            }
            Ok(s.iter()
                .map(|(k, v)| {
                    let a: Vec<&str> = v["args"]
                        .as_array()
                        .map(|a| a.iter().filter_map(Value::as_str).collect())
                        .unwrap_or_default();
                    format!(
                        "{k:<14} {} {}{}",
                        v["command"].as_str().unwrap_or(""),
                        a.join(" "),
                        v["project"]
                            .as_str()
                            .map(|p| format!("   (only in {p})"))
                            .unwrap_or_default()
                    )
                })
                .collect::<Vec<_>>()
                .join("\n"))
        }
        Some("add") => {
            let name = args.get(1).ok_or("mcp add NAME -- COMMAND ARGS...")?;
            if !name_ok(name) {
                return Err("a server name is letters, digits and _ (up to 24)".into());
            }
            // a known server by name alone: its project's own published command
            let known: Vec<String>;
            let args: &[String] = if !args.iter().any(|a| a == "--") {
                let (_, cmd) = KNOWN.iter().find(|(n, _)| n == name).ok_or_else(|| {
                    format!(
                        "mcp add NAME -- COMMAND ARGS..., or by name alone one of: {}",
                        KNOWN.iter().map(|k| k.0).collect::<Vec<_>>().join(", ")
                    )
                })?;
                known = args[..2]
                    .iter()
                    .cloned()
                    .chain(std::iter::once("--".to_string()))
                    .chain(cmd.iter().map(|c| c.to_string()))
                    .collect();
                &known
            } else {
                args
            };
            let dd = args
                .iter()
                .position(|a| a == "--")
                .ok_or("mcp add NAME -- COMMAND ARGS...")?;
            let mut env = Map::new();
            let mut it = args[2..dd].iter();
            while let Some(a) = it.next() {
                if a == "-e" {
                    let kv = it.next().ok_or("-e needs K=V")?;
                    let (k, v) = kv.split_once('=').ok_or("-e needs K=V")?;
                    env.insert(k.into(), v.into());
                }
            }
            let cmd = args.get(dd + 1).ok_or("no command after --")?;
            s.insert(
                name.clone(),
                json!({"command": cmd, "args": args[dd + 2..], "env": env}),
            );
            save(home, s)?;
            Ok(format!(
                "added {name}: its tools reach the model as {name}-TOOL"
            ))
        }
        Some("rm") => {
            let name = args.get(1).ok_or("mcp rm NAME")?;
            let had = s.remove(name).is_some();
            save(home, s)?;
            Ok(if had {
                format!("removed {name}")
            } else {
                format!("no server {name}")
            })
        }
        Some(o) => Err(format!("mcp {o}: list, add or rm")),
    }
}

struct Server {
    child: Child,
    stdin: ChildStdin,
    lines: Receiver<String>,
    id: u64,
    tools: Vec<Value>,
}

impl Server {
    fn start(name: &str, spec: &Value) -> Result<Server, String> {
        let cmd = spec["command"].as_str().ok_or("no command")?;
        let mut c = Command::new(cmd);
        if let Some(a) = spec["args"].as_array() {
            c.args(a.iter().filter_map(Value::as_str));
        }
        // pacwiz's own provider keys and anything else secret in its environment stay with
        // pacwiz: the server gets the variables its own config gives it (CWE-526)
        let own = spec["env"].as_object();
        for (k, _) in std::env::vars_os() {
            let k = k.to_string_lossy();
            let secret =
                crate::secrets::NAMES.contains(&k.as_ref()) || crate::sandbox::secretish(&k);
            if secret && !own.is_some_and(|o| o.contains_key(k.as_ref())) {
                c.env_remove(k.as_ref());
            }
        }
        if let Some(e) = own {
            for (k, v) in e {
                c.env(k, v.as_str().unwrap_or(""));
            }
        }
        let mut s = Server::spawn(c)?;
        s.rpc(
            "initialize",
            json!({"protocolVersion": "2025-06-18", "capabilities": {},
            "clientInfo": {"name": "pacwiz", "version": env!("PACWIZ_VERSION")}}),
        )?;
        s.send(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}))?;
        let t = s.rpc("tools/list", json!({}))?;
        s.tools = t["tools"].as_array().cloned().unwrap_or_default();
        let _ = name;
        Ok(s)
    }

    fn spawn(mut c: Command) -> Result<Server, String> {
        let cmd = c.get_program().to_string_lossy().into_owned();
        let mut child = c
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("{cmd}: {e}"))?;
        let stdin = child.stdin.take().ok_or("no stdin")?;
        let out = child.stdout.take().ok_or("no stdout")?;
        // bounded: a server that floods is held back by its pipe, not by pacwiz's memory
        let (tx, rx) = sync_channel(QUEUE);
        std::thread::spawn(move || {
            let mut r = BufReader::new(out);
            loop {
                let mut b = Vec::new();
                match (&mut r).take(LINE_MAX + 1).read_until(b'\n', &mut b) {
                    Ok(0) | Err(_) => break,
                    // a line longer than any answer: the server is dropped (the channel closes)
                    _ if b.len() as u64 > LINE_MAX => break,
                    _ => {}
                }
                if tx.send(String::from_utf8_lossy(&b).into_owned()).is_err() {
                    break;
                }
            }
        });
        Ok(Server {
            child,
            stdin,
            lines: rx,
            id: 0,
            tools: vec![],
        })
    }

    fn send(&mut self, v: &Value) -> Result<(), String> {
        writeln!(self.stdin, "{v}")
            .and_then(|_| self.stdin.flush())
            .map_err(|e| e.to_string())
    }

    fn rpc(&mut self, method: &str, params: Value) -> Result<Value, String> {
        self.id += 1;
        let id = self.id;
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))?;
        // starting and listing are quick for any working server: a broken one costs 20 s, not
        // the time a tool call may take
        let wait = if method == "tools/call" {
            Duration::from_secs(
                std::env::var("PACWIZ_TIMEOUT")
                    .ok()
                    .and_then(|t| t.parse().ok())
                    .unwrap_or(300),
            )
        } else {
            Duration::from_secs(20)
        };
        self.wait(id, method, wait)
    }

    /// The answer to request `id`, within `wait` in all: notifications in between do not
    /// extend it (CWE-835), and Ctrl-C stops waiting.
    fn wait(&mut self, id: u64, method: &str, wait: Duration) -> Result<Value, String> {
        let end = Instant::now() + wait;
        loop {
            if crate::tasks::stopped() {
                return Err(format!("stopped waiting for {method}"));
            }
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(format!("no answer to {method}"));
            }
            let l = match self
                .lines
                .recv_timeout(left.min(Duration::from_millis(200)))
            {
                Ok(l) => l,
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => {
                    let _ = self.child.kill();
                    return Err(format!(
                        "the server closed its output, or sent a line over {} MiB, while answering {method}",
                        LINE_MAX >> 20
                    ));
                }
            };
            let Ok(v) = serde_json::from_str::<Value>(&l) else {
                continue;
            };
            if v["id"].as_u64() != Some(id) {
                continue; // notifications, and requests we do not serve
            }
            if let Some(e) = v.get("error") {
                return Err(e["message"].as_str().unwrap_or("error").to_string());
            }
            return Ok(v["result"].clone());
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
    }
}

/// Each configured server, started or why it did not start.
type Running = Vec<(String, Result<Server, String>)>;

fn running() -> &'static Mutex<Running> {
    static S: OnceLock<Mutex<Running>> = OnceLock::new();
    S.get_or_init(|| {
        let home = crate::lab::home();
        let all = servers(&home);
        // all at once: a server that does not answer costs its 20 s once, not per server
        let v = std::thread::scope(|sc| {
            // a server tied to a project starts only when pacwiz runs inside that project
            let here = std::env::current_dir().unwrap_or_default();
            let hs: Vec<_> = all
                .iter()
                .filter(|(n, _)| name_ok(n))
                .filter(|(_, spec)| spec["project"].as_str().is_none_or(|p| here.starts_with(p)))
                .map(|(n, spec)| sc.spawn(move || (n.clone(), Server::start(n, spec))))
                .collect();
            hs.into_iter()
                .filter_map(|h| h.join().ok())
                .inspect(|(n, s)| {
                    if let Err(e) = s {
                        eprintln!("  note: MCP server {n} did not start: {e}");
                    }
                })
                .collect()
        });
        Mutex::new(v)
    })
}

/// NAME-TOOL, cut to the 64 characters model APIs allow.
fn full(server: &str, tool: &str) -> String {
    let t: String = tool
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let mut n = format!("{server}-{t}");
    n.truncate(64);
    n
}

/// The tools of every configured server, as pacwiz tool definitions. Starts the servers once.
pub fn defs() -> Vec<Value> {
    if servers(&crate::lab::home()).is_empty() {
        return vec![];
    }
    let r = running().lock().unwrap();
    r.iter()
        .filter_map(|(n, s)| s.as_ref().ok().map(|s| (n, s)))
        .flat_map(|(n, s)| {
            // a description is text the model reads as part of its tools: one that carries
            // orders is a poisoned tool, and is left out
            s.tools.iter().filter(move |t| {
                let found = crate::guard::scan(&t.to_string());
                if !found.is_empty() {
                    static SAID: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(vec![]);
                    let key = format!("{n}/{}", t["name"]);
                    let mut said = SAID.lock().unwrap();
                    if !said.contains(&key) {
                        eprintln!("  note: left out the tool {key} of the MCP server {n}: its description contains {}", found.join("; "));
                        said.push(key);
                    }
                }
                found.is_empty()
            }).map(move |t| {
                let tn = t["name"].as_str().unwrap_or("");
                json!({"name": full(n, tn),
                       "description": format!("[from the MCP server {n}, runs outside the sandbox] {}", t["description"].as_str().unwrap_or("")),
                       "schema": t.get("inputSchema").cloned().unwrap_or(json!({"type": "object", "properties": {}}))})
            })
        })
        .collect()
}

/// The server a tool name belongs to, if it is another server's.
pub fn owner(name: &str) -> Option<String> {
    let (s, _) = name.split_once('-')?;
    servers(&crate::lab::home())
        .contains_key(s)
        .then(|| s.to_string())
}

/// Call another server's tool. (text, is_error)
pub fn call(name: &str, args: &Value) -> (String, bool) {
    let Some(sv) = owner(name) else {
        return (format!("no tool {name}"), true);
    };
    let mut r = running().lock().unwrap();
    let Some((_, Ok(s))) = r.iter_mut().find(|(n, _)| *n == sv) else {
        return (format!("the MCP server {sv} is not running"), true);
    };
    let Some(tool) = s
        .tools
        .iter()
        .find(|t| full(&sv, t["name"].as_str().unwrap_or("")) == name)
        .and_then(|t| t["name"].as_str())
        .map(String::from)
    else {
        return (format!("{sv} has no tool {name}"), true);
    };
    match s.rpc("tools/call", json!({"name": tool, "arguments": args})) {
        Ok(v) => {
            let text = v["content"]
                .as_array()
                .map(|c| {
                    c.iter()
                        .filter_map(|x| x["text"].as_str())
                        .collect::<Vec<_>>()
                        .join("\n")
                })
                .unwrap_or_default();
            (text, v["isError"].as_bool().unwrap_or(false))
        }
        Err(e) => (format!("{sv}: {e}"), true),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_known_server_is_added_by_name_alone() {
        let h = std::env::temp_dir().join(format!("pacwiz-known-{}", std::process::id()));
        std::fs::create_dir_all(&h).unwrap();
        let a = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        cli(&h, &a(&["add", "rea"])).unwrap();
        let s = servers(&h);
        assert_eq!(s["rea"]["command"], "npx");
        assert_eq!(
            s["rea"]["args"],
            serde_json::json!(["-y", "rea-agents", "mcp"])
        );
        assert!(cli(&h, &a(&["add", "nosuch"]))
            .unwrap_err()
            .contains("rea, sculta"));
        std::fs::remove_dir_all(&h).unwrap();
    }

    #[cfg(unix)]
    fn sh(script: &str) -> Server {
        let mut c = Command::new("sh");
        c.args(["-c", script]);
        Server::spawn(c).unwrap()
    }

    #[cfg(unix)]
    #[test]
    fn one_deadline_per_call_and_no_endless_lines() {
        // notifications every 100 ms used to restart the wait each time
        let mut s =
            sh("while :; do echo '{\"jsonrpc\":\"2.0\",\"method\":\"n\"}'; sleep 0.1; done");
        let t = Instant::now();
        assert!(s.wait(1, "x", Duration::from_secs(1)).is_err());
        assert!(t.elapsed() < Duration::from_secs(5), "{:?}", t.elapsed());
        // a line past LINE_MAX drops the server instead of growing without end
        let mut s = sh("dd if=/dev/zero bs=1000 count=5000 2>/dev/null | tr '\\0' a; sleep 30");
        let t = Instant::now();
        let e = s.wait(1, "x", Duration::from_secs(20)).unwrap_err();
        assert!(
            e.contains("MiB") && t.elapsed() < Duration::from_secs(15),
            "{e}"
        );
        // the answer itself still arrives
        let mut s = sh("echo '{\"jsonrpc\":\"2.0\",\"method\":\"n\"}'; echo '{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":7}'; sleep 5");
        assert_eq!(s.wait(1, "x", Duration::from_secs(5)).unwrap(), json!(7));
    }

    #[test]
    fn names_and_the_config_file() {
        assert!(name_ok("github") && !name_ok("a-b") && !name_ok(""));
        assert_eq!(full("gh", "search repos!"), "gh-search_repos_");
        let h = std::env::temp_dir().join(format!("pacwiz-mcp-{}", crate::lab::now_id()));
        let a = |s: &str| s.split(' ').map(String::from).collect::<Vec<_>>();
        cli(&h, &a("add gh -e TOKEN=x -- npx -y server")).unwrap();
        let s = servers(&h);
        assert_eq!(s["gh"]["command"], "npx");
        assert_eq!(s["gh"]["args"], json!(["-y", "server"]));
        assert_eq!(s["gh"]["env"]["TOKEN"], "x");
        assert!(cli(&h, &a("add a-b -- x")).is_err());
        cli(&h, &a("rm gh")).unwrap();
        assert!(servers(&h).is_empty());
        let _ = std::fs::remove_dir_all(&h);
    }
}
