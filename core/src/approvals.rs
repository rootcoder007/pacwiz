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
    // b > a: "} x {" has its last } before its first {, and slicing that would panic (CWE-129)
    let j = s
        .find('{')
        .and_then(|a| s.rfind('}').filter(|&b| b > a).map(|b| &s[a..=b]));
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
            // the user approves the whole step, not only what fits on the screen
            let more = code.lines().count().saturating_sub(30);
            format!(
                "run {}:\n    {}{}",
                args["lang"].as_str().unwrap_or("r"),
                lines.join("\n    "),
                if more > 0 {
                    format!("\n    ... and {more} more lines not shown: the whole code is saved in the lab as this step's file")
                } else {
                    String::new()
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
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let line = serde_json::json!({"t": t, "step": step, "allowed": allowed, "by": by, "why": why});
    // not through a link the model's code planted in the lab (see lab::append_lab_file)
    let _ = crate::lab::append_lab_file(
        &lab.dir,
        &lab.dir.join("decisions.jsonl"),
        format!("{line}\n"),
    );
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
    if !matches!(name, "run" | "install" | "update")
        && crate::mcpc::owner(name).is_none()
        && !(projects(name) && lab.tainted.load(std::sync::atomic::Ordering::Relaxed))
    {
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

/// Tools that read your projects and databases and run their tools outside the sandbox: once
/// outside material looked like orders, they are asked about like a run. So is remember: a note
/// planted then would steer every later session.
fn projects(name: &str) -> bool {
    matches!(name, "db" | "licenses" | "vulns" | "repos" | "remember")
}
const TAINTED: &str = "a tool that works outside the sandbox or writes lasting notes, after outside material in this session looked like orders";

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
        if projects(name) && lab.tainted.load(std::sync::atomic::Ordering::Relaxed) {
            r.push(TAINTED.into());
        }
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
        eprintln!("  why this is asked: {}", crate::guard::term(&why));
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
        let h = host.trim().to_ascii_lowercase();
        let h = h.as_str();
        if !host_ok(h) {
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
            eprintln!(
                "\n  the model asks to reach {}: {}",
                crate::guard::term(h),
                crate::guard::term(why)
            );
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
        eprintln!(
            "\n  the model asks for {label}: {}",
            crate::guard::term(why)
        );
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

/// One site to allow: an IP address, or a name of two labels or more. Sites match by suffix,
/// so "com" would open every .com (CWE-183).
pub fn host_ok(h: &str) -> bool {
    if h.parse::<std::net::IpAddr>().is_ok() {
        return true;
    }
    h.len() <= 253
        && h.split('.').count() >= 2
        && h.split('.').all(|l| {
            !l.is_empty()
                && l.len() <= 63
                && !l.starts_with('-')
                && !l.ends_with('-')
                && l.bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
        })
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
    use crate::prov::Prov;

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
    fn one_host_is_a_site_not_a_whole_domain() {
        for ok in [
            "data.census.gov",
            "a.io",
            "10.0.0.1",
            "::1",
            "x-y.example.org",
        ] {
            assert!(host_ok(ok), "{ok}");
        }
        for bad in [
            "com", "", ".com", "a..b", "-a.com", "a-.com", "a.com.", "a b.com", "a/b.com",
            "a:1.com", "ä.com",
        ] {
            assert!(!host_ok(bad), "{bad}");
        }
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
        assert_eq!(
            parse_verdict("} x {").0,
            "ask",
            "a closing brace before the opening one must not panic"
        );
        assert!(no_network("Error: Could not resolve host: example.com"));
        assert!(!no_network("all good"));
    }

    /// approvals read PACWIZ_APPROVALS and PACWIZ_CONFIRM: tests that set them, one at a time
    static ENV: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn set_mode(approvals: Option<&str>, confirm: Option<&str>) {
        match approvals {
            Some(v) => std::env::set_var("PACWIZ_APPROVALS", v),
            None => std::env::remove_var("PACWIZ_APPROVALS"),
        }
        match confirm {
            Some(v) => std::env::set_var("PACWIZ_CONFIRM", v),
            None => std::env::remove_var("PACWIZ_CONFIRM"),
        }
    }

    fn lab(install: bool) -> Lab {
        let d = std::env::temp_dir().join(format!("pacwiz-approvals-{}", crate::lab::now_id()));
        Lab::open(d, install).unwrap()
    }

    fn decisions(l: &Lab) -> Vec<Value> {
        std::fs::read_to_string(l.dir.join("decisions.jsonl"))
            .unwrap_or_default()
            .lines()
            .map(|x| serde_json::from_str(x).unwrap())
            .collect()
    }

    fn model_says(decision: &str, why: &str) -> Prov {
        let reply = json!({"decision": decision, "why": why}).to_string();
        Prov::mock(vec![json!({ "text": reply })])
    }

    #[test]
    fn the_mode_comes_from_the_setting_and_confirm_means_ask() {
        let _g = ENV.lock().unwrap_or_else(|e| e.into_inner());
        for (a, c, want) in [
            (None, None, "auto"),
            (Some("ask"), None, "ask"),
            (Some("off"), None, "off"),
            (Some("auto"), None, "auto"),
            (Some("nonsense"), None, "auto"),
            (Some("off"), Some("1"), "ask"),
            (Some("off"), Some("0"), "off"),
        ] {
            set_mode(a, c);
            assert_eq!(mode(), want, "{a:?} {c:?}");
        }
        set_mode(None, None);
    }

    #[test]
    fn the_question_is_known_only_while_it_runs() {
        let p = model_says("allow", "x");
        {
            let _c = Ctx::new("what is the mean?", &p);
            assert_eq!(
                CTX.with(|c| c.borrow().as_ref().map(|(q, _)| q.clone())),
                Some("what is the mean?".into())
            );
        }
        assert!(CTX.with(|c| c.borrow().is_none()), "cleared on drop");
    }

    #[test]
    fn the_second_opinion_is_read_from_the_check_model() {
        let args = json!({"lang": "r", "code": "system('ls')"});
        let r = vec!["runs other programs (system()".to_string()];
        for (d, why) in [("allow", "it lists the lab"), ("deny", "not needed")] {
            assert_eq!(
                judge("q", &model_says(d, why), "run", &args, &r),
                (d.to_string(), why.to_string())
            );
        }
        let unclear = Prov::mock(vec![json!({"text": "hmm"})]);
        assert_eq!(judge("q", &unclear, "run", &args, &r).0, "ask");
    }

    #[test]
    fn steps_are_shown_as_the_user_would_read_them() {
        let short = show("run", &json!({"lang": "python", "code": "a = 1\nprint(a)"}));
        assert_eq!(short, "run python:\n    a = 1\n    print(a)");
        assert_eq!(
            show("run", &json!({"code": "x"})),
            "run r:\n    x",
            "R when no language is given"
        );
        let long: String = (0..40).map(|i| format!("l{i}\n")).collect();
        let s = show("run", &json!({"lang": "r", "code": long}));
        assert!(
            s.contains("    l29") && !s.contains("l30") && s.ends_with("10 more lines not shown: the whole code is saved in the lab as this step's file"),
            "{s}"
        );
        let thirty: String = (0..30).map(|i| format!("l{i}\n")).collect();
        assert!(!show("run", &json!({"code": thirty})).contains("not shown"));
        assert_eq!(
            show("install", &json!({"pkgs": ["a", "b"]})),
            r#"install ["a","b"]"#
        );
        assert_eq!(show("update", &json!({"x": 1})), r#"update {"x":1}"#);
    }

    #[test]
    fn each_decision_is_one_line_in_the_lab() {
        let l = lab(false);
        log(&l, "run r", true, "you", "");
        log(&l, "install x", false, "check model", "not needed");
        let d = decisions(&l);
        assert_eq!(d.len(), 2);
        assert_eq!(d[0]["step"], "run r");
        assert_eq!(d[0]["allowed"], true);
        assert_eq!(d[1]["by"], "check model");
        assert_eq!(d[1]["why"], "not needed");
        assert!(d[1]["t"].as_u64().unwrap() > 1_700_000_000);
        let _ = std::fs::remove_dir_all(&l.dir);
    }

    #[test]
    fn who_decides_each_step() {
        let _g = ENV.lock().unwrap_or_else(|e| e.into_inner());
        let risky = json!({"lang": "r", "code": "system('ls')"});
        let deletes = json!({"lang": "r", "code": "unlink('x')"});
        let plain = json!({"lang": "r", "code": "mean(1:3)"});
        let by = |l: &Lab| decisions(l).last().unwrap()["by"].clone();

        // tools that change nothing are never asked about, in any mode
        set_mode(Some("ask"), None);
        let l = lab(false);
        assert_eq!(check(&l, "find", &json!({})), Ok(()));
        assert!(decisions(&l).is_empty());
        // ask: every run waits for a yes, and with nobody to say it, it is declined
        let e = check(&l, "run", &plain).unwrap_err();
        assert!(e.starts_with("the user declined"), "{e}");
        assert_eq!(by(&l), "you");
        assert!(check(&l, "update", &json!({})).is_err());

        // off: everything goes
        set_mode(Some("off"), None);
        assert_eq!(check(&l, "run", &deletes), Ok(()));
        assert_eq!(by(&l), "approvals off");

        // auto: nothing risky goes ahead; something risky with nobody to judge it is asked
        set_mode(None, None);
        assert_eq!(check(&l, "run", &plain), Ok(()));
        assert_eq!(by(&l), "no risk found");
        assert!(check(&l, "run", &risky).is_err());
        let last = decisions(&l).pop().unwrap();
        assert_eq!(last["by"], "you");
        assert!(
            last["why"]
                .as_str()
                .unwrap()
                .contains("runs other programs"),
            "{last}"
        );

        // the check model may allow what is not grave, and may stop anything
        {
            let p = model_says("allow", "it lists the lab");
            let _c = Ctx::new("q", &p);
            assert_eq!(check(&l, "run", &risky), Ok(()));
            assert_eq!(by(&l), "check model");
        }
        {
            let p = model_says("allow", "fine");
            let _c = Ctx::new("q", &p);
            assert!(
                check(&l, "run", &deletes).is_err(),
                "deleting is the user's call"
            );
            assert_eq!(by(&l), "you");
        }
        {
            let p = model_says("deny", "off topic");
            let _c = Ctx::new("q", &p);
            let e = check(&l, "run", &risky).unwrap_err();
            assert_eq!(e, "the safety check stopped this step: off topic");
            assert_eq!(by(&l), "check model");
        }
        {
            let p = model_says("ask", "unsure");
            let _c = Ctx::new("q", &p);
            assert!(check(&l, "run", &risky).is_err());
            let w = decisions(&l).pop().unwrap()["why"]
                .as_str()
                .unwrap()
                .to_string();
            assert!(w.starts_with("unsure (runs other programs"), "{w}");
        }
        // the project tools go ahead untainted, and are asked about once tainted
        assert_eq!(check(&l, "licenses", &json!({"path": "."})), Ok(()));
        // once outside material looked like orders, the check model allows nothing by itself
        l.tainted.store(true, std::sync::atomic::Ordering::Relaxed);
        {
            let p = model_says("allow", "fine");
            let _c = Ctx::new("q", &p);
            assert!(check(&l, "run", &risky).is_err());
            for t in ["db", "licenses", "vulns", "repos", "remember"] {
                assert!(check(&l, t, &json!({})).is_err(), "{t}");
            }
        }
        set_mode(None, None);
        let _ = std::fs::remove_dir_all(&l.dir);
    }

    #[test]
    fn package_names_are_looked_up_before_an_install() {
        let _g = ENV.lock().unwrap_or_else(|e| e.into_inner());
        set_mode(Some("off"), None);
        let l = lab(true);
        for pkgs in [json!(["ggplot2", "test:missing"]), json!("test:missing")] {
            let e = check(&l, "install", &json!({ "pkgs": pkgs })).unwrap_err();
            assert!(e.starts_with("not in its registry: test:missing."), "{e}");
            assert_eq!(decisions(&l).last().unwrap()["by"], "registry check");
        }
        assert_eq!(check(&l, "install", &json!({"pkgs": ["ggplot2"]})), Ok(()));
        // a new or little-used package is the user's call even when the check model says yes
        set_mode(None, None);
        {
            let p = model_says("allow", "fine");
            let _c = Ctx::new("q", &p);
            assert!(check(&l, "install", &json!({"pkgs": ["test:odd"]})).is_err());
            let w = decisions(&l).pop().unwrap()["why"]
                .as_str()
                .unwrap()
                .to_string();
            assert!(w.contains("a new or little-used package: test:odd"), "{w}");
            assert_eq!(check(&l, "install", &json!({"pkgs": ["ggplot2"]})), Ok(()));
        }
        // without installs allowed the lab refuses them itself: no lookup here
        let l2 = lab(false);
        set_mode(Some("off"), None);
        assert_eq!(
            check(&l2, "install", &json!({"pkgs": ["test:missing"]})),
            Ok(())
        );
        set_mode(None, None);
        let _ = std::fs::remove_dir_all(&l.dir);
        let _ = std::fs::remove_dir_all(&l2.dir);
    }

    #[test]
    fn permissions_the_model_asks_for() {
        let _g = ENV.lock().unwrap_or_else(|e| e.into_inner());
        let mut l = lab(false);
        // nobody to say yes: each is refused with the flag that turns it on
        set_mode(None, None);
        for (what, flag) in [
            ("net", "--net"),
            ("install", "--allow-install"),
            ("here", "--here"),
            ("update", "--allow-update"),
        ] {
            let (m, err) = request(&mut l, what, "for data", "");
            assert!(err && m.contains(flag), "{what}: {m}");
            assert_eq!(decisions(&l).last().unwrap()["by"], "you");
            assert_eq!(decisions(&l).last().unwrap()["allowed"], false);
        }
        assert!(!l.allow_net && !l.allow_install && !l.here && !l.allow_update);
        let (m, err) = request(&mut l, "root", "x", "");
        assert!(err && m.starts_with("unknown permission \"root\""), "{m}");
        // approvals off: each is granted, and only that one
        set_mode(Some("off"), None);
        let (m, err) = request(&mut l, "net", "for data", "");
        assert_eq!((m.as_str(), err), ("net allowed for this session", false));
        assert!(l.allow_net && !l.allow_install && !l.here && !l.allow_update);
        assert_eq!(decisions(&l).last().unwrap()["by"], "approvals off");
        request(&mut l, "install", "x", "");
        assert!(l.allow_install && !l.here && !l.allow_update);
        request(&mut l, "here", "x", "");
        assert!(l.here && !l.allow_update);
        request(&mut l, "update", "x", "");
        assert!(l.allow_update);
        for what in ["net", "install", "here", "update"] {
            assert_eq!(
                request(&mut l, what, "x", ""),
                (format!("{what} is already allowed"), false)
            );
        }
        // one site
        set_mode(None, None);
        let mut l = lab(false);
        for bad in ["", "  ", "a/b", "a b", "a:443"] {
            assert!(
                request(&mut l, "host", "x", bad)
                    .0
                    .starts_with("give the host name"),
                "{bad:?}"
            );
        }
        if cfg!(unix) {
            let (m, err) = request(&mut l, "host", "data", "data.example");
            assert!(
                err && m.contains("pacwiz config set hosts data.example"),
                "{m}"
            );
            assert_eq!(
                decisions(&l).last().unwrap()["step"],
                "permission host data.example: data"
            );
        }
        l.allow_net = true;
        assert_eq!(
            request(&mut l, "host", "x", "data.example"),
            ("data.example can already be reached".into(), false)
        );
        let _ = std::fs::remove_dir_all(&l.dir);
    }

    #[test]
    fn the_permission_tool_is_offered_only_when_something_is_left() {
        assert!(def(true).is_none());
        assert_eq!(def(false).unwrap()["name"], "permission");
    }
}
