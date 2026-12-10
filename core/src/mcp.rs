//! MCP server over stdio: newline-delimited JSON-RPC 2.0. Claude Code, Codex, Gemini CLI and every
//! language client talk to pacwiz through this.

use crate::lab::Lab;
use crate::tools;
use serde_json::{json, Value};
use std::io::{self, BufRead, Write};
use std::path::PathBuf;

pub struct State {
    pub home: PathBuf,
    pub lab_dir: Option<PathBuf>,
    pub allow_install: bool,
    pub here: bool,
    pub allow_update: bool,
    pub allow_net: bool,
    lab: Option<Lab>,
}

impl State {
    pub fn new(home: PathBuf, lab_dir: Option<PathBuf>, allow_install: bool) -> State {
        State {
            home,
            lab_dir,
            allow_install,
            here: false,
            allow_update: false,
            allow_net: std::env::var("PACWIZ_NET").is_ok_and(|v| v == "1"),
            lab: None,
        }
    }

    fn lab(&mut self) -> io::Result<&mut Lab> {
        if self.lab.is_none() {
            self.lab = Some(match &self.lab_dir {
                Some(d) => Lab::open(d.clone(), self.allow_install)?,
                None => Lab::new(&self.home, self.allow_install)?,
            });
            if let Some(l) = self.lab.as_mut() {
                l.here = self.here;
                l.allow_update = self.allow_update;
                l.allow_net = self.allow_net;
                l.live = false; // stdout is the protocol; progress would only reach stderr anyway
            }
        }
        Ok(self.lab.as_mut().unwrap())
    }
}

const PROTO: &str = "2025-06-18";

fn err(id: Value, code: i64, msg: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": msg}})
}

/// One request line in, at most one response out (notifications get none).
pub fn handle(st: &mut State, line: &str) -> Option<Value> {
    let req: Value = match serde_json::from_str(line) {
        Ok(v) => v,
        Err(e) => return Some(err(Value::Null, -32700, &format!("parse error: {e}"))),
    };
    let id = req.get("id").cloned();
    let method = req["method"].as_str().unwrap_or("");
    let id = id?; // no id: a notification, no reply
    let ok = |r: Value| Some(json!({"jsonrpc": "2.0", "id": id.clone(), "result": r}));
    match method {
        "initialize" => {
            let v = req["params"]["protocolVersion"].as_str().unwrap_or(PROTO);
            ok(json!({
                "protocolVersion": v,
                "capabilities": {"tools": {}},
                "serverInfo": {"name": "pacwiz", "version": env!("PACWIZ_VERSION")},
                "instructions": crate::agent::system(),
            }))
        }
        "ping" => ok(json!({})),
        "tools/list" => {
            let t: Vec<Value> = tools::defs(st.allow_install, st.allow_update)
                .into_iter()
                .map(|d| json!({"name": d["name"], "description": d["description"], "inputSchema": d["schema"]}))
                .collect();
            ok(json!({"tools": t}))
        }
        "tools/call" => {
            let name = req["params"]["name"].as_str().unwrap_or("").to_string();
            let args = req["params"]["arguments"].clone();
            match st.lab() {
                Err(e) => Some(err(id, -32603, &format!("cannot create lab: {e}"))),
                Ok(lab) => {
                    let (txt, is_err) = tools::call(lab, &name, &args);
                    ok(json!({"content": [{"type": "text", "text": txt}], "isError": is_err}))
                }
            }
        }
        _ => Some(err(id, -32601, &format!("method not found: {method}"))),
    }
}

pub fn serve(mut st: State) -> io::Result<()> {
    // the client is on stdin and stdout: nobody at a terminal is asked (see sys::ask)
    crate::sys::SERVING.store(true, std::sync::atomic::Ordering::Relaxed);
    let stdin = io::stdin();
    let mut out = io::stdout().lock();
    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        if let Some(r) = handle(&mut st, &line) {
            writeln!(out, "{r}")?;
            out.flush()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn st() -> State {
        State::new(
            std::env::temp_dir().join(format!("pacwiz-test-mcp-{}", crate::lab::now_id())),
            None,
            false,
        )
    }

    #[test]
    fn handshake_list_and_errors() {
        let mut s = st();
        let r = handle(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26"}}"#).unwrap();
        assert_eq!(r["result"]["protocolVersion"], "2025-03-26");
        assert!(handle(
            &mut s,
            r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#
        )
        .is_none());
        let r = handle(
            &mut s,
            r#"{"jsonrpc":"2.0","id":"x","method":"tools/list"}"#,
        )
        .unwrap();
        assert_eq!(r["id"], "x");
        assert_eq!(r["result"]["tools"].as_array().unwrap().len(), 12);
        assert!(r["result"]["tools"][0]["inputSchema"].is_object());
        assert_eq!(handle(&mut s, "{nope").unwrap()["error"]["code"], -32700);
        assert_eq!(
            handle(&mut s, r#"{"jsonrpc":"2.0","id":2,"method":"x/y"}"#).unwrap()["error"]["code"],
            -32601
        );
        let r = handle(&mut s, r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"bogus","arguments":{}}}"#).unwrap();
        assert_eq!(r["result"]["isError"], true);
        let _ = std::fs::remove_dir_all(&s.home);
    }
}
