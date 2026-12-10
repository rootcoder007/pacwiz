//! `pacwiz audit`: the blue team's view. How this machine's pacwiz is set up, where that leaves
//! openings, and what the defences stopped (from every lab's decisions.jsonl). Exits non-zero
//! when a setting leaves an opening, so it can run in a script or a scheduled check.

use serde_json::Value;
use std::path::Path;

struct Report {
    lines: Vec<String>,
    risky: usize,
}

impl Report {
    fn ok(&mut self, what: &str) {
        self.lines.push(format!("  ✓ {what}"));
    }
    fn risk(&mut self, what: &str) {
        self.risky += 1;
        self.lines.push(format!("  ! risk: {what}"));
    }
    fn info(&mut self, what: &str) {
        self.lines.push(format!("  · {what}"));
    }
}

/// A site entry that covers far more than one service.
fn too_broad(h: &str) -> bool {
    let h = h
        .trim()
        .trim_start_matches("*.")
        .trim_start_matches('.')
        .split(':')
        .next()
        .unwrap_or("");
    h.is_empty() || h == "*" || !h.contains('.')
}

pub fn run(home: &Path) -> (String, bool) {
    let c = crate::fmt::color(true);
    let mut r = Report {
        lines: vec![],
        risky: 0,
    };
    r.lines.push(crate::fmt::head("setup", c));

    match crate::approvals::mode().as_str() {
        "off" => r.risk("approvals are off: every step the model takes goes ahead (pacwiz config set approvals auto)"),
        m => r.ok(&format!("approvals: {m}")),
    }
    match (crate::sandbox::mode().as_str(), crate::sandbox::kind()) {
        ("off", _) => r.risk("the sandbox is off: model code runs with your permissions (pacwiz config set sandbox auto)"),
        (_, None) => r.risk("no sandbox on this system: model code runs with your permissions (Linux: install bubblewrap)"),
        (_, Some(k)) => r.ok(&format!("sandbox: {k}")),
    }
    if std::env::var("PACWIZ_NET").is_ok_and(|v| v == "1") {
        r.risk("net is 1: code the model writes may reach any site (list sites in hosts instead)");
    } else {
        r.ok("model code has no network beyond the hosts setting");
    }
    let hosts = crate::egress::hosts();
    let broad: Vec<&String> = hosts.iter().filter(|h| too_broad(h)).collect();
    if !broad.is_empty() {
        r.risk(&format!(
            "hosts covers whole domains or more: {}",
            broad
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    } else if !hosts.is_empty() {
        r.ok(&format!(
            "{} site(s) allowed: {}",
            hosts.len(),
            hosts.join(", ")
        ));
    }
    let writers: Vec<String> = crate::egress::routes()
        .iter()
        .filter(|x| x.write)
        .map(|x| x.name.clone())
        .collect();
    if !writers.is_empty() {
        r.info(&format!(
            "keys allowed to write (keyhosts NAME:write): {}",
            writers.join(", ")
        ));
    }
    match crate::secrets::read(home) {
        Ok(k) => r.ok(&format!(
            "keys.env: readable by you only ({} key(s))",
            k.len()
        )),
        Err(e) => r.risk(&format!("keys.env: {e}")),
    }
    let secret_env: Vec<String> = std::env::vars_os()
        .map(|(k, _)| k.to_string_lossy().into_owned())
        .filter(|k| crate::sandbox::secretish(k))
        .collect();
    if !secret_env.is_empty() {
        r.info(&format!(
            "{} secret variable(s) in this environment, kept from model code: {}",
            secret_env.len(),
            secret_env.join(", ")
        ));
    }
    let mcp = crate::mcpc::servers(home);
    if !mcp.is_empty() {
        r.info(&format!(
            "MCP servers run outside the sandbox, and each call of theirs asks you: {}",
            mcp.keys().cloned().collect::<Vec<_>>().join(", ")
        ));
    }
    for s in crate::skills::list(home) {
        let text = std::fs::read_to_string(s.dir.join("SKILL.md")).unwrap_or_default();
        let found = crate::guard::scan(&text);
        if !found.is_empty() {
            r.risk(&format!(
                "skill {} ({}) carries {}",
                s.name,
                s.from,
                found.join("; ")
            ));
        }
        if s.from == "pacwiz" {
            let src = std::fs::read_to_string(s.dir.join("SOURCE")).unwrap_or_default();
            if src.lines().nth(2).is_none_or(|l| l.trim().len() < 40) {
                r.info(&format!("skill {} has no recorded commit (added before pacwiz pinned skills): pacwiz skill add again to pin it", s.name));
            }
        }
    }
    let notes = std::fs::read_to_string(crate::session::memory_path(home)).unwrap_or_default();
    let found = crate::guard::scan(&notes);
    if !found.is_empty() {
        r.risk(&format!(
            "the model's notes carry {} (pacwiz memory clear)",
            found.join("; ")
        ));
    }

    // what the defences did, from every lab
    r.lines.push(String::new());
    r.lines.push(crate::fmt::head("what was stopped", c));
    let mut events: Vec<Value> = vec![];
    if let Ok(rd) = std::fs::read_dir(home.join("labs")) {
        for e in rd.flatten() {
            // a lab is the model's to write: a link there to /dev/zero or a FIFO must not hang the audit
            if let Ok(t) = crate::lab::read_lab_file(
                &e.path(),
                &e.path().join("decisions.jsonl"),
                crate::lab::LOG_MAX,
            ) {
                events.extend(
                    t.lines()
                        .filter_map(|l| serde_json::from_str::<Value>(l).ok()),
                );
            }
        }
    }
    let count = |f: &dyn Fn(&Value) -> bool| events.iter().filter(|e| f(e)).count();
    let by = |e: &Value, b: &str| e["by"].as_str() == Some(b);
    let stopped = |e: &Value| e["allowed"] == false;
    let rows = [
        (
            "injected text found in what the model read",
            count(&|e| by(e, "guard")),
        ),
        (
            "sites blocked (not on the hosts list)",
            count(&|e| by(e, "hosts setting")),
        ),
        (
            "keys withheld from requests that write",
            count(&|e| by(e, "keyhosts")),
        ),
        (
            "packages refused (not in their registry)",
            count(&|e| by(e, "registry check")),
        ),
        ("steps you declined", count(&|e| by(e, "you") && stopped(e))),
        (
            "steps the check model stopped",
            count(&|e| by(e, "check model") && stopped(e)),
        ),
    ];
    for (what, n) in rows {
        r.info(&format!("{n:>5}  {what}"));
    }
    let mut notable: Vec<&Value> = events
        .iter()
        .filter(|e| stopped(e) || by(e, "guard"))
        .collect();
    notable.sort_by_key(|e| e["t"].as_u64().unwrap_or(0));
    if !notable.is_empty() {
        r.lines.push(String::new());
        r.lines.push(crate::fmt::head("latest", c));
        for e in notable.iter().rev().take(10) {
            let step: String = e["step"]
                .as_str()
                .unwrap_or("")
                .lines()
                .next()
                .unwrap_or("")
                .chars()
                .take(70)
                .collect();
            r.info(&crate::guard::term(&format!(
                "{} · {} · {}",
                e["by"].as_str().unwrap_or(""),
                step,
                e["why"].as_str().unwrap_or("")
            )));
        }
    }
    r.lines.push(String::new());
    r.lines.push(if r.risky == 0 {
        "No setting leaves an opening.".into()
    } else {
        format!(
            "{} setting(s) leave an opening (marked risk above).",
            r.risky
        )
    });
    (r.lines.join("\n") + "\n", r.risky == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn broad_sites_are_named() {
        for h in ["*", "com", "*.com", "", ".org"] {
            assert!(too_broad(h), "{h}");
        }
        for h in ["pypi.org", "*.r-project.org", "example.org:8443"] {
            assert!(!too_broad(h), "{h}");
        }
    }
}
