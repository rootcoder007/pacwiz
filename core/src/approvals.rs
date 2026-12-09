//! Approvals: who decides whether a step the model wants (a run, an install, an update) happens,
//! and how the model asks for a permission it does not have.
//!
//! Modes (setting `approvals`):
//! - ask: every run, install and update is shown to you and waits for a yes.
//! - auto (default): steps go ahead unless a check finds something risky in them (a shell-out,
//!   deleting files, reading keys or the environment, absolute paths). A risky step goes to a second model call that judges it against the
//!   question you asked; it says allow, deny, or ask, and only ask reaches you.
//! - off: nothing is asked. The sandbox still applies.
//!
//! Without a terminal nobody can say yes, so whatever would be asked is denied.
//! The model asks for network, installs, --here or updates with the permission tool;
//! a yes holds for the rest of the session.

use crate::lab::Lab;
use crate::prov::Prov;
use serde_json::{json, Value};
use std::cell::RefCell;

thread_local! {
    // the question and model of the question in progress, for auto mode's second opinion
    static CTX: RefCell<Option<(String, Prov)>> = const { RefCell::new(None) };
}

/// Set while agent::aye runs a question; cleared on drop.
pub struct Ctx;
impl Ctx {
    pub fn new(question: &str, p: &Prov) -> Ctx {
        CTX.with(|c| *c.borrow_mut() = Some((question.to_string(), p.clone())));
        Ctx
    }
}
impl Drop for Ctx {
    fn drop(&mut self) {
        CTX.with(|c| *c.borrow_mut() = None);
    }
}

pub fn mode() -> String {
    if std::env::var("PACWIZ_CONFIRM").is_ok_and(|v| v == "1") {
        return "ask".into();
    }
    match std::env::var("PACWIZ_APPROVALS").as_deref() {
        Ok("ask") => "ask".into(),
        Ok("off") => "off".into(),
        _ => "auto".into(),
    }
}

/// Patterns that make a step worth a second look, by what they do. Plain substring checks over
/// every language pacwiz runs: cheap, and a false alarm costs one extra model call, not a run.
const SHELL: [&str; 13] = [
    "system(",
    "system2(",
    "subprocess",
    "os.system",
    "os.popen",
    "child_process",
    "execSync",
    "Runtime.getRuntime",
    "ProcessBuilder",
    "process::Command",
    "exec.Command",
    "%x(",
    "spawn(",
];
const DELETE: [&str; 11] = [
    "unlink(",
    "file.remove(",
    "os.remove",
    "shutil.rmtree",
    "rmSync",
    "fs.rm",
    "rm -",
    "remove_dir_all",
    "FileUtils.rm",
    "RemoveAll",
    "Files.delete",
];
const SECRETS: [&str; 11] = [
    "Sys.getenv",
    "os.environ",
    "process.env",
    "env::var",
    "os.Getenv",
    "ENV[",
    "System.getenv",
    ".ssh",
    "keys.env",
    "credentials",
    "API_KEY",
];
const PATHS: [&str; 6] = ["\"/etc", "'/etc", "~/", "$HOME", "path.expand(\"~", "C:\\"];

/// Why a step deserves a second look (empty: nothing found).
pub fn risks(name: &str, args: &Value, net: bool) -> Vec<String> {
    if let Some(s) = crate::mcpc::owner(name) {
        return vec![format!(
            "a tool of the MCP server {s}, which runs as you, outside the sandbox"
        )];
    }
    if name != "run" {
        return vec![];
    }
    let code = args["code"].as_str().unwrap_or("");
    let mut r = vec![];
    let mut check = |pats: &[&str], what: &str| {
        if let Some(p) = pats.iter().find(|p| code.contains(**p)) {
            r.push(format!("{what} ({p})"));
        }
    };
    check(&SHELL, "runs other programs");
    check(&DELETE, "deletes files");
    check(&SECRETS, "reads the environment or credentials");
    check(&PATHS, "uses paths outside its lab");
    // reaching the network is not checked here: with it off the sandbox already blocks it, the
    // run fails, and the model is told to ask with permission
    let _ = net;
    r
}

/// The second opinion: allow, deny or ask, and why. Anything unreadable is ask.
fn judge(question: &str, p: &Prov, name: &str, args: &Value, risks: &[String]) -> (String, String) {
    let sys = "You check one step an AI research assistant wants to take on the user's computer. \
Its code runs in a sandbox that keeps writes to its lab and hides credentials, but it can still waste \
work, delete what is in the lab, or try to reach things it should not. Judge only whether this step \
serves the user's question and is safe. Reply with one line of JSON: \
{\"decision\": \"allow\" | \"deny\" | \"ask\", \"why\": \"one short sentence\"}. \
Use ask when the user should decide, deny when the step clearly does not serve the question or tries \
to get at secrets, allow otherwise.";
    let msg = format!(
        "The user's question:\n{}\n\nThe step: {name}\n{}\n\nWhat the automatic check noticed: {}",
        crate::session::asked(question),
        serde_json::to_string_pretty(args).unwrap_or_default(),
        risks.join("; ")
    );
    let mut msgs = p.start(&msg);
    let t = match p.step(sys, &[], &mut msgs) {
        Ok(t) => t,
        Err(e) => return ("ask".into(), format!("the check could not run: {e}")),
    };
    parse_verdict(&t.text)
}

pub fn parse_verdict(s: &str) -> (String, String) {
    let j = s.find('{').and_then(|a| s.rfind('}').map(|b| &s[a..=b]));
    match j.and_then(|j| serde_json::from_str::<Value>(j).ok()) {
        Some(v) => {
            let d = v["decision"].as_str().unwrap_or("ask");
            let d = if matches!(d, "allow" | "deny") {
                d
            } else {
                "ask"
            };
            (d.to_string(), v["why"].as_str().unwrap_or("").to_string())
        }
        None => ("ask".into(), "the check gave no clear answer".into()),
    }
}

fn show(name: &str, args: &Value) -> String {
    match name {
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
    }
}

/// Appends one decision to the lab's decisions.jsonl: what was asked, the answer, and what
/// gave it (no risk found, approvals off, the check model, or you). Best effort.
pub fn log(lab: &Lab, step: &str, allowed: bool, by: &str, why: &str) {
    use std::io::Write;
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let line = serde_json::json!({"t": t, "step": step, "allowed": allowed, "by": by, "why": why});
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(lab.dir.join("decisions.jsonl"))
    {
        let _ = writeln!(f, "{line}");
    }
}

/// Risks the check model may not approve on its own: the user decides.
const GRAVE: &[&str] = &[
    "deletes files",
    "reads the environment or credentials",
    "a tool of the MCP server",
    NEW_PKG,
];

/// Ok: the step may go ahead. Err: why it may not (the model reads this).
pub fn check(lab: &Lab, name: &str, args: &Value) -> Result<(), String> {
    if !matches!(name, "run" | "install" | "update") && crate::mcpc::owner(name).is_none() {
        return Ok(());
    }
    // packages the model names are looked up first: one that does not exist is refused (someone
    // could register a name models make up), one that is new or little used needs the user
    let mut odd = vec![];
    if name == "install" && lab.allow_install {
        let pkgs: Vec<String> = match args.get("pkgs") {
            Some(Value::Array(a)) => a
                .iter()
                .filter_map(|x| x.as_str().map(String::from))
                .collect(),
            Some(Value::String(one)) => vec![one.clone()],
            _ => vec![],
        };
        let (missing, unusual) = crate::poly::vet(&pkgs);
        if !missing.is_empty() {
            let why = format!("not in its registry: {}", missing.join(", "));
            log(lab, &show(name, args), false, "registry check", &why);
            return Err(format!("{why}. A package name that does not exist may be one a model made up, and someone can register such a name; use find to look for the real package."));
        }
        odd = unusual
            .into_iter()
            .map(|p| format!("{NEW_PKG}: {p}"))
            .collect();
    }
    let (res, by, why) = verdict(lab, name, args, odd);
    log(lab, &show(name, args), res.is_ok(), by, &why);
    res
}

const NEW_PKG: &str = "a new or little-used package";

fn verdict(
    lab: &Lab,
    name: &str,
    args: &Value,
    odd: Vec<String>,
) -> (Result<(), String>, &'static str, String) {
    let m = mode();
    if m == "off" {
        return (Ok(()), "approvals off", String::new());
    }
    let why = if m == "ask" {
        String::new()
    } else {
        let mut r = risks(name, args, lab.allow_net);
        r.extend(odd);
        if r.is_empty() {
            return (Ok(()), "no risk found", String::new());
        }
        let ctx = CTX.with(|c| c.borrow().clone());
        let (d, why) = match &ctx {
            Some((q, p)) => judge(q, p, name, args, &r),
            None => ("ask".into(), r.join("; ")),
        };
        // the check model reads the step, which a fooled model wrote: it may stop a step, but it
        // never waves through one that touches secrets, deletes, or runs outside the sandbox, nor
        // anything once outside material in this session looked like orders
        let grave = r.iter().any(|x| GRAVE.iter().any(|g| x.starts_with(g)));
        let tainted = lab.tainted.load(std::sync::atomic::Ordering::Relaxed);
        match d.as_str() {
            "allow" if !grave && !tainted => return (Ok(()), "check model", why),
            "deny" => {
                let e = format!("the safety check stopped this step: {why}");
                return (Err(e), "check model", why);
            }
            _ => format!("{} ({})", why, r.join("; ")),
        }
    };
    eprintln!(
        "\n  the model wants to {}",
        crate::guard::term(&show(name, args))
    );
    if !why.is_empty() {
        eprintln!("  why this is asked: {why}");
    }
    if crate::sys::ask("  allow it?") {
        fatigue(true);
        (Ok(()), "you", why)
    } else {
        fatigue(false);
        let e =
            "the user declined this step; say what you wanted to do and why, or try another way";
        (Err(e.into()), "you", why)
    }
}

/// Yes after yes stops being a decision: after every FATIGUE approvals in a row, a note says so
/// and how to read what was allowed. A no starts the count again.
pub const FATIGUE: u32 = 5;
static IN_A_ROW: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Count an answer; true when this yes is the one the note follows.
pub fn fatigue(yes: bool) -> bool {
    use std::sync::atomic::Ordering::Relaxed;
    if !yes {
        IN_A_ROW.store(0, Relaxed);
        return false;
    }
    let n = IN_A_ROW.fetch_add(1, Relaxed) + 1;
    let note = n.is_multiple_of(FATIGUE);
    if note {
        eprintln!(
            "  note: that is {n} steps allowed in a row. Read each one before saying yes: a fooled model asks too. Every step and its code are in the lab (decisions.jsonl), and pacwiz audit shows what was allowed."
        );
    }
    note
}

/// permission: the model asks for network, installs, --here or updates. A yes turns it on
/// for the rest of this lab's session.
pub fn request(lab: &mut Lab, what: &str, why: &str, host: &str) -> (String, bool) {
    if what == "host" {
        let h = host.trim();
        if h.is_empty() || h.contains(['/', ' ', ':']) {
            return ("give the host name, like data.census.gov".into(), true);
        }
        if lab.allow_net || crate::egress::allowed(h) {
            return (format!("{h} can already be reached"), false);
        }
        if cfg!(windows) && !crate::egress::win_loopback() {
            return (
                "single sites on Windows need one step from the user as administrator (CheckNetIsolation LoopbackExempt -a -n=pacwiz.sandbox); tell them, or ask for net instead".into(),
                true,
            );
        }
        let yes = mode() == "off" || {
            eprintln!("\n  the model asks to reach {h}: {why}");
            crate::sys::ask("  allow it for this session?")
        };
        let by = if mode() == "off" {
            "approvals off"
        } else {
            "you"
        };
        log(lab, &format!("permission host {h}: {why}"), yes, by, "");
        if !yes {
            return (format!("not allowed. Tell the user why you need {h}; they can add it with `pacwiz config set hosts {h}`."), true);
        }
        crate::egress::allow(h);
        return (
            format!("{h} can be reached for the rest of this session"),
            false,
        );
    }
    let (on, label) = match what {
        "net" => (lab.allow_net, "network access for its code"),
        "install" => (lab.allow_install, "to install packages"),
        "here" => (
            lab.here,
            "to work in your own R/Python setup and this folder",
        ),
        "update" => (lab.allow_update, "to apply updates"),
        _ => {
            return (
                format!("unknown permission {what:?}: net, install, here or update"),
                true,
            )
        }
    };
    if on {
        return (format!("{what} is already allowed"), false);
    }
    let yes = mode() == "off" || {
        eprintln!("\n  the model asks for {label}: {why}");
        crate::sys::ask("  allow it for this session?")
    };
    log(
        lab,
        &format!("permission {what}: {why}"),
        yes,
        if mode() == "off" {
            "approvals off"
        } else {
            "you"
        },
        "",
    );
    if !yes {
        let flag = match what {
            "net" => "--net",
            "install" => "--allow-install",
            "here" => "--here",
            _ => "--allow-update",
        };
        return (
            format!(
                "not allowed. Tell the user what you need it for; they can run again with {flag}."
            ),
            true,
        );
    }
    match what {
        "net" => lab.allow_net = true,
        "install" => lab.allow_install = true,
        "here" => lab.here = true,
        _ => lab.allow_update = true,
    }
    (format!("{what} allowed for this session"), false)
}

/// The tool definition, offered when something can still be asked for.
pub fn def(lab_allows_all: bool) -> Option<Value> {
    (!lab_allows_all).then(|| {
        json!({"name": "permission",
               "description": "Ask the user for a permission you do not have: host (one site your code needs, e.g. where data lives; prefer this to net), net (any site), install (add packages), here (work in the user's own R/Python setup and folder), update (apply updates). Give a short reason. If they say yes it holds for the rest of the session and the matching tools appear.",
               "schema": {"type": "object", "properties": {
                   "what": {"type": "string", "enum": ["net", "host", "install", "here", "update"]},
                   "host": {"type": "string", "description": "with what=host: the one site, like data.census.gov"},
                   "why": {"type": "string"}}, "required": ["what", "why"]}})
    })
}

/// Words in a failed run's output that mean it tried the network and had none.
pub fn no_network(out: &str) -> bool {
    [
        "Could not resolve host",
        "cannot open URL",
        "Name or service not known",
        "Temporary failure in name resolution",
        "Network is unreachable",
        "getaddrinfo",
        "ENOTFOUND",
        "ECONNREFUSED",
        "nodename nor servname",
        "No address associated",
    ]
    .iter()
    .any(|p| out.contains(p))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn risks_found_by_kind() {
        let r = |c: &str, net: bool| risks("run", &json!({"code": c}), net);
        assert!(r("median(mtcars$mpg)", false).is_empty());
        assert!(r("system('ls')", true)[0].starts_with("runs other programs"));
        assert!(r("unlink('x')", true)[0].starts_with("deletes files"));
        assert!(r("Sys.getenv('OPENAI_API_KEY')", true)
            .iter()
            .any(|x| x.starts_with("reads the environment")));
        assert!(
            r("read.csv('https://x/y.csv')", false).is_empty(),
            "the sandbox handles network"
        );
        assert!(risks("install", &json!({"pkgs": ["x"]}), false).is_empty());
    }

    #[test]
    fn a_note_after_every_five_yes_in_a_row() {
        fatigue(false);
        let notes: Vec<bool> = (0..11).map(|_| fatigue(true)).collect();
        assert_eq!(notes.iter().filter(|n| **n).count(), 2, "{notes:?}");
        assert!(notes[4] && notes[9]);
        assert!(!fatigue(false));
        assert!(!fatigue(true), "a no starts the count again");
    }

    #[test]
    fn verdicts_parse_and_default_to_ask() {
        assert_eq!(
            parse_verdict(r#"{"decision":"allow","why":"fine"}"#).0,
            "allow"
        );
        assert_eq!(
            parse_verdict("sure: {\"decision\": \"deny\", \"why\": \"secrets\"}").0,
            "deny"
        );
        assert_eq!(parse_verdict(r#"{"decision":"maybe"}"#).0, "ask");
        assert_eq!(parse_verdict("no json here").0, "ask");
        assert!(no_network("Error: Could not resolve host: example.com"));
        assert!(!no_network("all good"));
    }
}
