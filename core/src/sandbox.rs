//! The sandbox around code a model asked pacwiz to run or install. The model writes the code, and
//! what it reads (package READMEs, help pages, data) can carry instructions, so its processes:
//! - write only to the lab (package caches included: the shared ones in home stay read-only, so
//!   nothing planted there runs later outside the sandbox), temporary folders, and with --here
//!   also the current folder and your package libraries;
//! - cannot read credentials (~/.ssh, cloud and registry logins, keychains, browser profiles,
//!   shell histories), nor pacwiz's own folder beyond the lab (keys, config, memory, other labs);
//! - do not inherit API keys, URLs with logins in them, or handles to the desktop session (D-Bus,
//!   X11, Wayland, ssh-agent, docker);
//! - cannot reach programs outside through Unix sockets (bubblewrap hides the session's socket
//!   folders and gives a /tmp of its own; Landlock refuses every Unix socket), nor type into your
//!   terminal;
//! - with --here, never run from your home folder (or a folder above it, or above pacwiz's): that
//!   would make ~/.bashrc, ~/.local/bin and autostart folders writable.
//!
//! Network: installs always have it; code the model writes has none unless the user allowed it
//! (--net, /net, the net setting), so a script cannot send what it reads anywhere.
//! macOS: Seatbelt (sandbox-exec). Linux: bubblewrap (bwrap) when it works, since its own mount
//! namespace hides socket folders while Unix sockets keep working (Python's multiprocessing needs
//! them); else Landlock and seccomp (llock.rs), with nothing to install, which refuse Unix
//! sockets. Allowed sites go through bubblewrap's network of its own, so without it such code
//! gets no network.
//! PACWIZ_LINUX_SANDBOX=landlock or bubblewrap picks one. PACWIZ_SANDBOX: auto (default) and
//! require both refuse to run model code when there is no working sandbox; off runs it without.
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
    /// never writable, even inside a write folder (pacwiz's folder, the shared package caches),
    /// except the write folders inside them (the lab)
    pub ro: Vec<PathBuf>,
    /// set for the sandboxed program: package tools pointed at caches in the lab
    pub env: Vec<(String, std::ffi::OsString)>,
    /// why nothing may run under this policy (--here in the home folder): wrap() says it
    pub refuse: Option<String>,
}

thread_local! {
    // per thread: a tool call wraps its commands on the thread that set the policy
    static POLICY: RefCell<Option<Policy>> = const { RefCell::new(None) };
}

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
    const PARTS: [&str; 12] = [
        "KEY",
        "TOKEN",
        "SECRET",
        "PASSWORD",
        "PASSWD",
        "PASS",
        "CREDENTIAL",
        "AUTH",
        "COOKIE",
        "PAT",
        "DSN",
        "WEBHOOK",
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

/// Handles to the desktop session and services outside the sandbox: a program holding one can
/// ask them to run things unsandboxed (systemd-run --user, docker run, xdotool).
const IPC_ENV: [&str; 17] = [
    "DBUS_SESSION_BUS_ADDRESS",
    "DBUS_SYSTEM_BUS_ADDRESS",
    "DISPLAY",
    "WAYLAND_DISPLAY",
    "XAUTHORITY",
    "SSH_AUTH_SOCK",
    "GPG_AGENT_INFO",
    "XDG_RUNTIME_DIR",
    "DOCKER_HOST",
    "KRB5CCNAME",
    // terminals and editors that take commands on a socket (tmux send-keys, kitty @, code -r)
    "TMUX",
    "TMUX_PANE",
    "KITTY_LISTEN_ON",
    "KITTY_WINDOW_ID",
    "VSCODE_IPC_HOOK_CLI",
    "WEZTERM_UNIX_SOCKET",
    "STY",
];

/// A URL in `v` carries a login: scheme://user:password@host; for a variable named like a URL
/// (..._URL, ..._URI, ..._DSN), any user@ at all, since a token often goes as the user name.
pub fn url_login(name: &str, v: &str) -> bool {
    let n = name.to_ascii_uppercase();
    let urlish = ["_URL", "_URI", "_DSN"].iter().any(|s| n.ends_with(s));
    v.match_indices("://").any(|(i, _)| {
        let auth = v[i + 3..]
            .split(['/', '?', '#', ' ', ',', ';'])
            .next()
            .unwrap_or("");
        auth.rfind('@')
            .is_some_and(|at| urlish || auth[..at].contains(':'))
    })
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
    ".claude",
    ".hermes/.env",
    "Library/Keychains",
    ".password-store",
    // other agents' logins, and tokens tools keep in files
    ".codex",
    ".config/github-copilot",
    ".config/glab-cli",
    ".config/git/credentials",
    ".cargo/credentials",
    ".ollama/id_ed25519",
    ".s3cfg",
    ".boto",
    ".oci",
    ".config/doctl",
    // R reads it at start, and it often holds GITHUB_PAT
    ".Renviron",
    // shell and REPL histories: tokens typed on a command line stay there
    ".bash_history",
    ".zsh_history",
    ".local/share/fish/fish_history",
    ".python_history",
    ".psql_history",
    ".mysql_history",
    ".sqlite_history",
    ".Rhistory",
    ".node_repl_history",
    ".lesshst",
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
    ".thunderbird",
    ".config/microsoft-edge",
    "Library/Application Support/Microsoft Edge",
    "Library/Application Support/Chromium",
    "Library/Thunderbird",
    ".config/google-chrome",
    ".config/chromium",
    ".config/BraveSoftware",
    "Library/Application Support/Google/Chrome",
    "Library/Application Support/Firefox",
    "Library/Application Support/BraveSoftware",
    "Library/Cookies",
    // browsers from snap and flatpak keep their profiles elsewhere
    "snap/firefox/common/.mozilla",
    "snap/chromium",
    ".var/app",
    ".kaggle/kaggle.json",
    ".config/hub",
    ".yarnrc.yml",
    ".bundle/config",
    // npm tools' saved logins (configstore), synced shell history, KDE's wallet
    ".config/configstore",
    ".local/share/atuin",
    ".local/share/kwalletd",
    ".config/Slack",
    ".config/discord",
    // the X server's cookie: with it any program can read keys and type into windows
    ".Xauthority",
];

/// The same on Windows, where they live under AppData.
const WIN_HIDE: &[&str] = &[
    "AppData/Local/Google/Chrome/User Data",
    "AppData/Local/Microsoft/Edge/User Data",
    "AppData/Local/BraveSoftware/Brave-Browser/User Data",
    "AppData/Roaming/Mozilla",
    "AppData/Roaming/Thunderbird",
    "AppData/Roaming/GitHub CLI",
    "AppData/Roaming/Microsoft/Windows/PowerShell/PSReadLine",
    "AppData/Roaming/gcloud",
    "AppData/Roaming/gnupg",
    "AppData/Roaming/Claude",
    "AppData/Roaming/rclone",
    "AppData/Roaming/postgresql",
    "AppData/Roaming/npm/etc/npmrc",
    "AppData/Roaming/Slack",
    "AppData/Roaming/discord",
    "AppData/Local/github-copilot",
    "AppData/Local/1Password",
    // R's home on Windows is Documents
    "Documents/.Renviron",
    "Documents/.Rhistory",
];

/// Package caches shared by every project: read-only, since a tool trusts what it finds there
/// (cargo never re-hashes an extracted crate, so an edited build.rs would run unsandboxed later).
/// Sandboxed tools get caches in the lab instead (Policy::env).
const SHARED: [&str; 9] = [
    ".cache",
    "Library/Caches",
    ".npm",
    ".cargo",
    "go/pkg/mod",
    ".m2",
    ".gem",
    ".local/share/renv",
    ".local/share/pnpm",
];

/// Where packages usually live, writable with --here. Not all of ~/.local: it holds pacwiz's own
/// folder, ~/.local/bin (on PATH) and systemd user units.
const LIBS: [&str; 10] = [
    "Library/R",
    "R",
    ".local/lib",
    ".local/share/R",
    ".local/share/renv",
    ".cache/R/renv",
    "Library/Python",
    ".cargo/bin",
    "go/bin",
    ".npm-global",
];

/// What model code may still use in pacwiz's folder besides its lab: the Java agent, and tools
/// pacwiz installed.
const PZ_KEEP: [&str; 2] = ["java", "tools"];

/// pacwiz's folder as model code sees it: hidden but for the lab and PZ_KEEP, so no other lab,
/// memory, config, MCP list or session can be read. Its files are listed even before they exist,
/// so none can be made either.
fn pz_hide(pz: &Path, lab: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = ["keys.env", "config.json", "memory.md", "mcp.json"]
        .iter()
        .map(|f| pz.join(f))
        .collect();
    let mut dirs = vec![pz.to_path_buf()];
    while let Some(d) = dirs.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p == lab || (d == pz && PZ_KEEP.iter().any(|k| p == pz.join(k))) {
                continue;
            }
            if lab.starts_with(&p) {
                dirs.push(p); // a folder on the way to the lab: hide its other entries
            } else if !out.contains(&p) {
                out.push(p);
            }
        }
    }
    out
}

/// Package tools pointed at caches in the lab: installs and runs work, slower at first, and
/// nothing they fetch is shared with code run outside the sandbox.
fn lab_env(home: &Path, lab: &Path, here: bool) -> Vec<(String, std::ffi::OsString)> {
    let c = lab.join("cache");
    // temporary files in the lab, not the shared /tmp: other users cannot see them, and under
    // Landlock a /tmp holding a read-only or hidden path takes no new files directly (R makes its
    // R_TempDir there and would not start). Only there: bubblewrap gives the lab a /tmp of its
    // own already, a long lab path breaks Unix sockets made in it (Python's multiprocessing), R
    // refuses a temporary folder with a space (macOS's Application Support), and the Windows
    // launcher sets them itself, needing the real %TEMP% to keep it out of the grants
    let t = lab.join("tmp");
    let temp: &[(&str, PathBuf)] = if kind() != Some("landlock") {
        &[]
    } else {
        let _ = std::fs::create_dir_all(&t);
        &[("TMPDIR", t.clone()), ("TMP", t.clone()), ("TEMP", t)]
    };
    let mut env: Vec<(String, std::ffi::OsString)> = temp
        .iter()
        .cloned()
        .chain([
            // its own CARGO_HOME: ~/.cargo stays read-only, and its credentials and config unread
            ("CARGO_HOME", c.join("cargo")),
            ("GOPATH", c.join("go")),
            ("GOMODCACHE", c.join("go/pkg/mod")),
            ("GOCACHE", c.join("go-build")),
            ("npm_config_cache", c.join("npm")),
            ("UV_CACHE_DIR", c.join("uv")),
            ("PIP_CACHE_DIR", c.join("pip")),
            ("XDG_CACHE_HOME", c.clone()),
            ("GEM_HOME", c.join("gem")),
            ("GEM_SPEC_CACHE", c.join("gem/specs")),
            ("R_USER_CACHE_DIR", c.join("R")),
            // the rest keep their stores outside XDG_CACHE_HOME, in folders that are read-only here
            ("npm_config_store_dir", c.join("pnpm-store")),
            ("PNPM_HOME", c.join("pnpm")),
            ("YARN_CACHE_FOLDER", c.join("yarn")),
            ("YARN_GLOBAL_FOLDER", c.join("yarn-global")),
            ("npm_config_devdir", c.join("node-gyp")),
            ("UV_PYTHON_INSTALL_DIR", c.join("uv-python")),
            ("UV_PYTHON_BIN_DIR", c.join("uv-python/bin")),
            ("UV_TOOL_DIR", c.join("uv-tools")),
            ("UV_TOOL_BIN_DIR", c.join("uv-tools/bin")),
        ])
        .map(|(k, v)| (k.to_string(), v.into_os_string()))
        .collect();
    if here {
        // installs with --here go where the user's own do (LIBS); cargo also records them in
        // two files there, writable only when they exist (cargo_lists), else programs stay in
        // the lab's CARGO_HOME/bin
        if cargo_lists(home).len() == 2 {
            env.push(("CARGO_INSTALL_ROOT".into(), home.join(".cargo").into()));
        }
        env.push(("GOBIN".into(), home.join("go/bin").into()));
    } else {
        // with --here, renv links the project's library into the user's cache, which must
        // outlive the lab
        env.push(("RENV_PATHS_ROOT".into(), c.join("renv").into()));
    }
    let add = |k: &str, extra: String| -> (String, std::ffi::OsString) {
        let mut v = std::env::var_os(k).unwrap_or_default();
        if !v.is_empty() {
            v.push(" ");
        }
        v.push(extra);
        (k.to_string(), v)
    };
    env.push(add(
        "MAVEN_OPTS",
        format!("-Dmaven.repo.local={}", c.join("m2").display()),
    ));
    // Go makes its module cache read-only, which would keep the lab from being removed
    env.push(add("GOFLAGS", "-modcacherw".into()));
    env
}

/// The files `cargo install` records what it installed in, when both exist: a sandbox can grant
/// a file that is there, not one to be made in the read-only ~/.cargo.
fn cargo_lists(home: &Path) -> Vec<PathBuf> {
    [".cargo/.crates.toml", ".cargo/.crates2.json"]
        .iter()
        .map(|f| home.join(f))
        .filter(|f| f.is_file())
        .collect()
}

/// `p` is `root` or inside it, where they really are; on Windows without regard to case, as its
/// file system compares names (Path::starts_with does not).
pub(crate) fn under(p: &Path, root: &Path) -> bool {
    if root.as_os_str().is_empty() {
        return false; // every path starts with ""
    }
    let real = |x: &Path| {
        // the deepest part that exists, where it really is, then the rest as written: a path not
        // made yet must compare as its existing parent does (/var is /private/var on macOS, a
        // short name such as RUNNER~1 is the long one on Windows), else a folder to be made in
        // home would not count as in home
        let (mut base, mut rest) = (x, vec![]);
        let c = loop {
            if let Ok(c) = base.canonicalize() {
                break rest.iter().rev().fold(c, |c: PathBuf, n| c.join(n));
            }
            match (base.parent(), base.file_name()) {
                (Some(p), Some(n)) => {
                    rest.push(n);
                    base = p;
                }
                // nothing of it exists, or a `..` would have to be resolved: as written
                _ => break x.to_path_buf(),
            }
        };
        if cfg!(windows) {
            // canonicalize gives \\?\C:\..., a path that was not there stays C:\...
            let s = c.to_string_lossy().to_lowercase();
            PathBuf::from(s.strip_prefix(r"\\?\").unwrap_or(&s).replace('/', "\\"))
        } else {
            c
        }
    };
    real(p).starts_with(real(root))
}

/// One line for `pacwiz aye` and `pacwiz doctor`: what protects your files from model code.
pub fn describe() -> String {
    match (mode().as_str(), kind()) {
        ("off", _) => "sandbox off (PACWIZ_SANDBOX=off): model code runs with your permissions".into(),
        (_, Some("appcontainer")) => "sandbox: appcontainer; model code writes only to its lab, cannot read your credentials and gets no API keys".into(),
        (_, Some("windows-user")) => "sandbox: windows-user (sandbox-runtime's srt-win); model code runs as a separate account, writes only to its lab, reaches the network only through pacwiz's proxy and gets no API keys".into(),
        (_, Some(k)) => format!("sandbox: {k}; model code writes only to its lab, cannot read your credentials and gets no API keys"),
        ("require", None) => "no working sandbox here, and PACWIZ_SANDBOX=require: model code will not run".into(),
        _ => "no working sandbox here (Linux: needs Landlock ABI 3, kernel 6.2 or later, or bubblewrap): model code will not run; PACWIZ_SANDBOX=off runs it without one".into(),
    }
}

pub fn mode() -> String {
    std::env::var("PACWIZ_SANDBOX").unwrap_or_else(|_| "auto".into())
}

/// The policy for a lab: its folder (caches in it) and temp; with `here`, also `cwd` and the
/// libraries. Never pacwiz's folder beyond the lab, nor the shared caches.
pub fn policy(
    home: &Path,
    lab: &Path,
    here: bool,
    net: bool,
    cwd: &Path,
    pacwiz_home: &Path,
) -> Policy {
    // on Windows HOME is often unset: the profile folder then
    let up = std::env::var_os("USERPROFILE").map(PathBuf::from);
    let home = match &up {
        Some(u) if home.as_os_str().is_empty() => u.as_path(),
        _ => home,
    };
    // --here makes the current folder writable: from home or above, that is ~/.bashrc,
    // ~/.local/bin, autostart and Startup folders, pacwiz's own keys
    let roots = [Some(home), up.as_deref(), Some(pacwiz_home)];
    let refuse = (here && roots.into_iter().flatten().any(|r| under(r, cwd))).then(|| {
        format!("--here is for a project folder, not your home folder: {} holds your home folder or pacwiz's, so code run from it could change your shell's start files and programs. Start pacwiz with --here in a project folder, or without --here.", cwd.display())
    });
    let mut write = vec![
        lab.to_path_buf(),
        std::env::temp_dir(),
        PathBuf::from("/tmp"),
    ];
    if here && refuse.is_none() {
        write.push(cwd.to_path_buf());
        write.extend(LIBS.iter().map(|c| home.join(c)));
        write.extend(cargo_lists(home));
        for v in ["VIRTUAL_ENV", "CONDA_PREFIX", "R_LIBS_USER"] {
            if let Some(p) = std::env::var_os(v) {
                write.push(PathBuf::from(p));
            }
        }
    }
    // nothing in pacwiz's folder is writable but the lab, even when cwd or a library holds it
    write.retain(|w| w == lab || !w.starts_with(pacwiz_home));
    let mut hide: Vec<PathBuf> = HIDE.iter().map(|h| home.join(h)).collect();
    if cfg!(windows) {
        hide.extend(WIN_HIDE.iter().map(|h| home.join(h)));
    }
    hide.extend(pz_hide(pacwiz_home, lab));
    let mut ro = vec![pacwiz_home.to_path_buf()];
    ro.extend(SHARED.iter().map(|c| home.join(c)));
    let proxy = !net && crate::egress::wanted();
    Policy {
        write,
        hide,
        net,
        proxy,
        ro,
        env: lab_env(home, lab, here),
        refuse,
    }
}

/// The program that starts sandboxed code: pacwiz itself (`__landlock`, `__sandbox`, `__relay`).
/// In a test build the running binary is the test harness, which knows none of those commands,
/// so tests use the pacwiz binary cargo builds in target/<profile>; a full
/// `cargo test` builds it, since the integration tests need it.
pub fn launcher() -> std::io::Result<PathBuf> {
    let me = std::env::current_exe()?;
    // the test binary sits in target/<profile>/deps, or with newer cargo in
    // target/<profile>/build/<pkg>/<hash>/out: the pacwiz binary is in the nearest folder above
    #[cfg(test)]
    {
        let name = format!("pacwiz{}", std::env::consts::EXE_SUFFIX);
        if let Some(b) = me
            .ancestors()
            .skip(1)
            .take(6)
            .map(|d| d.join(&name))
            .find(|b| b.is_file() && *b != me)
        {
            return Ok(b);
        }
    }
    Ok(me)
}

/// The policy of the tool call in progress on this thread, to carry onto threads it starts.
pub fn current() -> Option<Policy> {
    POLICY.with(|c| c.borrow().clone())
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

/// The file whose presence chooses the Windows user sandbox (`pacwiz sandbox install`).
fn win_user_mark() -> PathBuf {
    crate::lab::home().join("sandbox-windows-user")
}

/// The opt-in Windows sandbox is chosen: by `pacwiz sandbox install`, or PACWIZ_SANDBOX=windows-user.
fn win_user() -> bool {
    mode() == "windows-user" || (mode() != "appcontainer" && win_user_mark().exists())
}

/// `pacwiz sandbox install|off|uninstall|status`: the opt-in Windows sandbox, sandbox-runtime's
/// (Claude Code's) srt-win: model code runs as a separate local account, its network fenced by
/// the Windows Filtering Platform. Its install is machine-wide and asks for administrator rights
/// once; it is shared with sandbox-runtime when that is installed too.
pub fn cli(args: &[String]) -> Result<String, String> {
    if !cfg!(windows) {
        return Err("pacwiz sandbox: the Windows user sandbox is for Windows; here pacwiz uses the system's own sandbox".into());
    }
    let srt = |a: &[&str]| -> Result<(), String> {
        let me = std::env::current_exe().map_err(|e| e.to_string())?;
        let st = std::process::Command::new(me)
            .arg("--srt-win")
            .args(a)
            .status()
            .map_err(|e| e.to_string())?;
        if st.success() {
            Ok(())
        } else {
            Err(format!("srt-win {} failed ({st})", a[0]))
        }
    };
    match args.first().map(String::as_str) {
        Some("install") => {
            // one UAC prompt; your profile is not opened to the sandbox account (no profile grant)
            srt(&["install"])?;
            std::fs::write(win_user_mark(), "").map_err(|e| e.to_string())?;
            Ok("the Windows user sandbox is installed and chosen: model code runs as the sandbox account\n".into())
        }
        Some("off") => {
            let _ = std::fs::remove_file(win_user_mark());
            Ok("pacwiz uses the AppContainer sandbox again (the machine-wide install stays: pacwiz sandbox uninstall removes it)\n".into())
        }
        Some("uninstall") => {
            // the install is shared with sandbox-runtime (Claude Code): this removes it for both
            srt(&["uninstall"])?;
            let _ = std::fs::remove_file(win_user_mark());
            Ok(
                "the Windows user sandbox is removed; pacwiz uses the AppContainer sandbox\n"
                    .into(),
            )
        }
        Some("status") | None => {
            srt(&["status"])?;
            Ok(format!("chosen: {}\n", kind().unwrap_or("none")))
        }
        Some(x) => Err(format!(
            "pacwiz sandbox {x}: use install, off, uninstall or status"
        )),
    }
}

/// The sandbox this system has, if any.
pub fn kind() -> Option<&'static str> {
    if cfg!(windows) {
        Some(if win_user() {
            "windows-user"
        } else {
            "appcontainer"
        })
    } else if cfg!(target_os = "macos") && Path::new("/usr/bin/sandbox-exec").exists() {
        Some("seatbelt")
    } else if cfg!(target_os = "linux") {
        // bubblewrap first: Unix sockets work in it (multiprocessing, forkserver), with the
        // session's hidden; Landlock can only refuse them all
        let pick = std::env::var("PACWIZ_LINUX_SANDBOX").unwrap_or_default();
        if pick != "landlock" && bwrap_works() {
            Some("bubblewrap")
        } else if pick != "bubblewrap" && landlock_works() {
            Some("landlock")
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

/// Programs that start others outside the sandbox (launchd jobs, apps, AppleScript, Shortcuts).
const MAC_LAUNCHERS: [&str; 5] = [
    "/bin/launchctl",
    "/usr/bin/open",
    "/usr/bin/osascript",
    "/usr/bin/automator",
    "/usr/bin/shortcuts",
];

/// LaunchServices: opens apps and documents for any program that asks, outside the sandbox.
const MAC_SERVICES: [&str; 3] = [
    "com.apple.coreservices.launchservicesd",
    "com.apple.lsd.mapdb",
    "com.apple.lsd.modifydb",
];

/// A Seatbelt rule `head` over the subpaths `ps` (and where they really are); nothing when `ps`
/// is empty, since a rule with no filter applies to every path.
fn rule(s: &mut String, head: &str, ps: &[&PathBuf]) {
    if ps.is_empty() {
        return;
    }
    s.push_str(&format!("({head}\n"));
    for p in ps {
        s.push_str(&format!("  (subpath \"{}\")\n", lit(p)));
        if let Ok(c) = p.canonicalize() {
            if &c != *p {
                s.push_str(&format!("  (subpath \"{}\")\n", lit(&c)));
            }
        }
    }
    s.push_str(")\n");
}

/// What ordinary programs (Python, R, node, git, compilers) need from macOS besides files and
/// sockets; everything not listed is refused. The lists are adapted from @anthropic-ai/sandbox-runtime
/// (Apache-2.0), without its LaunchServices names (com.apple.coreservices.launchservicesd,
/// com.apple.lsd.mapdb): they open apps outside the sandbox. Not listed on purpose: information
/// on processes outside this sandbox, any sysctl not named (`sysctl.` is the names' metadata, which
/// the sysctl program and R's detectCores look up), and file ioctls other than on these devices
/// (none on terminals: TIOCSTI types into them).
const MAC_BASE: &str = r#"(version 1)
(deny default)
(allow process-exec)
(allow process-fork)
(allow process-info* (target same-sandbox))
(allow signal (target same-sandbox))
(allow mach-priv-task-port (target same-sandbox))
(allow user-preference-read)
(allow file-read*)
(allow mach-lookup
  (global-name "com.apple.audio.systemsoundserver")
  (global-name "com.apple.distributed_notifications@Uv3")
  (global-name "com.apple.FontObjectsServer")
  (global-name "com.apple.fonts")
  (global-name "com.apple.logd")
  (global-name "com.apple.PowerManagement.control")
  (global-name "com.apple.system.logger")
  (global-name "com.apple.system.notification_center")
  (global-name "com.apple.system.opendirectoryd.libinfo")
  (global-name "com.apple.system.opendirectoryd.membership")
  (global-name "com.apple.bsd.dirhelper")
  (global-name "com.apple.securityd.xpc")
  (global-name "com.apple.SecurityServer"))
(allow ipc-posix-shm)
(allow ipc-posix-sem)
(allow iokit-open
  (iokit-registry-entry-class "IOSurfaceRootUserClient")
  (iokit-registry-entry-class "RootDomainUserClient")
  (iokit-user-client-class "IOSurfaceSendRight"))
(allow iokit-get-properties)
(allow system-socket (require-all (socket-domain AF_SYSTEM) (socket-protocol 2)))
(allow system-socket (socket-domain AF_UNIX))
(allow sysctl-read
  (sysctl-name "hw.activecpu")
  (sysctl-name "hw.busfrequency_compat")
  (sysctl-name "hw.byteorder")
  (sysctl-name "hw.cacheconfig")
  (sysctl-name "hw.cachelinesize_compat")
  (sysctl-name "hw.cpufamily")
  (sysctl-name "hw.cpufrequency")
  (sysctl-name "hw.cpufrequency_compat")
  (sysctl-name "hw.cputype")
  (sysctl-name "hw.l1dcachesize_compat")
  (sysctl-name "hw.l1icachesize_compat")
  (sysctl-name "hw.l2cachesize_compat")
  (sysctl-name "hw.l3cachesize_compat")
  (sysctl-name "hw.logicalcpu")
  (sysctl-name "hw.logicalcpu_max")
  (sysctl-name "hw.machine")
  (sysctl-name "hw.memsize")
  (sysctl-name "hw.ncpu")
  (sysctl-name "hw.nperflevels")
  (sysctl-name "hw.packages")
  (sysctl-name "hw.pagesize_compat")
  (sysctl-name "hw.pagesize")
  (sysctl-name "hw.physicalcpu")
  (sysctl-name "hw.physicalcpu_max")
  (sysctl-name "hw.tbfrequency_compat")
  (sysctl-name "hw.vectorunit")
  (sysctl-name "kern.argmax")
  (sysctl-name "kern.bootargs")
  (sysctl-name "kern.hostname")
  (sysctl-name "kern.maxfiles")
  (sysctl-name "kern.maxfilesperproc")
  (sysctl-name "kern.maxproc")
  (sysctl-name "kern.ngroups")
  (sysctl-name "kern.osproductversion")
  (sysctl-name "kern.osrelease")
  (sysctl-name "kern.ostype")
  (sysctl-name "kern.osvariant_status")
  (sysctl-name "kern.osversion")
  (sysctl-name "kern.secure_kernel")
  (sysctl-name "kern.tcsm_available")
  (sysctl-name "kern.tcsm_enable")
  (sysctl-name "kern.usrstack64")
  (sysctl-name "kern.version")
  (sysctl-name "kern.willshutdown")
  (sysctl-name "machdep.cpu.brand_string")
  (sysctl-name "machdep.ptrauth_enabled")
  (sysctl-name "security.mac.lockdown_mode_state")
  (sysctl-name "vm.loadavg")
  (sysctl-name-prefix "hw.optional.arm")
  (sysctl-name-prefix "hw.optional.arm.")
  (sysctl-name-prefix "hw.optional.armv8_")
  (sysctl-name-prefix "hw.perflevel")
  (sysctl-name-prefix "kern.proc.all")
  (sysctl-name-prefix "kern.proc.pgrp.")
  (sysctl-name-prefix "kern.proc.pid.")
  (sysctl-name-prefix "machdep.cpu.")
  (sysctl-name-prefix "net.routetable.")
  (sysctl-name-prefix "sysctl."))
(allow sysctl-write (sysctl-name "kern.tcsm_enable"))
(allow distributed-notification-post)
(allow file-ioctl
  (literal "/dev/null")
  (literal "/dev/zero")
  (literal "/dev/random")
  (literal "/dev/urandom")
  (literal "/dev/dtracehelper"))
"#;

/// The Seatbelt profile: everything refused (MAC_BASE), then reads anywhere and what ordinary
/// programs need, writes only to the policy's folders, then the read-only paths (but the write
/// folders inside them), then reads of the hidden paths denied (later rules win); no programs that
/// launch others, no Apple events or LaunchServices (open, osascript by other names), no terminal
/// ioctls; local Unix sockets but no connecting to one by path, the network only when allowed
/// (else the proxy's port alone), DNS only with the network. Not covered: other processes'
/// arguments and environments (KERN_PROCARGS2), which macOS 26 hands to any process of the same
/// user even under (deny default) (no process-info or sysctl-read rule refused it), so a key
/// exported in the shell that started pacwiz is readable from inside.
pub fn seatbelt(p: &Policy, proxy: Option<u16>) -> String {
    let mut s = String::from(MAC_BASE);
    s.push_str("(allow file-write*\n");
    s.push_str("  (literal \"/dev/null\") (literal \"/dev/zero\") (regex #\"^/dev/tty\") (regex #\"^/dev/fd/\")\n");
    s.push_str("  (subpath \"/private/tmp\") (subpath \"/private/var/folders\")\n");
    for w in &p.write {
        s.push_str(&format!("  (subpath \"{}\")\n", lit(w)));
        if let Ok(c) = w.canonicalize() {
            s.push_str(&format!("  (subpath \"{}\")\n", lit(&c)));
        }
    }
    s.push_str(")\n");
    rule(&mut s, "deny file-write*", &p.ro.iter().collect::<Vec<_>>());
    let inner: Vec<&PathBuf> = p.write.iter().filter(|w| inside(w, &p.ro)).collect();
    rule(&mut s, "allow file-write*", &inner);
    rule(
        &mut s,
        "deny file-read* file-write*",
        &p.hide.iter().collect::<Vec<_>>(),
    );
    s.push_str("(deny process-exec");
    for l in MAC_LAUNCHERS {
        s.push_str(&format!(" (literal \"{l}\")"));
    }
    s.push_str(")\n");
    // refused already by (deny default); said again so an allow added above cannot open them
    s.push_str("(deny appleevent-send)\n");
    // no launchd jobs: one runs outside the sandbox
    s.push_str("(deny job-creation)\n");
    s.push_str("(deny mach-lookup");
    for n in MAC_SERVICES {
        s.push_str(&format!(" (global-name \"{n}\")"));
    }
    s.push_str(")\n(deny file-ioctl (regex #\"^/dev/tty\"))\n");
    if p.net {
        s.push_str("(allow network*)\n");
        // certificate checks of programs using the system's TLS (Go, Swift); trustd fetches
        // revocation lists itself, so only with the network
        s.push_str("(allow mach-lookup (global-name \"com.apple.trustd.agent\"))\n");
    } else {
        // local sockets only: no remote address can be reached
        s.push_str("(allow network* (local unix))\n");
        if let Some(port) = proxy {
            // the proxy on this machine, which lets through only the allowed sites
            s.push_str(&format!(
                "(allow network-outbound (remote ip \"localhost:{port}\"))\n"
            ));
        }
    }
    // no Unix socket by path (docker.sock, agents' sockets): they reach programs outside
    s.push_str("(deny network-outbound (remote unix-socket (path-regex #\"^/\")))\n");
    if p.net {
        // DNS goes through mDNSResponder's socket; without the network a lookup would still carry
        // data out in the names it asks for (the proxy, reached by port, resolves names itself)
        s.push_str("(allow network-outbound (remote unix-socket (path-literal \"/private/var/run/mDNSResponder\")))\n");
    }
    s
}

/// `w` is strictly inside one of `rs`.
fn inside(w: &Path, rs: &[PathBuf]) -> bool {
    rs.iter().any(|r| w.starts_with(r) && w != r)
}

/// Folders of sockets that reach the desktop session and services outside the sandbox: the
/// user's runtime folder (D-Bus session bus, Wayland, pipewire, gpg-agent), X11, the system bus.
fn sock_dirs() -> Vec<PathBuf> {
    let mut v = vec![PathBuf::from("/tmp/.X11-unix"), PathBuf::from("/run/dbus")];
    if let Some(d) = std::env::var_os("XDG_RUNTIME_DIR") {
        v.push(d.into());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if let Ok(m) = std::fs::metadata("/proc/self") {
            v.push(format!("/run/user/{}", m.uid()).into());
        }
    }
    v.dedup();
    v
}

/// The bubblewrap arguments: the whole system read-only, the policy's folders writable (but not
/// the read-only paths in them), the session's socket folders and docker's socket emptied, hidden
/// paths replaced by empty ones, a /tmp of its own (the lab's tmp folder: no tmux, kitty, editor
/// or other program's sockets there; `keep`, the proxy's folder, stays), namespaces of its own
/// (the network shared only when allowed), a session of its own (no typing into the terminal),
/// dead when pacwiz dies.
pub fn bwrap_args(p: &Policy, cwd: Option<&Path>, keep: Option<&Path>) -> Vec<String> {
    let mut a: Vec<String> = ["--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc"]
        .map(String::from)
        .to_vec();
    let s = |p: &Path| p.display().to_string();
    for w in p.write.iter().filter(|w| w.exists()) {
        a.extend(["--bind".into(), s(w), s(w)]);
    }
    for r in p.ro.iter().filter(|r| r.exists()) {
        a.extend(["--ro-bind".into(), s(r), s(r)]);
    }
    let socks: Vec<PathBuf> = sock_dirs().into_iter().filter(|d| d.is_dir()).collect();
    for d in &socks {
        a.extend(["--tmpfs".into(), s(d)]);
    }
    let mut tmps = vec![PathBuf::from("/tmp"), std::env::temp_dir()];
    tmps.dedup();
    tmps.retain(|t| t.is_dir());
    // the lab is the first write folder that is not a temporary one
    let own = p
        .write
        .iter()
        .find(|w| !tmps.contains(w))
        .map(|l| l.join("tmp"))
        .filter(|t| std::fs::create_dir_all(t).is_ok());
    for t in &tmps {
        match &own {
            Some(o) => a.extend(["--bind".into(), s(o), s(t)]),
            None => a.extend(["--tmpfs".into(), s(t)]),
        }
    }
    // a write folder inside a read-only or emptied one stays writable: the lab in pacwiz's
    // folder or in /tmp, the proxy's socket folder
    let covered: Vec<PathBuf> = p.ro.iter().chain(&socks).chain(&tmps).cloned().collect();
    for w in p
        .write
        .iter()
        .map(PathBuf::as_path)
        .chain(keep)
        .filter(|w| w.exists() && inside(w, &covered))
    {
        a.extend(["--bind".into(), s(w), s(w)]);
    }
    // pacwiz's own Java agent and tools stay readable when pacwiz's folder is in /tmp
    for d in ["java", "tools"].map(|n| crate::lab::home().join(n)) {
        if d.exists() && inside(&d, &covered) {
            a.extend(["--ro-bind".into(), s(&d), s(&d)]);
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
    let mut docker: Vec<PathBuf> = ["/run/docker.sock", "/var/run/docker.sock"]
        .iter()
        .filter_map(|d| Path::new(d).canonicalize().ok())
        .collect();
    docker.dedup();
    for d in &docker {
        a.extend(["--ro-bind".into(), "/dev/null".into(), s(d)]);
    }
    a.extend(["--unshare-all", "--die-with-parent", "--new-session"].map(String::from));
    if p.net {
        a.push("--share-net".into()); // else a network of its own with only loopback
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
    if let (Some(r), false) = (&pol.refuse, m == "off") {
        return Err(r.clone());
    }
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
    #[cfg(windows)]
    if pol.net && k == Some("windows-user") {
        eprintln!("  note: the Windows user sandbox has no open network: only the sites in `hosts`, through pacwiz's proxy");
    }
    let proxy = if pol.proxy && (k != Some("appcontainer") || crate::egress::win_loopback()) {
        crate::egress::start()
            .map_err(|e| eprintln!("  note: the proxy for allowed sites did not start: {e}"))
            .ok()
    } else {
        None
    };
    // package tools pointed at the lab's caches (the command's own settings win: copied below)
    let lab_env = |c: &mut Command| {
        for (k, v) in &pol.env {
            c.env(k, v);
        }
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
        Some("appcontainer") | Some("windows-user") => {
            // pacwiz starts itself as the launcher (winbox.rs): the AppContainer needs Win32 calls
            // that std::process::Command does not make
            let me = launcher().map_err(|e| e.to_string())?;
            let pj = serde_json::json!({"write": pol.write, "hide": pol.hide, "ro": pol.ro, "net": pol.net})
                .to_string();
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
            let me = launcher().map_err(|e| e.to_string())?;
            let pj = serde_json::json!({"write": pol.write, "hide": pol.hide, "ro": pol.ro, "net": pol.net})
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
            let keep = proxy.as_ref().and_then(|p| p.sock.parent());
            c.args(bwrap_args(&pol, cmd.get_current_dir(), keep));
            if let Some(p) = proxy {
                // a network of its own has only loopback: the relay inside carries connections
                // to the proxy's socket
                let me = launcher().map_err(|e| e.to_string())?;
                c.arg(me).arg("__relay").arg(&p.sock).arg("--");
            }
            // --share-net shares the session's abstract Unix sockets too (X11's
            // @/tmp/.X11-unix/X0 takes keystrokes): with the network on, the program runs under
            // Landlock's scopes, which refuse abstract sockets and signals outside the sandbox.
            // They need Landlock ABI 6 (Linux 6.12); below it, or when pacwiz itself lives in a
            // temporary folder the sandbox replaces, abstract sockets stay reachable
            #[cfg(target_os = "linux")]
            if pol.net && crate::llock::abi() >= 6 {
                let me = launcher().map_err(|e| e.to_string())?;
                if !me.starts_with("/tmp") && !me.starts_with(std::env::temp_dir()) {
                    c.arg(me)
                        .arg("__landlock")
                        .arg(crate::llock::SCOPE_ONLY)
                        .arg("--");
                }
            }
            c.arg(cmd.get_program()).args(cmd.get_args());
            c
        }
        None => {
            if m == "require" {
                return Err("PACWIZ_SANDBOX=require, and this system has no working sandbox (Linux: needs Landlock ABI 3, kernel 6.2 or later, or bubblewrap)".into());
            }
            // fail closed: a note on stderr is unseen under `pacwiz serve`
            if m != "off" {
                return Err("no working sandbox here, so model code was not run: install bubblewrap, or use a kernel with Landlock ABI 3 (Linux 6.2 or later), or set PACWIZ_SANDBOX=off to run it without a sandbox".into());
            }
            Command::new(cmd.get_program())
        }
    };
    if k.is_none() {
        out.args(cmd.get_args());
    } else {
        lab_env(&mut out);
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
    for (k, v) in std::env::vars_os() {
        let k = k.to_string_lossy().into_owned();
        if secretish(&k) || stored.contains(&k) || url_login(&k, &v.to_string_lossy()) {
            out.env_remove(&k);
        }
    }
    for v in IPC_ENV {
        out.env_remove(v);
    }
    if let Some(p) = proxy {
        for (k, v) in crate::egress::env(p.port) {
            out.env(k, v);
        }
    }
    // the Windows user sandbox runs the program as another account, with that account's own
    // environment: the launcher hands over what pacwiz set here, named in this variable
    if k == Some("windows-user") {
        let set: Vec<String> = out
            .get_envs()
            .filter(|(_, v)| v.is_some())
            .map(|(k, _)| k.to_string_lossy().into_owned())
            .collect();
        out.env("PACWIZ_SANDBOX_ENV", set.join(";"));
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
        assert!(s.starts_with("(version 1)\n(deny default)\n") && !s.contains("(allow default)"));
        assert!(s.contains(&lit(&home.join(".ssh"))));
        // information on this sandbox's processes only
        assert!(s.contains("(allow process-info* (target same-sandbox))"));
        assert!(!s.contains("(allow process-info*)"));
        assert!(!s.contains("launchservicesd\")\n") && !s.contains("(allow sysctl-read)"));
        assert!(
            !s.contains("(allow network*)")
                && !bwrap_args(&p, None, None).contains(&"--share-net".into())
        );
        // the proxy by its port, and nothing else on this machine
        let px = seatbelt(&p, Some(8123));
        assert!(px.contains("(allow network-outbound (remote ip \"localhost:8123\"))"));
        assert!(!px.contains("trustd"));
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
            seatbelt(&here, None).contains("(allow network*)")
                && bwrap_args(&here, None, None).contains(&"--share-net".into())
        );
        assert_eq!(lit(Path::new("/a\"b")), "/a\\\"b");
    }

    #[test]
    fn caches_libraries_and_pacwiz_folder() {
        let t = std::env::temp_dir().join(format!("pacwiz-pol-{}", std::process::id()));
        let (home, pz) = (t.join("home"), t.join("home/.local/share/pacwiz"));
        let lab = pz.join("labs/1");
        for d in ["labs/1", "labs/2", "java", "tools", "skills"] {
            std::fs::create_dir_all(pz.join(d)).unwrap();
        }
        std::fs::write(pz.join("memory.md"), "m").unwrap();
        let p = policy(&home, &lab, true, false, &home.join("w"), &pz);
        // shared caches: not writable, and read-only
        for c in [
            ".cargo",
            ".cargo/registry",
            ".cache",
            "go/pkg/mod",
            ".m2",
            ".gem",
            ".npm",
        ] {
            assert!(!p.write.contains(&home.join(c)), "{c}");
        }
        assert!(p.ro.contains(&home.join(".cargo")) && p.ro.contains(&pz));
        // the lab's caches instead
        let env = |k: &str| {
            p.env
                .iter()
                .find(|(n, _)| n == k)
                .map(|(_, v)| PathBuf::from(v))
        };
        for k in [
            "CARGO_HOME",
            "GOPATH",
            "GOMODCACHE",
            "GOCACHE",
            "npm_config_cache",
            "UV_CACHE_DIR",
            "PIP_CACHE_DIR",
            "XDG_CACHE_HOME",
            "GEM_HOME",
            "R_USER_CACHE_DIR",
        ] {
            assert!(env(k).unwrap().starts_with(lab.join("cache")), "{k}");
        }
        assert!(p
            .env
            .iter()
            .any(|(k, v)| k == "MAVEN_OPTS" && v.to_string_lossy().contains("maven.repo.local")));
        // --here: the libraries in ~/.local, never all of it (pacwiz's folder, ~/.local/bin)
        assert!(p.write.contains(&home.join(".local/lib")));
        assert!(!p.write.contains(&home.join(".local")));
        // pacwiz's folder: hidden but for the lab and what code there uses
        for h in [
            "labs/2",
            "memory.md",
            "skills",
            "config.json",
            "mcp.json",
            "keys.env",
        ] {
            assert!(p.hide.contains(&pz.join(h)), "{h}");
        }
        for k in ["labs/1", "labs", "java", "tools"] {
            assert!(!p.hide.contains(&pz.join(k)), "{k}");
        }
        // bubblewrap: pacwiz's folder read-only, then the lab writable again, then hidden paths
        let a = bwrap_args(&p, None, None);
        let at = |flag: &str, path: &Path| {
            a.windows(2)
                .position(|w| w[0] == flag && Path::new(&w[1]) == path)
        };
        let (ro, rw) = (
            at("--ro-bind", &pz).unwrap(),
            a.iter().rposition(|x| Path::new(x) == lab).unwrap(),
        );
        assert!(ro < rw, "{a:?}");
        assert!(at("--tmpfs", &pz.join("labs/2")).unwrap() > rw);
        // seatbelt: the same order
        let s = seatbelt(&p, None);
        let first = s.find("(allow file-write*\n").unwrap();
        let deny = s.find("(deny file-write*\n").unwrap();
        let again = s.rfind("(allow file-write*\n").unwrap();
        let hide = s.find("(deny file-read* file-write*\n").unwrap();
        assert!(first < deny && deny < again && again < hide, "{s}");
        assert!(s[again..hide].contains(&lit(&lab)));
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn bubblewrap_and_seatbelt_close_the_ways_out() {
        let mut p = pol(false);
        let a = bwrap_args(&p, None, None);
        for f in ["--unshare-all", "--new-session", "--die-with-parent"] {
            assert!(a.contains(&f.to_string()), "{f}");
        }
        assert!(!a.contains(&"--share-net".into()));
        for d in sock_dirs().iter().filter(|d| d.is_dir()) {
            assert!(
                a.windows(2)
                    .any(|w| w[0] == "--tmpfs" && Path::new(&w[1]) == d),
                "{d:?} {a:?}"
            );
        }
        if let Ok(d) = Path::new("/run/docker.sock").canonicalize() {
            assert!(a
                .windows(3)
                .any(|w| w[0] == "--ro-bind" && w[1] == "/dev/null" && Path::new(&w[2]) == d));
        }
        p.net = true;
        assert!(bwrap_args(&p, None, None).contains(&"--share-net".into()));
        // seatbelt: no launchers or Unix sockets whatever the network, DNS only with it
        for net in [false, true] {
            p.net = net;
            let s = seatbelt(&p, None);
            for l in MAC_LAUNCHERS {
                assert!(s.contains(&format!("(literal \"{l}\")")), "{l}");
            }
            let deny = s
                .find("(deny network-outbound (remote unix-socket (path-regex #\"^/\")))")
                .unwrap();
            if net {
                assert!(s.find("mDNSResponder").unwrap() > deny);
            } else {
                assert!(!s.contains("mDNSResponder"), "no DNS without the network");
            }
            assert!(s.contains("(deny job-creation)"));
            // empty lists make no rule (a rule with no filter covers every path)
            assert!(!s.contains("(deny file-read* file-write*\n)"));
        }
    }

    #[test]
    fn here_is_refused_in_home_and_above() {
        let _g = ENV.lock().unwrap_or_else(|e| e.into_inner());
        let t = std::env::temp_dir().join(format!("pacwiz-here-{}", std::process::id()));
        let (home, pz) = (t.join("home"), t.join("home/.local/share/pacwiz"));
        let lab = pz.join("labs/1");
        std::fs::create_dir_all(&lab).unwrap();
        std::fs::create_dir_all(home.join("proj")).unwrap();
        for cwd in [&home, &t, &home.join(".local")] {
            let p = policy(&home, &lab, true, false, cwd, &pz);
            let r = p.refuse.clone().unwrap_or_default();
            assert!(r.starts_with("--here is for a project folder"), "{cwd:?}");
            assert!(!p.write.contains(cwd), "{cwd:?} {:?}", p.write);
            let _p = Guard::new(p);
            set("PACWIZ_SANDBOX", None);
            assert_eq!(wrap(&Command::new("true")).unwrap_err(), r);
        }
        // a project folder, or no --here, is fine
        assert!(policy(&home, &lab, true, false, &home.join("proj"), &pz)
            .refuse
            .is_none());
        assert!(policy(&home, &lab, false, false, &home, &pz)
            .refuse
            .is_none());
        // a link to home is home
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&home, t.join("h")).unwrap();
            assert!(policy(&home, &lab, true, false, &t.join("h"), &pz)
                .refuse
                .is_some());
        }
        assert!(under(&home.join("a/b"), &home) && !under(&home, &home.join("a")));
        assert!(!under(&home, Path::new("")), "an empty root holds nothing");
        if cfg!(windows) {
            assert!(under(Path::new("C:\\Users\\X\\a"), Path::new("c:/users/x")));
        }
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn caches_outside_xdg_go_to_the_lab_too() {
        let home = Path::new("/home/u");
        let lab = Path::new("/home/u/.pacwiz/labs/1");
        let p = policy(
            home,
            lab,
            false,
            false,
            Path::new("/w"),
            Path::new("/home/u/.pacwiz"),
        );
        for k in [
            "npm_config_store_dir",
            "PNPM_HOME",
            "YARN_CACHE_FOLDER",
            "npm_config_devdir",
            "UV_PYTHON_INSTALL_DIR",
            "UV_PYTHON_BIN_DIR",
        ] {
            assert!(
                p.env
                    .iter()
                    .any(|(n, v)| n == k && Path::new(v).starts_with(lab)),
                "{k}"
            );
        }
        // no ~/.cargo/.crates.toml here: cargo install keeps to the lab
        assert!(!p.env.iter().any(|(n, _)| n == "CARGO_INSTALL_ROOT"));
        let s = seatbelt(&p, None);
        for r in [
            "(deny appleevent-send)",
            "(global-name \"com.apple.lsd.modifydb\")",
            "(deny file-ioctl (regex #\"^/dev/tty\"))",
        ] {
            assert!(s.contains(r), "{r}");
        }
        // bubblewrap: /tmp is the lab's tmp folder, and the proxy's folder is bound back (Unix:
        // on Windows there is no /tmp to replace)
        #[cfg(unix)]
        {
            let keep = std::env::temp_dir().join("pacwiz-proxy-test");
            let _ = std::fs::create_dir_all(&keep);
            let t = std::env::temp_dir().join(format!("pacwiz-bwt-{}", std::process::id()));
            let q = Policy {
                write: vec![t.clone(), std::env::temp_dir()],
                ..Default::default()
            };
            let a = bwrap_args(&q, None, Some(&keep));
            let ks = keep.display().to_string();
            assert!(
                a.windows(3).any(|w| w[0] == "--bind"
                    && w[1] == t.join("tmp").display().to_string()
                    && w[2] == "/tmp"),
                "{a:?}"
            );
            let at = a.windows(3).position(|w| w[2] == "/tmp");
            let back = a
                .windows(3)
                .rposition(|w| w[0] == "--bind" && w[1] == ks && w[2] == ks);
            if keep.starts_with("/tmp") || keep.starts_with(std::env::temp_dir()) {
                assert!(back.is_some() && back > at, "{a:?}");
            }
            let _ = std::fs::remove_dir_all(&t);
            let _ = std::fs::remove_dir_all(&keep);
        }
    }

    #[test]
    fn logins_in_urls_are_secrets() {
        for (k, v) in [
            ("MY_DB", "postgres://u:pw@db:5432/x"),
            ("GIT_REMOTE_URL", "https://ghp_abc@github.com/a/b"),
            ("SENTRY_DSN", "https://key@o1.ingest.sentry.io/1"),
            (
                "PIP_INDEX",
                "https://a.example/simple https://u:p@b.example/simple",
            ),
        ] {
            assert!(url_login(k, v), "{k}");
        }
        for (k, v) in [
            ("HOMEPAGE", "https://example.com/a@b"),
            ("GIT_HOST", "ssh://git@github.com/x"),
            ("HTTP_PROXY", "http://proxy:3128"),
            ("PATH", "/usr/bin:/bin"),
        ] {
            assert!(!url_login(k, v), "{k}");
        }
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
            "GITHUB_PAT",
            "SENTRY_DSN",
            "SLACK_WEBHOOK_URL",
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
            "PATTERN",
            "XDG_DATA_DIRS",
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
        std::fs::create_dir_all(home.join(".cargo/registry")).unwrap();
        let pz = home.join(".pacwiz");
        std::fs::create_dir_all(&pz).unwrap();
        std::fs::write(pz.join("memory.md"), "MEMORY").unwrap();
        std::env::set_var("PACWIZ_TEST_SBX_URL", "https://u:pw@example.com/x");
        // the temporary folder is writable by design, so the "outside" file is in home
        let _g = Guard::new(policy(&home, &lab, false, false, &t, &pz));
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
        // shared caches are read-only; the tools get the lab's
        assert!(
            !run(&format!(
                "printf x > '{}'",
                home.join(".cargo/registry/x").display()
            ))
            .0,
            "a shared cache is not writable"
        );
        assert!(run("printf %s \"$CARGO_HOME\"").1.starts_with(&lab_s));
        // pacwiz's folder: memory not readable, nothing new made in it
        let (_, got) = run(&format!(
            "cat '{}' 2>/dev/null; true",
            pz.join("memory.md").display()
        ));
        assert!(!got.contains("MEMORY"), "{got:?}");
        assert!(!run(&format!("printf x > '{}'", pz.join("mcp.json").display())).0);
        // no session handles, no logins in URLs
        assert_eq!(
            run("printf %s \"$DBUS_SESSION_BUS_ADDRESS$PACWIZ_TEST_SBX_URL\"").1,
            ""
        );
        // no Unix socket to a program outside (Landlock refuses them all; bubblewrap only hides
        // the session's socket folders, so a socket elsewhere is not tried there)
        #[cfg(target_os = "linux")]
        if kind() == Some("landlock") && crate::prov::on_path("python3") {
            let sp = t.join("s");
            let _l = std::os::unix::net::UnixListener::bind(&sp).unwrap();
            assert!(
                !run(&format!("python3 -I -c \"import socket; socket.socket(socket.AF_UNIX).connect('{}')\" 2>/dev/null", sp.display())).0,
                "a Unix socket outside was reached"
            );
        }
        // bubblewrap: /tmp is the lab's own, so a socket another program keeps there (tmux,
        // kitty, an editor) is not even seen
        #[cfg(target_os = "linux")]
        if kind() == Some("bubblewrap") {
            let sp = PathBuf::from(format!("/tmp/pacwiz-sbx-sock-{}", std::process::id()));
            let _ = std::fs::remove_file(&sp);
            let _l = std::os::unix::net::UnixListener::bind(&sp).unwrap();
            let seen = run(&format!("test -e '{}'", sp.display())).0;
            let _ = std::fs::remove_file(&sp);
            assert!(!seen, "a socket in the real /tmp was seen");
            assert!(
                run("echo x > /tmp/y && test -s /tmp/y").0,
                "/tmp is writable"
            );
            // Unix sockets of its own work: multiprocessing's Manager talks over one
            if crate::prov::on_path("python3") {
                let (ok, out) = run(
                    "python3 -I -c 'import multiprocessing as m; print(m.Manager().list([7]))'",
                );
                assert!(ok && out.contains("[7]"), "{out}");
            }
        }
        std::env::remove_var("PACWIZ_TEST_SBX_URL");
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
            ro: vec![],
            env: vec![],
            refuse: None,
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
            let first = if bw {
                Some("bubblewrap")
            } else {
                ll.then_some("landlock")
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
                    _ => "no working sandbox here (Linux: needs Landlock".into(),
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
                    // auto fails closed too, in words of its own
                    assert!(wrap(&cmd)
                        .unwrap_err()
                        .starts_with("no working sandbox here"));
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
        // bubblewrap with the network: the program under Landlock's scopes where the kernel has
        // them (abstract Unix sockets are shared with the network)
        #[cfg(target_os = "linux")]
        if bwrap_works() {
            set("PACWIZ_LINUX_SANDBOX", Some("bubblewrap"));
            for net in [false, true] {
                let _p = Guard::new(Policy { net, ..pol(false) });
                let a = args(&wrap(&cmd).unwrap());
                let scoped = a.iter().any(|x| x == "__landlock");
                assert_eq!(scoped, net && crate::llock::abi() >= 6, "{a:?}");
                assert!(a.ends_with(&["echo".into(), "hi".into()]));
            }
            set("PACWIZ_LINUX_SANDBOX", None);
        }
        set("PACWIZ_SANDBOX", None);
        std::env::remove_var("PACWIZ_TEST_SBX_TOKEN");
    }
}
