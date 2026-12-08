//! Sessions, memory and outcomes.
//! - A session is a lab plus the questions asked in it (session.jsonl). The interactive screen
//!   reopens the last one (setting `session`, on by default); `pacwiz que -c` continues it. Each new
//!   question carries the earlier ones as plain text, so it works the same with every provider.
//! - Memory is a short file of notes the model keeps with the `remember` tool (setting `memory`,
//!   on by default), read at the start of every question. Each note is shown when written, and
//!   `pacwiz memory` lists or clears them, since a note can steer later answers.
//! - An outcome is what a question produced, in one file: outcome.json in its lab.

use crate::lab::Lab;
use serde_json::{json, Value};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Earlier turns carried into a new question, and how much of each answer.
const TURNS: usize = 8;
const ANSWER_CHARS: usize = 1500;
/// Memory: at most this many bytes are read into a question; notes longer than NOTE are cut.
const MEMORY_BYTES: usize = 4000;
const NOTE: usize = 300;

fn on(var: &str) -> bool {
    std::env::var(var).map_or(true, |v| v != "0")
}

pub fn enabled() -> bool {
    on("PACWIZ_SESSION")
}

pub fn memory_on() -> bool {
    on("PACWIZ_MEMORY")
}

/// The questions and answers of a session so far.
pub fn history(lab: &Path) -> Vec<(String, String)> {
    std::fs::read_to_string(lab.join("session.jsonl"))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .map(|v| {
            (
                v["q"].as_str().unwrap_or("").to_string(),
                v["a"].as_str().unwrap_or("").to_string(),
            )
        })
        .collect()
}

pub fn append(home: &Path, lab: &Path, q: &str, a: &str) {
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(lab.join("session.jsonl"))
    {
        let _ = writeln!(f, "{}", json!({"q": q, "a": a}));
    }
    let _ = std::fs::write(home.join("session"), lab.display().to_string());
}

/// The lab of the last session, if it still exists.
pub fn last(home: &Path) -> Option<PathBuf> {
    let p = PathBuf::from(std::fs::read_to_string(home.join("session")).ok()?.trim());
    p.join("session.jsonl").is_file().then_some(p)
}

/// The question the user asked, without the earlier turns `with_context` put in front of it.
pub fn asked(q: &str) -> &str {
    if q.starts_with("Earlier in this session") {
        if let Some(i) = q.rfind("\nNow: ") {
            return &q[i + 6..];
        }
    }
    q
}

/// The question as the model sees it: the earlier turns of the session, then the new question.
pub fn with_context(hist: &[(String, String)], q: &str) -> String {
    if hist.is_empty() {
        return q.to_string();
    }
    let mut s = String::from(
        "Earlier in this session (the same lab, so packages installed then are still there):\n",
    );
    for (pq, pa) in hist.iter().rev().take(TURNS).rev() {
        let a: String = pa.chars().take(ANSWER_CHARS).collect();
        s.push_str(&format!("\nQ: {pq}\nA: {a}\n"));
    }
    s.push_str(&format!("\nNow: {q}"));
    s
}

pub fn memory_path(home: &Path) -> PathBuf {
    home.join("memory.md")
}

/// The notes, newest last, cut to what fits in a question.
pub fn memory(home: &Path) -> String {
    let s = std::fs::read_to_string(memory_path(home)).unwrap_or_default();
    let start = s.len().saturating_sub(MEMORY_BYTES);
    // start on a line boundary
    let start = s[start..]
        .find('\n')
        .map_or(start, |i| if start == 0 { 0 } else { start + i + 1 });
    s[start..].trim().to_string()
}

/// Keep a note: one line, cut to NOTE characters, not repeated.
pub fn remember(home: &Path, note: &str) -> Result<String, String> {
    let n: String = note
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(NOTE)
        .collect();
    if n.is_empty() {
        return Err("an empty note".into());
    }
    let cur = std::fs::read_to_string(memory_path(home)).unwrap_or_default();
    if cur.lines().any(|l| l.trim_start_matches("- ") == n) {
        return Ok("already noted".into());
    }
    let _ = std::fs::create_dir_all(home);
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(memory_path(home))
        .map_err(|e| e.to_string())?;
    writeln!(f, "- {n}").map_err(|e| e.to_string())?;
    eprintln!("  remembered: {n}");
    Ok("noted".into())
}

/// What one question produced: the question, the answer, the code that ran and the packages
/// loaded, from the lab's record. Written to outcome.json beside it.
pub fn outcome(lab: &Lab, q: &str, answer: &str) -> Value {
    let log = std::fs::read_to_string(lab.dir.join("log.jsonl")).unwrap_or_default();
    let mut code = vec![];
    let mut pkgs: Vec<String> = vec![];
    for v in log
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
    {
        if v["tool"] == "run" && v["status"] == 0 {
            code.push(json!({"lang": v["input"]["lang"].as_str().unwrap_or("r"), "code": v["input"]["code"]}));
        }
        for p in v["pkgs"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            if !pkgs.iter().any(|x| x == p) {
                pkgs.push(p.to_string());
            }
        }
    }
    let o = json!({"question": asked(q), "answer": answer, "code": code, "packages": pkgs, "lab": lab.id()});
    let _ = std::fs::write(
        lab.dir.join("outcome.json"),
        serde_json::to_string_pretty(&o).unwrap_or_default(),
    );
    o
}

/// Before a run or install with the `confirm` setting on: show what will happen, ask in the
/// terminal. Without a terminal nothing can say yes, so the answer is no.
pub fn confirm(name: &str, args: &Value) -> bool {
    if std::env::var("PACWIZ_CONFIRM").map_or(true, |v| v != "1") {
        return true;
    }
    let what = match name {
        "run" => {
            let code = args["code"].as_str().unwrap_or("");
            let lines: Vec<&str> = code.lines().take(30).collect();
            format!(
                "run {}:\n    {}{}",
                args["lang"].as_str().unwrap_or("r"),
                lines.join("\n    "),
                if code.lines().count() > 30 {
                    "\n    ..."
                } else {
                    ""
                }
            )
        }
        "install" => format!("install {}", args["pkgs"]),
        _ => format!("{name} {args}"),
    };
    eprintln!("\n  the model wants to {what}");
    crate::sys::ask("  allow it?")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sessions_memory_and_context() {
        let h = std::env::temp_dir().join(format!("pacwiz-sess-{}", crate::lab::now_id()));
        let lab = h.join("labs").join("1");
        std::fs::create_dir_all(&lab).unwrap();
        assert!(last(&h).is_none());
        append(&h, &lab, "median of mpg?", "19.2");
        append(&h, &lab, "and the mean?", "20.09");
        assert_eq!(last(&h).unwrap(), lab);
        let hist = history(&lab);
        assert_eq!(hist.len(), 2);
        let q = with_context(&hist, "which is larger?");
        assert!(q.contains("Q: median of mpg?\nA: 19.2") && q.ends_with("Now: which is larger?"));
        assert_eq!(with_context(&[], "x"), "x");
        assert_eq!(asked(&q), "which is larger?");
        assert_eq!(asked("plain"), "plain");
        // only the last TURNS turns are carried
        let many: Vec<(String, String)> = (0..20).map(|i| (format!("q{i}"), "a".into())).collect();
        let c = with_context(&many, "z");
        assert!(!c.contains("Q: q0\n") && c.contains("Q: q19\n"));
        assert_eq!(remember(&h, "  user  prefers   fixest ").unwrap(), "noted");
        assert_eq!(
            remember(&h, "user prefers fixest").unwrap(),
            "already noted"
        );
        assert!(remember(&h, "   ").is_err());
        assert_eq!(memory(&h), "- user prefers fixest");
        let long = "x".repeat(1000);
        remember(&h, &long).unwrap();
        assert!(memory(&h).lines().last().unwrap().len() <= NOTE + 2);
        let _ = std::fs::remove_dir_all(&h);
    }
}
