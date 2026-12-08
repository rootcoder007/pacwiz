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
    eprintln!("  Type a question.\n");
    let stdin = std::io::stdin();
    let mut lines = stdin.lock().lines();
    loop {
        eprint!("› ");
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
                eprintln!("  {}", status(&p, &l));
            }
            Line::Up => eprint!("{}", up::report(&up::check(&[])).0),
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
            Line::Ask(q) => {
                // Ctrl-C stops this question, not pacwiz
                let int = agent::Interrupt::arm();
                let got = agent::que(
                    &p,
                    &mut l,
                    &crate::session::with_context(&hist, q),
                    steps,
                    false,
                );
                drop(int);
                match got {
                    Ok(r) => {
                        println!("{}", r.answer.trim());
                        crate::session::append(home, &l.dir, q, r.answer.trim());
                        hist.push((q.to_string(), r.answer.trim().to_string()));
                        eprintln!(
                            "\n  [{} steps, {} tokens in, {} out, {:.1} s] {}\n",
                            r.steps,
                            r.tin,
                            r.tout,
                            r.secs,
                            status(&p, &l)
                        );
                    }
                    Err(e) => eprintln!("  {e}\n"),
                }
            }
        }
    }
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
