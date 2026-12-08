//! The agents of one interactive session: the main one, the subtasks it starts, and questions sent
//! to the background with /bg. Each has a lab, a status and a log of its steps; /agents lists them,
//! /open N shows one's conversation and lets you go on talking to it.
//!
//! A thread works for at most one task (CUR). The foreground thread is ARMED: Ctrl-C (agent::STOP)
//! stops what it runs, and only it may ask the user anything; background tasks get "no" to every
//! question and are stopped with /stop N.

use std::cell::Cell;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct Task {
    pub id: usize,
    pub kind: &'static str,
    pub parent: Option<usize>,
    pub question: String,
    pub lab: PathBuf,
    pub status: &'static str,
    pub steps: usize,
    pub secs: f64,
    pub log: Vec<String>,
    pub answer: String,
    pub stop: Arc<AtomicBool>,
}

static TASKS: Mutex<Vec<Task>> = Mutex::new(Vec::new());

thread_local! {
    static CUR: Cell<Option<usize>> = const { Cell::new(None) };
    static ARMED: Cell<bool> = const { Cell::new(false) };
}

/// This thread is the one at the terminal (Ctrl-C and questions to the user reach it).
pub fn arm(on: bool) {
    ARMED.with(|a| a.set(on));
}

pub fn armed() -> bool {
    ARMED.with(Cell::get)
}

pub fn current() -> Option<usize> {
    CUR.with(Cell::get)
}

/// Work for task `id` on this thread until the returned value is dropped.
pub struct Working(Option<usize>);
pub fn work_for(id: usize) -> Working {
    Working(CUR.with(|c| c.replace(Some(id))))
}
impl Drop for Working {
    fn drop(&mut self) {
        CUR.with(|c| c.set(self.0));
    }
}

pub fn add(kind: &'static str, parent: Option<usize>, question: &str, lab: PathBuf) -> usize {
    let mut t = TASKS.lock().unwrap();
    let id = t.len();
    t.push(Task {
        id,
        kind,
        parent,
        question: question.to_string(),
        lab,
        status: if kind == "main" { "active" } else { "running" },
        steps: 0,
        secs: 0.0,
        log: vec![],
        answer: String::new(),
        stop: Arc::new(AtomicBool::new(false)),
    });
    id
}

pub fn update(id: usize, f: impl FnOnce(&mut Task)) {
    if let Some(t) = TASKS.lock().unwrap().get_mut(id) {
        f(t);
    }
}

pub fn get(id: usize) -> Option<Task> {
    TASKS.lock().unwrap().get(id).cloned()
}

pub fn all() -> Vec<Task> {
    TASKS.lock().unwrap().clone()
}

/// A step line: into the current task's log, and on the terminal unless it belongs to a
/// background task (or `quiet`).
pub fn note(line: String, quiet: bool) {
    let cur = current();
    if let Some(id) = cur {
        update(id, |t| t.log.push(line.clone()));
    }
    if !quiet && (cur.is_none() || ARMED.with(Cell::get)) {
        eprintln!("{line}");
    }
}

/// The work on this thread should stop: Ctrl-C at the terminal, or /stop for its task.
pub fn stopped() -> bool {
    let armed = ARMED.with(Cell::get);
    (armed && crate::agent::STOP.load(Ordering::SeqCst))
        || current()
            .and_then(get)
            .is_some_and(|t| t.stop.load(Ordering::SeqCst))
}

/// Only the foreground may ask the user: a background task would talk over the prompt.
pub fn can_ask() -> bool {
    current().is_none() || ARMED.with(Cell::get)
}

/// The /agents table.
pub fn table(focus: usize) -> String {
    let t = all();
    if t.is_empty() {
        return "  no agents yet".into();
    }
    let mut s = String::from("   #  agent        status    steps   time  question\n");
    for x in &t {
        let indent = if x.parent.is_some() { "  └ " } else { "" };
        let q: String = x
            .question
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
            .take(56)
            .collect();
        s.push_str(&format!(
            "{} {:>2}  {:<11}  {:<8}  {:>5}  {:>5.0}s  {indent}{q}\n",
            if x.id == focus { "›" } else { " " },
            x.id,
            x.kind,
            x.status,
            x.steps,
            x.secs
        ));
    }
    s.push_str("\n  /open N to read one and talk to it · /back to the main session · /stop N");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tasks_log_and_stop_per_thread() {
        let a = add("background", None, "q one", PathBuf::from("/l/a"));
        let h = std::thread::spawn(move || {
            let _w = work_for(a);
            note("  + run".into(), false);
            assert!(!can_ask(), "a background task never asks");
            assert!(!stopped());
            update(a, |t| t.stop.store(true, Ordering::SeqCst));
            assert!(stopped(), "/stop reaches it");
        });
        h.join().unwrap();
        assert_eq!(get(a).unwrap().log, vec!["  + run".to_string()]);
        assert!(current().is_none() && can_ask());
        assert!(table(a).contains("background"));
    }
}
