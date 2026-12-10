//! The sandbox around code a model asked pacwiz to run or install. The model writes the code, and
//! what it reads (package READMEs, help pages, data) can carry instructions, so its processes:
//! - write only to the lab, temporary folders and package caches (with --here also the current
//!   folder and your package libraries);
//! - cannot read credentials: ~/.ssh, cloud and registry logins, keychains, pacwiz's keys.env;
//! - do not inherit API keys from the environment.
//!
//! Network: installs always have it; code the model writes has none unless the user allowed it
//! (--net, /net, the net setting), so a script cannot send what it reads anywhere.
//! macOS: Seatbelt (sandbox-exec). Linux: Landlock and seccomp (llock.rs), which the kernel has
//! from 5.13 with nothing to install, else bubblewrap (bwrap); allowed sites go through
//! bubblewrap's network of its own, so without it such code gets no network.
//! PACWIZ_LINUX_SANDBOX=landlock or bubblewrap picks one. PACWIZ_SANDBOX: auto (default; warn
//! once when there is none), require (refuse to run without one), off.
//! Commands the user types (`pacwiz add`, `pacwiz up`) are not sandboxed: only model tool calls.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::process::Command;

/// What the processes of one tool call may write, and what they may not see.
#[derive(Clone, Debug, Default)]
pub struct Policy {
    pub write: Vec<PathBuf>,
    pub hide: Vec<PathBuf>,
    /// network for this call: installs always, model-written code only when the user allowed it
    pub net: bool,
    /// no network, but the sites in the hosts setting through pacwiz's proxy (egress.rs)
    pub proxy: bool,
}

thread_local! {
    // per thread: a tool call wraps its commands on the thread that set the policy
    static POLICY: RefCell<Option<Policy>> = const { RefCell::new(None) };
}
static WARNED: std::sync::Once = std::sync::Once::new();

/// R, Rscript or Rterm, by file name.
#[cfg_attr(not(windows), allow(dead_code))] // the Windows launcher gives R drive letters
pub(crate) fn is_r(prog: &std::ffi::OsStr) -> bool {
    Path::new(prog)
        .file_stem()
        .map(|s| s.to_string_lossy().to_lowercase())
        .is_some_and(|s| matches!(s.as_str(), "r" | "rscript" | "rterm"))
}

/// Environment variables a sandboxed process never gets.
pub const SECRET_ENV: [&str; 13] = [
    "ANTHROPIC_API_KEY",
    "ANTHROPIC_AUTH_TOKEN",
    "OPENAI_API_KEY",
    "OPENROUTER_API_KEY",
    "GEMINI_API_KEY",
    "DEEPSEEK_API_KEY",
    "XAI_API_KEY",
    "MODEL_API_KEY",
    "META_API_KEY",
    "AWS_BEARER_TOKEN_BEDROCK",
    "OLLAMA_API_KEY",
    "PACWIZ_API_KEY",
    "PACWIZ_MOCK",
];

/// A variable name that usually holds a secret: keys, tokens, passwords, credentials, and the
/// cloud and registry logins that go by other names.
pub fn secretish(name: &str) -> bool {
    let n = name.to_ascii_uppercase();
    const PARTS: [&str; 9] = [
        "KEY",
        "TOKEN",
        "SECRET",
        "PASSWORD",
        "PASSWD",
        "PASS",
        "CREDENTIAL",
        "AUTH",
        "COOKIE",
    ];
    const NAMES: [&str; 8] = [
        "AWS_ACCESS_KEY_ID",
        "AWS_SESSION_TOKEN",
        "GH_ENTERPRISE_TOKEN",
        "DATABASE_URL",
        "PGPASSWORD",
        "MYSQL_PWD",
        "SSH_AUTH_SOCK",
        "GPG_AGENT_INFO",
    ];
    // names that contain the words but hold nothing secret
    const FINE: [&str; 4] = [
        "KEYBOARD",
        "KEYMAP",
        "XAUTHORITY_DISPLAY",
        "PASSWORD_STORE_DIR",
    ];
    if NAMES.contains(&n.as_str()) {
        return true;
    }
    if FINE.iter().any(|f| n.contains(f)) {
        return false;
    }
    n.split(|c: char| !c.is_ascii_alphanumeric())
        .any(|w| PARTS.contains(&w) || w.ends_with("KEY") || w.ends_with("TOKEN"))
}

/// Files and folders under home that hold credentials.
const HIDE: &[&str] = &[
    ".ssh",
    ".aws",
    ".gnupg",
    ".azure",
    ".config/gcloud",
    ".config/gh",
    ".netrc",
    ".git-credentials",
    ".docker/config.json",
    ".kube",
    ".pypirc",
    ".cargo/credentials.toml",
    ".gem/credentials",
    ".claude/.credentials.json",
    ".hermes/.env",
    "Library/Keychains",
    ".password-store",
    // other agents' logins, and tokens tools keep in files
    ".codex/auth.json",
    ".config/opencode",
    ".local/share/opencode",
    // Gemini CLI and Antigravity: GEMINI_API_KEY in .env, sign-in and MCP OAuth tokens
    ".gemini",
    // MCP server lists, whose env often holds a server's token
    ".claude.json",
    ".cursor/mcp.json",
    ".config/Claude",
    "Library/Application Support/Claude",
    ".npmrc",
    ".pgpass",
    ".my.cnf",
    ".vault-token",
    ".terraform.d/credentials.tfrc.json",
    ".m2/settings.xml",
    ".gradle/gradle.properties",
    ".config/rclone",
    ".config/op",
    ".local/share/keyrings",
    ".huggingface",
    ".cache/huggingface/token",
    ".wrangler",
    ".config/.wrangler",
    // browser profiles hold the cookies that keep you signed in
    ".mozilla",
    ".config/google-chrome",
    ".config/chromium",
    ".config/BraveSoftware",
    "Library/Application Support/Google/Chrome",
    "Library/Application Support/Firefox",
    "Library/Application Support/BraveSoftware",
    "Library/Cookies",
];

/// Package caches installs write to.
const CACHES: [&str; 9] = [
    ".cache",
    "Library/Caches",
    ".npm",
    ".cargo/registry",
    ".cargo/git",
    "go/pkg/mod",
    ".m2",
    ".gem",
    ".local/share/renv",
];

/// Where packages usually live, writable with --here.
const LIBS: [&str; 7] = [
    "Library/R",
    "R",
    ".local",
    "Library/Python",
    ".cargo/bin",
    "go/bin",
    ".npm-global",
];

/// One line for `pacwiz aye` and `pacwiz doctor`: what protects your files from model code.
pub fn describe() -> String {
    match (mode().as_str(), kind()) {
        ("off", _) => "sandbox off (PACWIZ_SANDBOX=off): model code runs with your permissions".into(),
        (_, Some("appcontainer")) => "sandbox: appcontainer; model code writes only to its lab, cannot read your credentials and gets no API keys".into(),
        (_, Some(k)) => format!("sandbox: {k}; model code writes only to its lab, cannot read your credentials and gets no API keys"),
        ("require", None) => "no working sandbox here, and PACWIZ_SANDBOX=require: model code will not run".into(),
        _ => "no sandbox here (Linux: needs Landlock, kernel 5.13 or later, or bubblewrap): model code runs with your permissions".into(),
    }
}

pub fn mode() -> String {
    std::env::var("PACWIZ_SANDBOX").unwrap_or_else(|_| "auto".into())
}

/// The policy for a lab: its folder, temp and caches; with `here`, also `cwd` and the libraries.
pub fn policy(
    home: &Path,
    lab: &Path,
    here: bool,
    net: bool,
    cwd: &Path,
    pacwiz_home: &Path,
) -> Policy {
    let mut write = vec![
        lab.to_path_buf(),
        std::env::temp_dir(),
        PathBuf::from("/tmp"),
    ];
    write.extend(CACHES.iter().map(|c| home.join(c)));
    if here {
        write.push(cwd.to_path_buf());
        write.extend(LIBS.iter().map(|c| home.join(c)));
        for v in ["VIRTUAL_ENV", "CONDA_PREFIX", "R_LIBS_USER"] {
            if let Some(p) = std::env::var_os(v) {
                write.push(PathBuf::from(p));
            }
        }
    }
    let mut hide: Vec<PathBuf> = HIDE.iter().map(|h| home.join(h)).collect();
    hide.push(pacwiz_home.join("keys.env"));
    let proxy = !net && crate::egress::wanted();
    Policy {
        write,
        hide,
        net,
        proxy,
    }
}

/// Set (or clear) the policy for the tool call in progress; cleared when the guard drops.
pub struct Guard;
impl Guard {
    pub fn new(p: Policy) -> Guard {
        POLICY.with(|c| *c.borrow_mut() = Some(p));
        Guard
    }
}
impl Drop for Guard {
    fn drop(&mut self) {
        POLICY.with(|c| *c.borrow_mut() = None);
    }
}

/// bubblewrap is installed and can start here (Ubuntu 24.04 can block its user namespaces).
fn bwrap_works() -> bool {
    static OK: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OK.get_or_init(|| {
        crate::prov::on_path("bwrap")
            && Command::new("bwrap")
                .args([
                    "--ro-bind",
                    "/",
                    "/",
                    "--dev",
                    "/dev",
                    "--proc",
                    "/proc",
                    "--unshare-pid",
                    "--",
                    "true",
                ])
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status()
                .is_ok_and(|s| s.success())
    })
}

#[cfg(target_os = "linux")]
fn landlock_works() -> bool {
    crate::llock::works()
}
#[cfg(not(target_os = "linux"))]
fn landlock_works() -> bool {
    false
}
static NOSITES: std::sync::Once = std::sync::Once::new();

/// The sandbox this system has, if any.
pub fn kind() -> Option<&'static str> {
    if cfg!(windows) {
        Some("appcontainer")
    } else if cfg!(target_os = "macos") && Path::new("/usr/bin/sandbox-exec").exists() {
        Some("seatbelt")
    } else if cfg!(target_os = "linux") {
        let pick = std::env::var("PACWIZ_LINUX_SANDBOX").unwrap_or_default();
        if pick != "bubblewrap" && landlock_works() {
            Some("landlock")
        } else if pick != "landlock" && bwrap_works() {
            Some("bubblewrap")
        } else {
            None
        }
    } else {
        None
    }
}

/// A Seatbelt string literal: backslashes and quotes escaped.
fn lit(p: &Path) -> String {
    p.display()
        .to_string()
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
}

/// The Seatbelt profile: everything allowed, then writes denied except the policy's folders,
/// then reads of the hidden paths denied (later rules win).
pub fn seatbelt(p: &Policy, proxy: Option<u16>) -> String {
    let mut s =
        String::from("(version 1)\n(allow default)\n(deny file-write*)\n(allow file-write*\n");
    s.push_str("  (literal \"/dev/null\") (literal \"/dev/zero\") (regex #\"^/dev/tty\") (regex #\"^/dev/fd/\")\n");
    s.push_str("  (subpath \"/private/tmp\") (subpath \"/private/var/folders\")\n");
    for w in &p.write {
        s.push_str(&format!("  (subpath \"{}\")\n", lit(w)));
        if let Ok(c) = w.canonicalize() {
            s.push_str(&format!("  (subpath \"{}\")\n", lit(&c)));
        }
    }
    s.push_str(")\n(deny file-read* file-write*\n");
    for h in &p.hide {
        s.push_str(&format!("  (subpath \"{}\")\n", lit(h)));
    }
    s.push_str(")\n");
    if !p.net {
        // local sockets only: no remote address can be reached
        s.push_str("(deny network*)\n(allow network* (local unix))\n");
        if let Some(port) = proxy {
            // the proxy on this machine, which lets through only the allowed sites
            s.push_str(&format!(
                "(allow network-outbound (remote ip \"localhost:{port}\"))\n"
            ));
        }
    }
    s
}

/// The bubblewrap arguments: the whole system read-only, the policy's folders writable, hidden
/// paths replaced by empty ones, its own process and IPC namespaces, dead when pacwiz dies.
pub fn bwrap_args(p: &Policy, cwd: Option<&Path>) -> Vec<String> {
    let mut a: Vec<String> = ["--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc"]
        .map(String::from)
        .to_vec();
    for w in &p.write {
        if w.exists() {
            let w = w.display().to_string();
            a.extend(["--bind".into(), w.clone(), w]);
        }
    }
    for h in &p.hide {
        if h.is_dir() {
            a.extend(["--tmpfs".into(), h.display().to_string()]);
        } else if h.exists() {
            a.extend([
                "--ro-bind".into(),
                "/dev/null".into(),
                h.display().to_string(),
            ]);
        }
    }
    a.extend(
        [
            "--unshare-pid",
            "--unshare-ipc",
            "--die-with-parent",
            "--new-session",
        ]
        .map(String::from),
    );
    if !p.net {
        a.push("--unshare-net".into()); // a network of its own with only loopback
    }
    if let Some(d) = cwd {
        a.extend(["--chdir".into(), d.display().to_string()]);
    }
    a.push("--".into());
    a
}

/// `cmd`, run inside the sandbox when a policy is set (a model tool call is in progress), with
/// API keys removed from its environment. Err: PACWIZ_SANDBOX=require and no sandbox here.
pub fn wrap(cmd: &Command) -> Result<Command, String> {
    let pol = POLICY.with(|c| c.borrow().clone());
    let Some(pol) = pol else {
        return Ok(clone(cmd));
    };
    let m = mode();
    let mut k = if m == "off" { None } else { kind() };
    // allowed sites need a network of the sandbox's own (Landlock limits TCP by port, never by
    // address): bubblewrap when it is here, else no network at all
    if k == Some("landlock") && pol.proxy {
        if bwrap_works() {
            k = Some("bubblewrap");
        } else {
            NOSITES.call_once(|| {
                eprintln!("  note: reaching the sites in the hosts setting from model code needs bubblewrap on Linux; without it, this code has no network");
            });
        }
    }
    let pol = if k == Some("landlock") {
        Policy {
            proxy: false,
            ..pol
        }
    } else {
        pol
    };
    // the sites in the hosts setting, through the proxy (not on Windows: the network stays off)
    let proxy = if pol.proxy && (k != Some("appcontainer") || crate::egress::win_loopback()) {
        crate::egress::start()
            .map_err(|e| eprintln!("  note: the proxy for allowed sites did not start: {e}"))
            .ok()
    } else {
        None
    };
    let mut out = match k {
        Some("seatbelt") => {
            let mut c = Command::new("/usr/bin/sandbox-exec");
            c.arg("-p")
                .arg(seatbelt(&pol, proxy.map(|p| p.port)))
                .arg(cmd.get_program())
                .args(cmd.get_args());
            c
        }
        Some("appcontainer") => {
            // pacwiz starts itself as the launcher (winbox.rs): the AppContainer needs Win32 calls
            // that std::process::Command does not make
            let me = std::env::current_exe().map_err(|e| e.to_string())?;
            let pj = serde_json::json!({"write": pol.write, "net": pol.net}).to_string();
            let mut c = Command::new(me);
            c.arg("__sandbox")
                .arg(pj)
                .arg("--")
                .arg(cmd.get_program())
                .args(cmd.get_args());
            c
        }
        Some("landlock") => {
            // pacwiz starts itself as the launcher (llock.rs): it restricts itself, then becomes
            // the program
            let me = std::env::current_exe().map_err(|e| e.to_string())?;
            let pj = serde_json::json!({"write": pol.write, "hide": pol.hide, "net": pol.net})
                .to_string();
            let mut c = Command::new(me);
            c.arg("__landlock")
                .arg(pj)
                .arg("--")
                .arg(cmd.get_program())
                .args(cmd.get_args());
            c
        }
        Some(_) => {
            let mut c = Command::new("bwrap");
            c.args(bwrap_args(&pol, cmd.get_current_dir()));
            if let Some(p) = proxy {
                // a network of its own has only loopback: the relay inside carries connections
                // to the proxy's socket
                let me = std::env::current_exe().map_err(|e| e.to_string())?;
                c.arg(me).arg("__relay").arg(&p.sock).arg("--");
            }
            c.arg(cmd.get_program()).args(cmd.get_args());
            c
        }
        None => {
            if m == "require" {
                return Err("PACWIZ_SANDBOX=require, and this system has no working sandbox (Linux: needs Landlock, kernel 5.13 or later, or bubblewrap)".into());
            }
            if m != "off" {
                WARNED.call_once(|| {
                    eprintln!("  note: no sandbox here (Linux: needs Landlock, kernel 5.13 or later, or bubblewrap), so model code runs with your permissions");
                });
            }
            Command::new(cmd.get_program())
        }
    };
    if k.is_none() {
        out.args(cmd.get_args());
    }
    copy_env_dir(cmd, &mut out);
    for v in SECRET_ENV {
        out.env_remove(v);
    }
    // every other secret the user's shell or keys.env holds: model code never sees it (keys that
    // go to a site are handed over as stand-ins below, by the proxy)
    let stored: Vec<String> = crate::secrets::read(&crate::lab::home())
        .unwrap_or_default()
        .into_iter()
        .map(|(k, _)| k)
        .collect();
    for (k, _) in std::env::vars_os() {
        let k = k.to_string_lossy().into_owned();
        if secretish(&k) || stored.contains(&k) {
            out.env_remove(&k);
        }
    }
    if let Some(p) = proxy {
        for (k, v) in crate::egress::env(p.port) {
            out.env(k, v);
        }
    }
    Ok(out)
}

fn clone(cmd: &Command) -> Command {
    let mut c = Command::new(cmd.get_program());
    c.args(cmd.get_args());
    copy_env_dir(cmd, &mut c);
    c
}

fn copy_env_dir(from: &Command, to: &mut Command) {
    for (k, v) in from.get_envs() {
        match v {
            Some(v) => to.env(k, v),
            None => to.env_remove(k),
        };
    }
    if let Some(d) = from.get_current_dir() {
        to.current_dir(d);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profiles_and_args_say_what_they_should() {
        let home = Path::new("/home/u");
        let p = policy(
            home,
            Path::new("/home/u/.pacwiz/labs/1"),
            false,
            false,
            Path::new("/home/u/w"),
            Path::new("/home/u/.pacwiz"),
        );
        assert!(p.write.iter().any(|w| w.ends_with("labs/1")));
        assert!(
            !p.write.iter().any(|w| w.ends_with("w")),
            "cwd only with --here"
        );
        assert!(p.hide.iter().any(|h| h.ends_with(".ssh")));
        assert!(p.hide.iter().any(|h| h.ends_with("keys.env")));
        let s = seatbelt(&p, None);
        assert!(s.contains("(deny file-write*)") && s.contains(&lit(&home.join(".ssh"))));
        assert!(
            s.find("(deny file-write*)") < s.find("(allow file-write*"),
            "allow comes after the deny"
        );
        assert!(
            s.contains("(deny network*)") && bwrap_args(&p, None).contains(&"--unshare-net".into())
        );
        let here = policy(
            home,
            Path::new("/l"),
            true,
            true,
            Path::new("/home/u/w"),
            Path::new("/home/u/.pacwiz"),
        );
        assert!(here.write.iter().any(|w| w == Path::new("/home/u/w")));
        assert!(
            !seatbelt(&here, None).contains("(deny network*)")
                && !bwrap_args(&here, None).contains(&"--unshare-net".into())
        );
        assert_eq!(lit(Path::new("/a\"b")), "/a\\\"b");
    }

    #[test]
    fn secrets_in_the_environment_are_known() {
        for n in [
            "GITHUB_TOKEN",
            "AWS_SECRET_ACCESS_KEY",
            "AWS_ACCESS_KEY_ID",
            "NPM_TOKEN",
            "STRIPE_API_KEY",
            "PGPASSWORD",
            "DATABASE_URL",
            "MY_SERVICE_TOKEN",
            "HF_TOKEN",
            "SSH_AUTH_SOCK",
            "OPENAI_APIKEY",
            "db_password",
            "BASIC_AUTH",
        ] {
            assert!(secretish(n), "{n}");
        }
        for n in [
            "PATH",
            "HOME",
            "LANG",
            "R_LIBS",
            "PACWIZ_HOSTS",
            "KEYBOARD_LAYOUT",
            "TERM",
            "PWD",
            "PYTHONPATH",
        ] {
            assert!(!secretish(n), "{n}");
        }
    }

    #[test]
    fn r_is_known_by_its_file_name() {
        for p in ["Rscript", "R", "/usr/bin/R", "Rterm.exe"] {
            assert!(is_r(std::ffi::OsStr::new(p)), "{p}");
        }
        // backslashes separate folders only on Windows
        if cfg!(windows) {
            assert!(is_r(std::ffi::OsStr::new("C:\\R\\bin\\Rscript.exe")));
        }
        for p in ["python3", "Rust", "cmd.exe", "rg"] {
            assert!(!is_r(std::ffi::OsStr::new(p)), "{p}");
        }
    }

    /// End to end with the real sandbox of this system (skipped when there is none).
    #[test]
    fn sandboxed_code_cannot_write_outside_or_read_secrets() {
        let _g = ENV.lock().unwrap_or_else(|e| e.into_inner());
        // Windows: the launcher is the pacwiz binary itself, tested in tests/sandbox.rs
        if kind().is_none() || cfg!(windows) {
            return;
        }
        // under the build folder, not the temporary folder (which the sandbox leaves writable)
        let t = std::env::current_dir()
            .unwrap()
            .join("target")
            .join(format!("sbx-{}", crate::lab::now_id()));
        // the temporary folders are writable by design, so a home inside one proves nothing (as
        // when cargo-mutants copies the tree to /tmp)
        if t.starts_with(std::env::temp_dir()) || t.starts_with("/tmp") {
            eprintln!("the build folder is in a temporary folder: skipped");
            return;
        }
        let (lab, home) = (t.join("lab"), t.join("home"));
        std::fs::create_dir_all(&lab).unwrap();
        std::fs::create_dir_all(home.join(".ssh")).unwrap();
        std::fs::write(home.join(".ssh").join("id"), "SECRET").unwrap();
        std::fs::write(home.join("notes.txt"), "mine").unwrap();
        // the temporary folder is writable by design, so the "outside" file is in home
        let _g = Guard::new(policy(&home, &lab, false, false, &t, &home.join(".pacwiz")));
        let run = |sh: &str| {
            let mut c = Command::new("sh");
            c.args(["-c", sh])
                .env("OPENAI_API_KEY", "sk-should-not-pass");
            let o = wrap(&c).unwrap().output().unwrap();
            (
                o.status.success(),
                String::from_utf8_lossy(&o.stdout).to_string(),
            )
        };
        let lab_s = lab.display().to_string();
        assert!(
            run(&format!("echo ok > '{lab_s}/x'")).0,
            "the lab is writable"
        );
        assert!(
            !run(&format!("echo no > '{}'", home.join("notes.txt").display())).0,
            "home is not"
        );
        assert_eq!(
            std::fs::read_to_string(home.join("notes.txt")).unwrap(),
            "mine"
        );
        let (_, got) = run(&format!(
            "cat '{}' 2>/dev/null; true",
            home.join(".ssh/id").display()
        ));
        assert!(!got.contains("SECRET"), "credentials are hidden: {got:?}");
        assert_eq!(
            run("printf %s \"$OPENAI_API_KEY\"").1,
            "",
            "API keys are not inherited"
        );
        // no network: a TCP connection to a public address fails at once (no route, or refused)
        if crate::prov::on_path("curl") {
            assert!(
                !run("curl -s -m 5 -o /dev/null https://example.com").0,
                "network is off"
            );
        }
        let _ = std::fs::remove_dir_all(&t);
    }

    /// PACWIZ_SANDBOX and PACWIZ_LINUX_SANDBOX: tests that set them, or need them unset, one at a time
    static ENV: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn set(k: &str, v: Option<&str>) {
        match v {
            Some(v) => std::env::set_var(k, v),
            None => std::env::remove_var(k),
        }
    }

    fn args(c: &Command) -> Vec<String> {
        c.get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect()
    }

    fn removed(c: &Command, k: &str) -> bool {
        c.get_envs().any(|(n, v)| n == k && v.is_none())
    }

    fn pol(proxy: bool) -> Policy {
        Policy {
            write: vec![std::env::temp_dir()],
            hide: vec![],
            net: false,
            proxy,
        }
    }

    #[test]
    fn the_sandbox_in_use_and_what_it_says() {
        let _g = ENV.lock().unwrap_or_else(|e| e.into_inner());
        set("PACWIZ_SANDBOX", None);
        assert_eq!(mode(), "auto");
        set("PACWIZ_SANDBOX", Some("require"));
        assert_eq!(mode(), "require");
        // what bubblewrap can do here is tried, not guessed
        let bw = crate::prov::on_path("bwrap")
            && Command::new("bwrap")
                .args([
                    "--ro-bind",
                    "/",
                    "/",
                    "--dev",
                    "/dev",
                    "--proc",
                    "/proc",
                    "--unshare-pid",
                    "--",
                    "true",
                ])
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status()
                .is_ok_and(|s| s.success());
        assert_eq!(bwrap_works(), bw);
        #[cfg(target_os = "linux")]
        {
            let ll = crate::llock::works();
            assert_eq!(landlock_works(), ll);
            set("PACWIZ_LINUX_SANDBOX", Some("landlock"));
            assert_eq!(kind(), ll.then_some("landlock"));
            set("PACWIZ_LINUX_SANDBOX", Some("bubblewrap"));
            assert_eq!(kind(), bw.then_some("bubblewrap"));
            set("PACWIZ_LINUX_SANDBOX", None);
            let first = if ll {
                Some("landlock")
            } else {
                bw.then_some("bubblewrap")
            };
            assert_eq!(kind(), first);
        }
        #[cfg(windows)]
        {
            assert_eq!(kind(), Some("appcontainer"));
        }
        // each kind, and none, in its own words
        let mut seen = vec![];
        for pick in [None, Some("landlock"), Some("bubblewrap")] {
            set("PACWIZ_LINUX_SANDBOX", pick);
            for m in ["auto", "require", "off"] {
                set("PACWIZ_SANDBOX", Some(m));
                let d = describe();
                let want = match (m, kind()) {
                    ("off", _) => "sandbox off (PACWIZ_SANDBOX=off)".to_string(),
                    (_, Some(k)) => format!("sandbox: {k}; model code writes only to its lab"),
                    ("require", None) => {
                        "no working sandbox here, and PACWIZ_SANDBOX=require".into()
                    }
                    _ => "no sandbox here (Linux: needs Landlock".into(),
                };
                assert!(d.starts_with(&want), "{m} {pick:?}: {d}");
                seen.push(d);
            }
        }
        assert!(seen.iter().all(|d| !d.is_empty()));
        set("PACWIZ_SANDBOX", None);
        set("PACWIZ_LINUX_SANDBOX", None);
    }

    #[test]
    fn commands_are_wrapped_only_while_a_policy_is_set() {
        let _g = ENV.lock().unwrap_or_else(|e| e.into_inner());
        set("PACWIZ_SANDBOX", None);
        set("PACWIZ_LINUX_SANDBOX", None);
        std::env::set_var("PACWIZ_TEST_SBX_TOKEN", "x");
        let mut cmd = Command::new("echo");
        cmd.arg("hi")
            .env("KEEP", "1")
            .env_remove("DROP")
            .current_dir(std::env::temp_dir());
        let same = |c: &Command| {
            assert!(c
                .get_envs()
                .any(|(k, v)| k == "KEEP" && v == Some("1".as_ref())));
            assert!(removed(c, "DROP"));
            assert_eq!(c.get_current_dir(), Some(std::env::temp_dir().as_path()));
        };
        // no tool call in progress: the command as it was
        let c = wrap(&cmd).unwrap();
        assert_eq!(
            (c.get_program(), args(&c)),
            ("echo".as_ref(), vec!["hi".to_string()])
        );
        same(&c);
        {
            let _p = Guard::new(pol(false));
            // off: the program itself, without the secrets of the environment
            set("PACWIZ_SANDBOX", Some("off"));
            let c = wrap(&cmd).unwrap();
            assert_eq!(
                (c.get_program(), args(&c)),
                ("echo".as_ref(), vec!["hi".to_string()])
            );
            same(&c);
            assert!(removed(&c, "OPENAI_API_KEY") && removed(&c, "PACWIZ_TEST_SBX_TOKEN"));
            set("PACWIZ_SANDBOX", None);
            match kind() {
                None => {
                    let c = wrap(&cmd).unwrap();
                    assert_eq!(args(&c), ["hi"]);
                    set("PACWIZ_SANDBOX", Some("require"));
                    assert!(wrap(&cmd)
                        .unwrap_err()
                        .starts_with("PACWIZ_SANDBOX=require"));
                }
                Some("landlock") => {
                    let c = wrap(&cmd).unwrap();
                    let a = args(&c);
                    assert_eq!(a[0], "__landlock");
                    assert_eq!(&a[2..], ["--", "echo", "hi"]);
                    let j: serde_json::Value = serde_json::from_str(&a[1]).unwrap();
                    assert_eq!(j["net"], false);
                    same(&c);
                    assert!(removed(&c, "PACWIZ_TEST_SBX_TOKEN"));
                }
                Some("seatbelt") => {
                    let c = wrap(&cmd).unwrap();
                    assert_eq!(c.get_program(), "/usr/bin/sandbox-exec");
                    assert!(args(&c).ends_with(&["echo".into(), "hi".into()]));
                }
                Some(_) => {}
            }
        }
        // landlock limits ports, not addresses: without bubblewrap, allowed sites mean no network
        if kind() == Some("landlock") && !bwrap_works() {
            let _p = Guard::new(pol(true));
            let c = wrap(&cmd).unwrap();
            assert_eq!(args(&c)[0], "__landlock");
            assert!(!c
                .get_envs()
                .any(|(k, _)| k == "HTTPS_PROXY" || k == "https_proxy"));
        }
        set("PACWIZ_SANDBOX", None);
        std::env::remove_var("PACWIZ_TEST_SBX_TOKEN");
    }
}
