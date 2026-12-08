//! `pacwiz` on its own in a terminal: the banner, a line on what is set up, then questions one
//! after another in the same lab (so what one question installed, the next can use), and a few
//! slash commands. No model yet: it offers `pacwiz setup` first.

use crate::{agent, banner, lab, prov, repos, setup, skills, sys, tools, up};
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
            if !sys::ask("No model is set up. Set one up now?") {
                return Ok(());
            }
            setup::run(home)?;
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
        ("Memory".into(), group(&["remember", "permission"])),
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
        (
            "Skills".into(),
            format!("{} · {} note(s) kept", sk.len(), notes),
        ),
    ];
    let cols = banner::term_size().map_or(120, |s| s.0);
    let color = sys::interactive() && std::env::var_os("NO_COLOR").is_none();
    eprintln!();
    for line in banner::welcome(
        &format!(
            "pacwiz {} · {}",
            env!("CARGO_PKG_VERSION"),
            lab::home().display()
        ),
        &facts,
        "/help commands · /new fresh session · Ctrl-D quit",
        cols,
        color,
    ) {
        eprintln!("{line}");
    }
    eprintln!();
    crate::import::offer_once(home);
    eprintln!("  Type a question.\n");
    let stdin = std::io::stdin();
    let mut lines = stdin.lock().lines();
    loop {
        if focus == main {
            eprint!("› ");
        } else {
            eprint!("#{focus} › ");
        }
        let _ = std::io::stderr().flush();
        let Some(Ok(text)) = lines.next() else {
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
                if let Err(e) = setup::run(home) {
                    eprintln!("  {e}");
                }
                if let Ok(n) = prov::Prov::parse(None) {
                    p = n;
                }
            }
            Line::Unknown(c) => eprintln!("  no command /{c}; /help lists them"),
            Line::Agents => eprintln!("{}", crate::tasks::table(focus)),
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
                    match agent::que(&p2, &mut bl, &q2, steps, true) {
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
                let got = agent::que(&p, target, &context, steps, false);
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
                    Err(e) => eprintln!("  {e}\n"),
                }
            }
        }
    }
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
