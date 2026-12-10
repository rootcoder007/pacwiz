//! `pacwiz` on its own in a terminal: the banner, a line on what is set up, then questions one
//! after another in the same lab (so what one question installed, the next can use), and a few
//! slash commands. No model yet: it offers `pacwiz setup` first.

use crate::{agent, banner, lab, prov, repos, setup, skills, sys, tools, up};
use std::io::IsTerminal;
use std::io::{BufRead, Write};
use std::path::Path;

pub const HELP: &str = "  /model [NAME]   show or switch the model (e.g. /model ollama:qwen3.5:4b)
  /install        let the model install packages into the lab (on or off)
  /here           answer in your own R/Python and this folder (on or off)
  /net            give the model's code network access (on or off; installs always have it)
  /new            start a fresh session (a new lab, no earlier questions)
  /memory         the notes the model keeps between sessions
  /approvals [M]  show or set: ask (every step), auto (asks about risky steps), off
  /up             what is out of date on this machine
  /repos          copies of this repository, and which one is real
  /skills         skills the model can read
  /setup          choose a model, keys, folders
  /agents         this session's agents: the main one, subtasks, background tasks
  /open N         read agent N's conversation and talk to it (/back returns)
  /bg QUESTION    ask in the background; /stop N stops it
  /quit           leave (or Ctrl-D)";

/// What a typed line means.
#[derive(Debug, PartialEq)]
pub enum Line<'a> {
    Empty,
    Quit,
    Help,
    Model(Option<&'a str>),
    Install,
    Here,
    Net,
    New,
    Up,
    Repos,
    Skills,
    Memory,
    Approvals(Option<&'a str>),
    Setup,
    Agents,
    Open(&'a str),
    Back,
    Bg(&'a str),
    Stop(&'a str),
    Unknown(&'a str),
    Ask(&'a str),
}

pub fn parse(s: &str) -> Line<'_> {
    let s = s.trim();
    if s.is_empty() {
        return Line::Empty;
    }
    let Some(c) = s.strip_prefix('/') else {
        return Line::Ask(s);
    };
    let (cmd, arg) = c.split_once(' ').map_or((c, ""), |(a, b)| (a, b.trim()));
    match cmd {
        "quit" | "exit" | "q" => Line::Quit,
        "help" | "?" => Line::Help,
        "model" => Line::Model(Some(arg).filter(|a| !a.is_empty())),
        "install" => Line::Install,
        "here" => Line::Here,
        "net" => Line::Net,
        "new" => Line::New,
        "up" => Line::Up,
        "repos" => Line::Repos,
        "skills" => Line::Skills,
        "memory" => Line::Memory,
        "approvals" => Line::Approvals(Some(arg).filter(|a| !a.is_empty())),
        "setup" => Line::Setup,
        "agents" | "tasks" => Line::Agents,
        "open" => Line::Open(arg),
        "back" => Line::Back,
        "bg" if !arg.is_empty() => Line::Bg(arg),
        "stop" => Line::Stop(arg),
        _ => Line::Unknown(cmd),
    }
}

fn status(p: &prov::Prov, l: &lab::Lab) -> String {
    format!(
        "model {} · lab {} · install {} · here {} · net {}",
        p.label(),
        l.id(),
        if l.allow_install { "on" } else { "off" },
        if l.here { "on" } else { "off" },
        if l.allow_net { "on" } else { "off" }
    )
}

/// A lab nobody asked anything in is removed on the way out, so opening pacwiz leaves no trace.
fn drop_if_unused(l: &lab::Lab) {
    if l.step == 0 {
        let _ = std::fs::remove_dir_all(&l.dir);
    }
}

pub fn run(home: &Path, steps: usize) -> Result<(), String> {
    let mut p = match prov::Prov::parse(None) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("pacwiz: {e}");
            if !sys::yes("No model is set up. Set one up now?") {
                return Ok(());
            }
            setup::run(home, false)?;
            prov::Prov::parse(None)?
        }
    };
    let inst = std::env::var("PACWIZ_ALLOW_INSTALL").is_ok_and(|v| v == "1");
    let resume = crate::session::enabled()
        .then(|| crate::session::last(home))
        .flatten();
    let mut hist = resume
        .as_deref()
        .map(crate::session::history)
        .unwrap_or_default();
    let mut l = match &resume {
        Some(d) => lab::Lab::open(d.clone(), inst),
        None => lab::Lab::new(home, inst),
    }
    .map_err(|e| e.to_string())?;
    l.live = true;
    l.interactive = sys::interactive();
    l.here = std::env::var("PACWIZ_HERE").is_ok_and(|v| v == "1");
    // this thread is the one at the terminal; the session is agent #main in /agents
    crate::tasks::arm(true);
    let mut main = crate::tasks::add("main", None, "this session", l.dir.clone());
    let mut focus = main;
    let names: Vec<String> = tools::defs(l.allow_install, l.allow_update)
        .iter()
        .filter_map(|d| d["name"].as_str().map(String::from))
        .collect();
    let sk = skills::list(home);
    let group = |want: &[&str]| -> String {
        names
            .iter()
            .filter(|n| want.contains(&n.as_str()))
            .cloned()
            .collect::<Vec<_>>()
            .join(", ")
    };
    let notes = crate::session::memory(home).lines().count();
    let onoff = |b: bool| if b { "on" } else { "off" };
    let facts: Vec<(String, String)> = vec![
        ("Model".into(), p.label()),
        (String::new(), String::new()),
        (
            "Packages".into(),
            group(&["find", "install", "updates", "update"]),
        ),
        ("Code".into(), group(&["run", "help"])),
        ("Projects".into(), group(&["repos", "skill"])),
        (
            "Memory".into(),
            format!(
                "{} · {notes} note(s) kept",
                group(&["remember", "permission"])
            ),
        ),
        (String::new(), String::new()),
        (
            "MCP".into(),
            some(
                crate::mcpc::servers(home).keys().cloned().collect(),
                4,
                "none yet (pacwiz import)",
            ),
        ),
        (
            "Skills".into(),
            some(
                sk.iter().map(|s| s.name.clone()).collect(),
                3,
                "none yet (pacwiz skill add)",
            ),
        ),
        (String::new(), String::new()),
        (
            "Settings".into(),
            format!(
                "approvals {} · network {} · install {} · here {}",
                crate::approvals::mode(),
                onoff(l.allow_net),
                onoff(l.allow_install),
                onoff(l.here)
            ),
        ),
        (
            "Sandbox".into(),
            crate::sandbox::kind().unwrap_or("none").to_string(),
        ),
        (
            "Session".into(),
            if hist.is_empty() {
                "new".to_string()
            } else {
                format!(
                    "resumed · {} question(s) · last \"{}\"",
                    hist.len(),
                    hist.last()
                        .map(|h| h.0.chars().take(40).collect::<String>())
                        .unwrap_or_default()
                )
            },
        ),
    ];
    let size = banner::term_size();
    let cols = size.map_or(120, |s| s.0);
    let color = sys::interactive() && std::env::var_os("NO_COLOR").is_none();
    let panel = banner::welcome(
        &format!(
            "pacwiz {} · {}",
            env!("PACWIZ_VERSION"),
            lab::home().display()
        ),
        &facts,
        &side(home),
        "/help commands · /agents · /new fresh session · Ctrl-D quit",
        cols,
        color,
    );
    if color && std::io::stdin().is_terminal() {
        // a clean screen with the input at the bottom; what was there stays in the scrollback.
        // Below the panel: a blank, the greeting, a blank and the four lines of the input.
        let rows = size.map_or(0, |s| s.1);
        let above = rows.saturating_sub(panel.len() + 7);
        eprint!("{}\x1b[H\x1b[2J{}", "\n".repeat(rows), "\n".repeat(above));
    } else {
        eprintln!();
    }
    for line in panel {
        eprintln!("{line}");
    }
    eprintln!();
    crate::import::offer(home);
    eprintln!("  Type a question, or /help for commands.\n");
    let stdin = std::io::stdin();
    let mut lines = stdin.lock().lines();
    loop {
        let mark = if focus == main {
            "› ".to_string()
        } else {
            format!("#{focus} › ")
        };
        // the framed input needs cursor moves, so only where both ends are a terminal
        let framed = color && std::io::stdin().is_terminal();
        if framed {
            let cols = banner::term_size().map_or(80, |s| s.0);
            eprint!("{}", input_box(&mark, &bar(&p, &l), cols));
        } else {
            eprint!("{mark}");
        }
        let _ = std::io::stderr().flush();
        let next = lines.next();
        if framed {
            // the lower rule and the status line give way to the answer
            eprint!("\x1b[J");
        }
        let Some(Ok(text)) = next else {
            eprintln!();
            drop_if_unused(&l);
            return Ok(());
        };
        match parse(&text) {
            Line::Empty => {}
            Line::Quit => {
                drop_if_unused(&l);
                return Ok(());
            }
            Line::Help => eprintln!("{HELP}"),
            Line::Model(None) => eprintln!("  {}", status(&p, &l)),
            Line::Model(Some(m)) => match prov::Prov::parse(Some(m)) {
                Ok(n) => {
                    p = n;
                    eprintln!("  {}", status(&p, &l));
                }
                Err(e) => eprintln!("  {e}"),
            },
            Line::Install => {
                l.allow_install = !l.allow_install;
                eprintln!("  {}", status(&p, &l));
            }
            Line::Here => {
                l.here = !l.here;
                eprintln!("  {}", status(&p, &l));
            }
            Line::Net => {
                l.allow_net = !l.allow_net;
                eprintln!("  {}", status(&p, &l));
            }
            Line::New => {
                let (inst, here, net) = (l.allow_install, l.here, l.allow_net);
                drop_if_unused(&l);
                hist.clear();
                l = lab::Lab::new(home, inst).map_err(|e| e.to_string())?;
                l.live = true;
                l.interactive = sys::interactive();
                l.here = here;
                l.allow_net = net;
                main = crate::tasks::add("main", None, "new session", l.dir.clone());
                focus = main;
                eprintln!("  {}", status(&p, &l));
            }
            Line::Up => eprint!(
                "{}",
                up::report_c(&up::check(&[]), crate::fmt::color(false)).0
            ),
            Line::Repos => {
                let cwd = std::env::current_dir().unwrap_or_default();
                let g = repos::group(home, &repos::scan(&repos::roots(&cwd), 3));
                eprint!("{}", repos::report(&g, false).0);
            }
            Line::Skills => {
                for s in &sk {
                    eprintln!("  {:<28} {}", s.name, s.description);
                }
            }
            Line::Approvals(m) => {
                match m {
                    Some(v @ ("ask" | "auto" | "off")) => std::env::set_var("PACWIZ_APPROVALS", v),
                    Some(v) => eprintln!("  {v}? ask, auto or off"),
                    None => {}
                }
                eprintln!("  approvals: {}", crate::approvals::mode());
            }
            Line::Memory => {
                let m = crate::session::memory(home);
                eprintln!(
                    "{}",
                    if m.is_empty() {
                        "  no notes yet".to_string()
                    } else {
                        m
                    }
                );
                eprintln!("  (pacwiz memory clear removes them)");
            }
            Line::Setup => {
                if let Err(e) = setup::run(home, false) {
                    eprintln!("  {e}");
                }
                if let Ok(n) = prov::Prov::parse(None) {
                    p = n;
                }
            }
            Line::Unknown(c) => eprintln!("  no command /{c}; /help lists them"),
            Line::Agents => {
                let all = crate::tasks::all();
                let table = crate::tasks::table(focus);
                let mut lines = table.lines();
                let head = lines.next().unwrap_or("");
                let rows: Vec<String> = lines
                    .take(all.len())
                    .map(|l| l.chars().skip(1).collect())
                    .collect();
                let chosen = if sys::interactive() && rows.len() == all.len() {
                    eprintln!("  {head}");
                    let at = all.iter().position(|t| t.id == focus).unwrap_or(0);
                    let got = pick(&rows, at);
                    if got.is_none() {
                        eprintln!("  (↑ ↓ and Enter to open one; Esc to stay)");
                    }
                    got
                } else {
                    eprintln!("{table}");
                    None
                };
                if let Some(t) = chosen.and_then(|i| all.get(i)) {
                    eprintln!("{}", transcript(t));
                    focus = t.id;
                    if t.id == main {
                        eprintln!("  back in the main session");
                    } else {
                        eprintln!(
                            "  talking to #{} now; /back returns to the main session",
                            t.id
                        );
                    }
                }
            }
            Line::Back => {
                focus = main;
                eprintln!("  back to the main session");
            }
            Line::Stop(n) => match n.parse().ok().and_then(crate::tasks::get) {
                Some(t) if t.status == "running" => {
                    t.stop.store(true, std::sync::atomic::Ordering::SeqCst);
                    eprintln!("  #{} stops after its current step", t.id);
                }
                Some(t) => eprintln!("  #{} is not running ({})", t.id, t.status),
                None => eprintln!("  no agent {n}; /agents lists them"),
            },
            Line::Open(n) => match n.parse().ok().and_then(crate::tasks::get) {
                Some(t) => {
                    eprintln!("{}", transcript(&t));
                    focus = t.id;
                    if t.id != main {
                        eprintln!(
                            "  talking to #{} now; /back returns to the main session",
                            t.id
                        );
                    }
                }
                None => eprintln!("  no agent {n}; /agents lists them"),
            },
            Line::Bg(q) => {
                let mut bl = lab::Lab::new(home, l.allow_install).map_err(|e| e.to_string())?;
                bl.here = l.here;
                bl.allow_net = l.allow_net;
                bl.allow_update = l.allow_update;
                let id = crate::tasks::add("background", Some(main), q, bl.dir.clone());
                let (p2, q2) = (p.clone(), q.to_string());
                std::thread::spawn(move || {
                    let _w = crate::tasks::work_for(id);
                    match agent::aye(&p2, &mut bl, &q2, steps, true) {
                        Ok(r) => {
                            crate::session::append_lab(&bl.dir, &q2, r.answer.trim());
                            crate::tasks::update(id, |t| {
                                let stopped = t.stop.load(std::sync::atomic::Ordering::SeqCst);
                                t.status = if stopped { "stopped" } else { "done" };
                                t.steps = r.steps;
                                t.secs = r.secs;
                                t.answer = r.answer.clone();
                            });
                        }
                        Err(e) => crate::tasks::update(id, |t| {
                            t.status = "failed";
                            t.answer = e;
                        }),
                    }
                    eprintln!("\n  background task #{id} finished: /open {id} to read it");
                });
                eprintln!(
                    "  #{id} runs in the background · /agents lists it · /open {id} to read it"
                );
            }
            Line::Ask(q) => {
                // a question to another agent of this session: its own lab and conversation
                let other = (focus != main).then(|| crate::tasks::get(focus)).flatten();
                if let Some(t) = &other {
                    if t.status == "running" {
                        eprintln!(
                            "  #{} is still running; /agents shows it, /back returns",
                            t.id
                        );
                        continue;
                    }
                }
                let mut tl = match &other {
                    Some(t) => match lab::Lab::open(t.lab.clone(), l.allow_install) {
                        Ok(mut x) => {
                            x.live = true;
                            x.interactive = l.interactive;
                            x.here = l.here;
                            x.allow_net = l.allow_net;
                            Some(x)
                        }
                        Err(e) => {
                            eprintln!("  #{}: {e}", t.id);
                            continue;
                        }
                    },
                    None => None,
                };
                let th = other.as_ref().map(|t| crate::session::history(&t.lab));
                let target = tl.as_mut().unwrap_or(&mut l);
                let context = crate::session::with_context(th.as_deref().unwrap_or(&hist), q);
                let w = crate::tasks::work_for(focus);
                // Ctrl-C stops this question, not pacwiz
                let int = agent::Interrupt::arm();
                let got = agent::aye(&p, target, &context, steps, false);
                drop(int);
                drop(w);
                match got {
                    Ok(r) => {
                        let a = r.answer.trim().to_string();
                        println!("{}", crate::fmt::answer(&a, crate::fmt::color(true)));
                        if other.is_some() {
                            crate::session::append_lab(&target.dir, q, &a);
                        } else {
                            crate::session::append(home, &target.dir, q, &a);
                            hist.push((q.to_string(), a.clone()));
                        }
                        crate::tasks::update(focus, |t| {
                            t.steps += r.steps;
                            t.secs += r.secs;
                            t.answer = a.clone();
                            if t.kind != "main" {
                                t.status = "done";
                            }
                        });
                        let c = crate::fmt::color(false);
                        eprintln!(
                            "\n{}\n",
                            crate::fmt::status(
                                r.steps,
                                r.tin,
                                r.tout,
                                r.secs,
                                &status(&p, target),
                                c
                            )
                        );
                    }
                    // the provider's words: printable only (CWE-150)
                    Err(e) => {
                        eprintln!("  {}\n", crate::guard::term(&e));
                        if signed_out(&e) {
                            sign_in();
                        }
                    }
                }
            }
        }
    }
}

/// The first `n` names, then how many more there are.
fn some(names: Vec<String>, n: usize, none: &str) -> String {
    if names.is_empty() {
        return none.to_string();
    }
    let shown: Vec<String> = names
        .iter()
        .take(n)
        .map(|s| crate::guard::term(s))
        .collect();
    match names.len() - shown.len() {
        0 => shown.join(", "),
        k => format!("{} +{k} more", shown.join(", ")),
    }
}

/// The status line under the input: what will answer, and what it is allowed to do.
fn bar(p: &prov::Prov, l: &lab::Lab) -> String {
    let on = |b: bool| if b { "on" } else { "off" };
    format!(
        "{} · approvals {} · network {} · install {}",
        p.label(),
        crate::approvals::mode(),
        on(l.allow_net),
        on(l.allow_install)
    )
}

/// A rule, the prompt, a rule and the status line, with the cursor left on the prompt. A
/// question long enough to wrap types over the lower rule until Enter.
fn input_box(mark: &str, status: &str, cols: usize) -> String {
    let w = cols.clamp(20, 240) - 1;
    let rule = "─".repeat(w);
    let hint = "/help commands · Ctrl-D quit";
    let mut s: String = status.chars().take(w - 1).collect();
    let used = s.chars().count() + 1;
    if used + hint.chars().count() + 2 <= w {
        s.push_str(&" ".repeat(w - used - hint.chars().count()));
        s.push_str(hint);
    }
    format!("\x1b[2m{rule}\x1b[0m\n\n\x1b[2m{rule}\n {s}\x1b[0m\x1b[2A\r{mark}")
}

/// Whether a provider's error says the sign-in has run out.
fn signed_out(e: &str) -> bool {
    e.starts_with("claude: ") && (e.contains("authenticate") || e.contains("OAuth"))
}

/// Offer to sign in to Claude Code again, right here.
fn sign_in() {
    if sys::yes("  Sign in to Claude Code again now?") {
        if sys::run_attached(&["claude".into(), "auth".into(), "login".into()]) {
            eprintln!("  Signed in. Ask again.\n");
        } else {
            eprintln!("  Sign-in did not finish. /setup picks another model.\n");
        }
    } else {
        eprintln!("  Later: `claude auth login`, or /setup to pick another model.\n");
    }
}

/// Choose one of `rows` with ↑ ↓ (or j k, or its number) and Enter; Esc or q leaves. The
/// terminal is put in raw mode for the choice and put back after. None where that is not
/// possible (Windows, no terminal): the caller prints the list instead.
#[cfg(unix)]
pub(crate) fn pick(rows: &[String], start: usize) -> Option<usize> {
    use std::io::Read;
    use std::process::{Command, Stdio};
    let tty = || std::fs::File::open("/dev/tty").ok().map(Stdio::from);
    let saved = Command::new("stty").arg("-g").stdin(tty()?).output().ok()?;
    let saved = String::from_utf8_lossy(&saved.stdout).trim().to_string();
    Command::new("stty")
        .args(["-icanon", "-echo", "min", "1"])
        .stdin(tty()?)
        .status()
        .ok()?;
    let mut input = std::fs::File::open("/dev/tty").ok()?;
    let c = crate::fmt::color(false);
    let mut at = start.min(rows.len().saturating_sub(1));
    let draw = |at: usize, again: bool| {
        if again {
            eprint!("\x1b[{}A", rows.len());
        }
        for (i, r) in rows.iter().enumerate() {
            if i == at && c {
                eprintln!("\r\x1b[2K\x1b[7m › {r} \x1b[0m");
            } else {
                eprintln!("\r\x1b[2K {} {r}", if i == at { "›" } else { " " });
            }
        }
    };
    draw(at, false);
    let mut b = [0u8; 3];
    let got = loop {
        let n = input.read(&mut b).unwrap_or(0);
        match &b[..n] {
            [b'\r'] | [b'\n'] => break Some(at),
            [b'q'] | [27] | [3] | [4] => break None,
            [27, b'[', b'A'] | [b'k'] => at = at.saturating_sub(1),
            [27, b'[', b'B'] | [b'j'] => at = (at + 1).min(rows.len() - 1),
            [d] if d.is_ascii_digit() && ((d - b'0') as usize) < rows.len() => {
                at = (d - b'0') as usize
            }
            [] => break None,
            _ => {}
        }
        draw(at, true);
    };
    let _ = Command::new("stty").arg(&saved).stdin(tty()?).status();
    got
}

#[cfg(not(unix))]
pub(crate) fn pick(_: &[String], _: usize) -> Option<usize> {
    None
}

/// The right-hand column of the opening panel: the last questions asked here, then tips.
fn side(home: &Path) -> Vec<(String, String)> {
    let mut labs: Vec<_> = std::fs::read_dir(home.join("labs"))
        .map(|d| d.flatten().map(|e| e.path()).collect())
        .unwrap_or_default();
    labs.sort();
    let recent: Vec<String> = labs
        .iter()
        .rev()
        .filter_map(|l| {
            let j: serde_json::Value = serde_json::from_str(
                &crate::lab::read_lab_file(l, &l.join("que.json"), crate::lab::SMALL_MAX).ok()?,
            )
            .ok()?;
            // written by whoever can write the lab: no terminal escapes from it
            let q = crate::guard::term(j["question"].as_str()?);
            let q = q.split_whitespace().collect::<Vec<_>>().join(" ");
            (!q.is_empty()).then_some(q)
        })
        .take(4)
        .collect();
    let mut v = vec![];
    for (i, q) in recent.iter().enumerate() {
        v.push((if i == 0 { "Recent" } else { "" }.to_string(), q.clone()));
    }
    if !recent.is_empty() {
        v.push((String::new(), String::new()));
    }
    for (i, t) in [
        "/agents: ↑ ↓ and Enter open one",
        "/bg QUESTION: ask in the background",
        "\"use subagents\": the model starts them",
        "Ctrl-C stops a question, not pacwiz",
        "pacwiz import: Claude Code, Codex…",
    ]
    .iter()
    .enumerate()
    {
        v.push((if i == 0 { "Tips" } else { "" }.to_string(), t.to_string()));
    }
    v
}

/// One agent's conversation so far: each question and answer, then its latest steps if it is
/// still running.
fn transcript(t: &crate::tasks::Task) -> String {
    let c = crate::fmt::color(false);
    let mut s = format!(
        "\n  ── #{} {} · {} · lab {}\n",
        t.id,
        t.kind,
        t.status,
        t.lab.display()
    );
    let h = crate::session::history(&t.lab);
    for (q, a) in &h {
        s.push_str(&format!("\n› {q}\n{}\n", crate::fmt::answer(a, c)));
    }
    if h.is_empty() && !t.answer.is_empty() {
        s.push_str(&format!(
            "\n› {}\n{}\n",
            t.question,
            crate::fmt::answer(&t.answer, c)
        ));
    }
    if t.status == "running" {
        s.push_str(&format!("\n› {}\n", t.question));
        for l in t.log.iter().rev().take(20).rev() {
            s.push_str(l);
            s.push('\n');
        }
        s.push_str("  … still running\n");
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_parse() {
        assert_eq!(parse("  "), Line::Empty);
        assert_eq!(parse("/q"), Line::Quit);
        assert_eq!(parse("/model"), Line::Model(None));
        assert_eq!(parse("/model  ollama:x "), Line::Model(Some("ollama:x")));
        assert_eq!(parse("/nope"), Line::Unknown("nope"));
        assert_eq!(parse("what is 2+2?"), Line::Ask("what is 2+2?"));
        // a question may contain a slash; only a leading one is a command
        assert_eq!(parse("is a/b fine?"), Line::Ask("is a/b fine?"));
    }
}

#[cfg(test)]
mod screen {
    use super::*;

    #[test]
    fn names_are_counted_past_the_first_few() {
        let v: Vec<String> = ["a", "b", "c"].map(String::from).to_vec();
        assert_eq!(some(v.clone(), 2, "-"), "a, b +1 more");
        assert_eq!(some(v, 3, "-"), "a, b, c");
        assert_eq!(some(vec![], 3, "-"), "-");
    }

    #[test]
    fn the_input_box_fits_and_ends_on_the_prompt() {
        for cols in [10, 40, 200] {
            let b = input_box("› ", "claude · approvals auto", cols);
            assert!(b.ends_with("\x1b[2A\r› "), "{cols}");
        }
    }

    #[test]
    fn only_an_expired_sign_in_offers_one() {
        assert!(signed_out(
            "claude: Failed to authenticate: OAuth session expired and could not be refreshed"
        ));
        assert!(!signed_out("claude: no credit"));
        assert!(!signed_out("ollama: failed to authenticate"));
    }
}
