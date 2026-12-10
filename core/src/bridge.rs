//! pacwiz bridge: this machine's side of a Claude Managed Agents session. The agent's loop runs at
//! Anthropic; its custom tools run here. The bridge holds the session's event stream open (no
//! inbound networking), runs each `agent.custom_tool_use` through pacwiz's own tools (sandbox,
//! approvals, labs and records included) and posts the `user.custom_tool_result` back. Calls the
//! agent's permission policy sends to you (`evaluated_permission: "ask"`) are asked in this
//! terminal; with nobody there they are denied.
//!
//!   pacwiz bridge --tools          the custom tool definitions to give the agent (JSON)
//!   pacwiz bridge SESSION_ID       serve that session's tool calls until it ends
//!
//! The tools are named pacwiz-find, pacwiz-run, ... so they never collide with the agent's own.

use crate::lab::Lab;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::io::BufRead;
use std::time::Duration;

const VERSION: &str = "2026-10-21";
const BETA: &str = "managed-agents-2026-04-01";
pub const PREFIX: &str = "pacwiz-";

/// pacwiz's tools as Managed Agents custom tools.
pub fn tools_json(lab: &Lab) -> Value {
    let defs = crate::tools::defs(lab.allow_install, lab.allow_update);
    json!(defs
        .iter()
        .map(|d| json!({
            "type": "custom",
            "name": format!("{PREFIX}{}", d["name"].as_str().unwrap_or("")),
            "description": d["description"],
            "input_schema": d["schema"],
        }))
        .collect::<Vec<_>>())
}

/// The JSON of one SSE `data:` line.
pub fn sse_data(line: &str) -> Option<Value> {
    serde_json::from_str(line.strip_prefix("data:")?.trim()).ok()
}

/// What to send back for one event, if anything. `approve` decides a paused tool call.
pub fn respond(ev: &Value, lab: &mut Lab, approve: &dyn Fn(&str) -> bool) -> Option<Value> {
    let id = ev["id"].as_str()?;
    match ev["type"].as_str()? {
        "agent.custom_tool_use" => {
            let name = ev["name"].as_str().unwrap_or("");
            let (text, err) = match name.strip_prefix(PREFIX) {
                Some(t) => {
                    eprintln!("  > {} {}", crate::guard::term(name), brief(&ev["input"]));
                    crate::tools::call(lab, t, &ev["input"])
                }
                None => (format!("{name} is not a pacwiz tool"), true),
            };
            Some(
                json!({"type": "user.custom_tool_result", "custom_tool_use_id": id,
                        "content": [{"type": "text", "text": text}], "is_error": err}),
            )
        }
        "agent.tool_use" | "agent.mcp_tool_use" if ev["evaluated_permission"] == "ask" => {
            let what = format!(
                "the agent wants to use {}: {}",
                crate::guard::term(ev["name"].as_str().unwrap_or("a tool")),
                brief(&ev["input"])
            );
            let ok = approve(&what);
            Some(json!({"type": "user.tool_confirmation", "tool_use_id": id,
                        "result": if ok { "allow" } else { "deny" }}))
        }
        _ => None,
    }
}

/// A short, printable form of what the agent sent (its words can carry escape sequences).
fn brief(v: &Value) -> String {
    crate::guard::term(&v.to_string().chars().take(160).collect::<String>())
}

struct Api {
    base: String,
    key: (String, String),
    session: String,
}

impl Api {
    fn new(session: &str) -> Result<Api, String> {
        let key = match (
            std::env::var("ANTHROPIC_API_KEY"),
            std::env::var("ANTHROPIC_AUTH_TOKEN"),
        ) {
            (Ok(k), _) if !k.is_empty() => ("x-api-key".into(), k),
            (_, Ok(t)) if !t.is_empty() => ("authorization".into(), format!("Bearer {t}")),
            _ => {
                return Err("pacwiz bridge needs ANTHROPIC_API_KEY (pacwiz setup stores it)".into())
            }
        };
        if session.is_empty()
            || !session
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            return Err(format!("{session:?} does not look like a session id"));
        }
        let base = crate::prov::with_scheme(
            &std::env::var("ANTHROPIC_BASE_URL")
                .unwrap_or_else(|_| "https://api.anthropic.com".into()),
        );
        crate::prov::key_safe(&base)?;
        Ok(Api {
            base,
            key,
            session: session.into(),
        })
    }

    fn moved(&self, r: &ureq::http::Response<ureq::Body>) -> Result<(), String> {
        if r.status().is_redirection() {
            Err(crate::prov::moved(&self.base, r))
        } else {
            Ok(())
        }
    }

    fn url(&self, path: &str) -> String {
        format!("{}/v1/sessions/{}{path}", self.base, self.session)
    }

    /// The key, on a request that follows no redirect (see prov::keyed): a 3xx is an error.
    fn auth<B>(&self, r: ureq::RequestBuilder<B>) -> ureq::RequestBuilder<B> {
        crate::prov::keyed(r, &self.base)
            .header(&self.key.0, &self.key.1)
            .header("anthropic-version", VERSION)
            .header("anthropic-beta", BETA)
    }

    fn send(&self, ev: Value) -> Result<(), String> {
        self.auth(ureq::post(&self.url("/events")))
            .config()
            .timeout_global(Some(Duration::from_secs(60)))
            .build()
            .send_json(json!({"events": [ev]}))
            .map_err(|e| format!("sending the result failed: {e}"))
            .and_then(|r| self.moved(&r))
    }

    /// Every event so far, oldest first (all pages).
    fn history(&self) -> Result<Vec<Value>, String> {
        let mut out = vec![];
        let mut page: Option<String> = None;
        loop {
            let mut r = self
                .auth(ureq::get(&self.url("/events")))
                .config()
                .timeout_global(Some(Duration::from_secs(60)))
                .build();
            if let Some(p) = &page {
                r = r.query("page", p);
            }
            let r = r
                .call()
                .map_err(|e| format!("listing the session's events failed: {e}"))?;
            self.moved(&r)?;
            let v: Value = r.into_body().read_json().map_err(|e| e.to_string())?;
            out.extend(v["data"].as_array().cloned().unwrap_or_default());
            match v["next_page"].as_str() {
                Some(p) if !p.is_empty() => page = Some(p.to_string()),
                _ => return Ok(out),
            }
        }
    }
}

/// Events in the history that still wait for an answer from this side.
pub fn unanswered(hist: &[Value]) -> Vec<Value> {
    let answered: HashSet<&str> = hist
        .iter()
        .filter_map(|e| {
            e["custom_tool_use_id"]
                .as_str()
                .or(e["tool_use_id"].as_str())
        })
        .collect();
    hist.iter()
        .filter(|e| {
            let t = e["type"].as_str().unwrap_or("");
            (t == "agent.custom_tool_use"
                || (matches!(t, "agent.tool_use" | "agent.mcp_tool_use")
                    && e["evaluated_permission"] == "ask"))
                && !answered.contains(e["id"].as_str().unwrap_or(""))
        })
        .cloned()
        .collect()
}

pub fn run(session: &str, lab: &mut Lab) -> Result<(), String> {
    let api = Api::new(session)?;
    let approve = |what: &str| {
        eprintln!("\n  {what}");
        crate::sys::ask("  allow it?")
    };
    let mut seen: HashSet<String> = HashSet::new();
    eprintln!(
        "pacwiz bridge: session {session}, lab {} (Ctrl-C to stop)",
        lab.id()
    );
    loop {
        // open the stream first, then catch up from the history, so nothing falls between them
        let stream = api
            .auth(ureq::get(&api.url("/events/stream")))
            .header("accept", "text/event-stream")
            .call()
            .map_err(|e| format!("opening the event stream failed: {e}"))?;
        api.moved(&stream)?;
        for ev in unanswered(&api.history()?) {
            if let Some(id) = ev["id"].as_str() {
                seen.insert(id.to_string());
            }
            if let Some(out) = respond(&ev, lab, &approve) {
                api.send(out)?;
            }
        }
        for line in std::io::BufReader::new(stream.into_body().into_reader()).lines() {
            let Ok(line) = line else { break };
            let Some(ev) = sse_data(&line) else { continue };
            let id = ev["id"].as_str().unwrap_or("").to_string();
            if !id.is_empty() && !seen.insert(id) {
                continue;
            }
            match ev["type"].as_str().unwrap_or("") {
                "agent.message" => {
                    for b in ev["content"].as_array().into_iter().flatten() {
                        if let Some(t) = b["text"].as_str() {
                            println!("{}", crate::guard::term(t));
                        }
                    }
                }
                "session.error" => eprintln!("  session error: {}", brief(&ev)),
                "session.status_terminated" | "session.deleted" => {
                    eprintln!("  the session ended");
                    return Ok(());
                }
                _ => {
                    if let Some(out) = respond(&ev, lab, &approve) {
                        api.send(out)?;
                    }
                }
            }
        }
        // the stream dropped: reopen it and catch up
        eprintln!("  stream closed; reconnecting");
        std::thread::sleep(Duration::from_secs(2));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lab() -> Lab {
        let d = std::env::temp_dir().join(format!("pacwiz-bridge-{}", crate::lab::now_id()));
        Lab::open(d, false).unwrap()
    }

    #[test]
    fn events_get_the_right_answers() {
        let mut l = lab();
        assert_eq!(sse_data("data: {\"type\":\"x\"}").unwrap()["type"], "x");
        assert!(sse_data("event: agent.message").is_none());
        // a pacwiz tool runs here and its result goes back with the same id
        let ev = json!({"type": "agent.custom_tool_use", "id": "sevt_1", "name": "pacwiz-skill", "input": {"name": "no-such-skill"}});
        let out = respond(&ev, &mut l, &|_| false).unwrap();
        assert_eq!(out["type"], "user.custom_tool_result");
        assert_eq!(out["custom_tool_use_id"], "sevt_1");
        // another tool name is refused, not run
        let ev =
            json!({"type": "agent.custom_tool_use", "id": "sevt_2", "name": "bash", "input": {}});
        let out = respond(&ev, &mut l, &|_| true).unwrap();
        assert_eq!(out["is_error"], true);
        // a paused call is answered by approve; nobody there means deny
        let ev = json!({"type": "agent.tool_use", "id": "sevt_3", "name": "bash", "input": {"command": "ls"}, "evaluated_permission": "ask"});
        assert_eq!(respond(&ev, &mut l, &|_| false).unwrap()["result"], "deny");
        assert_eq!(respond(&ev, &mut l, &|_| true).unwrap()["result"], "allow");
        // allowed calls and messages need no answer
        assert!(respond(
            &json!({"type": "agent.tool_use", "id": "x", "evaluated_permission": "allow"}),
            &mut l,
            &|_| true
        )
        .is_none());
        assert!(respond(
            &json!({"type": "agent.message", "id": "y"}),
            &mut l,
            &|_| true
        )
        .is_none());
        // catching up: only calls without an answer
        let hist = vec![
            json!({"type": "agent.custom_tool_use", "id": "a"}),
            json!({"type": "user.custom_tool_result", "custom_tool_use_id": "a"}),
            json!({"type": "agent.custom_tool_use", "id": "b"}),
            json!({"type": "agent.tool_use", "id": "c", "evaluated_permission": "ask"}),
            json!({"type": "user.tool_confirmation", "tool_use_id": "c"}),
        ];
        let u = unanswered(&hist);
        assert_eq!(u.len(), 1);
        assert_eq!(u[0]["id"], "b");
        // every definition is a prefixed custom tool with a schema
        let t = tools_json(&l);
        assert!(t.as_array().unwrap().iter().all(|d| d["type"] == "custom"
            && d["name"].as_str().unwrap().starts_with(PREFIX)
            && d["input_schema"].is_object()));
        let _ = std::fs::remove_dir_all(&l.dir);
    }
}
