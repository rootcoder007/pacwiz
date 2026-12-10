//! `pacwiz up`: find every package manager on this machine, list what is outdated, and update.
//! Checks are read-only and run in parallel. Updates run only with --apply, one manager at a
//! time with live output. Managers that need root are never run: pacwiz prints the command.

use crate::lab::{exec, Out};
use crate::prov::on_path;
use serde_json::{json, Value};
use std::path::Path;
use std::process::Command;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub name: String,
    pub from: String,
    pub to: String,
}

pub struct Mgr {
    pub name: &'static str,
    pub bin: &'static str,
    pub what: &'static str,
    /// read-only check command; empty = this manager cannot list updates
    pub check: &'static [&'static str],
    pub parse: fn(&str) -> Vec<Item>,
    /// update command; "{items}" expands to the outdated names (npm)
    pub apply: &'static [&'static str],
    /// needs root: printed, never run
    pub root: bool,
    /// big downloads: only when named
    pub heavy: bool,
}

const R_CHECK: &str = r#"r <- getOption("repos"); if (is.null(r) || identical(unname(r["CRAN"]), "@CRAN@")) r <- c(CRAN = "https://cloud.r-project.org")
w <- .libPaths()[file.access(.libPaths(), 2) == 0]
o <- old.packages(lib.loc = w, repos = r)
if (!is.null(o)) cat(sprintf("%s\t%s\t%s\n", o[, "Package"], o[, "Installed"], o[, "ReposVer"]), sep = "")"#;
const R_APPLY: &str = r#"r <- getOption("repos"); if (is.null(r) || identical(unname(r["CRAN"]), "@CRAN@")) r <- c(CRAN = "https://cloud.r-project.org")
w <- .libPaths()[file.access(.libPaths(), 2) == 0]
for (l in w) update.packages(lib.loc = l, instlib = l, repos = r, ask = FALSE, checkBuilt = TRUE, Ncpus = max(1L, parallel::detectCores() - 1L))"#;

pub fn mgrs() -> Vec<Mgr> {
    vec![
        Mgr {
            name: "r",
            bin: "Rscript",
            what: "R packages in your writable libraries",
            check: &["Rscript", "-e", R_CHECK],
            parse: p_tabs,
            apply: &["Rscript", "-e", R_APPLY],
            root: false,
            heavy: false,
        },
        Mgr {
            name: "brew",
            bin: "brew",
            what: "Homebrew formulae and casks",
            check: &["brew", "outdated", "--json=v2"],
            parse: p_brew,
            apply: &["brew", "upgrade"],
            root: false,
            heavy: false,
        },
        Mgr {
            name: "npm",
            bin: "npm",
            what: "global npm packages",
            check: &["npm", "outdated", "-g", "--json"],
            parse: p_npm,
            apply: &["npm", "install", "-g", "{items}"],
            root: false,
            heavy: false,
        },
        Mgr {
            name: "uv",
            bin: "uv",
            what: "uv tools",
            check: &["uv", "tool", "list", "--outdated"],
            parse: p_uv,
            apply: &["uv", "tool", "upgrade", "--all"],
            root: false,
            heavy: false,
        },
        Mgr {
            // packages installed with pip --user; the system Python belongs to apt, dnf or brew,
            // and a virtual environment to its project
            name: "pip",
            bin: "python3",
            what: "Python packages installed for this user (pip --user)",
            check: &[
                "python3",
                "-m",
                "pip",
                "list",
                "--outdated",
                "--user",
                "--format=json",
                "--disable-pip-version-check",
            ],
            parse: p_pip,
            apply: &[
                "python3",
                "-m",
                "pip",
                "install",
                "--user",
                "--upgrade",
                "{items}",
            ],
            root: false,
            heavy: false,
        },
        Mgr {
            name: "pipx",
            bin: "pipx",
            what: "pipx apps",
            check: &[],
            parse: p_none,
            apply: &["pipx", "upgrade-all"],
            root: false,
            heavy: false,
        },
        Mgr {
            name: "rustup",
            bin: "rustup",
            what: "Rust toolchains",
            check: &["rustup", "check"],
            parse: p_rustup,
            apply: &["rustup", "update"],
            root: false,
            heavy: false,
        },
        Mgr {
            name: "cargo",
            bin: "cargo-install-update",
            what: "cargo-installed programs",
            check: &["cargo", "install-update", "--list"],
            parse: p_cargo,
            apply: &["cargo", "install-update", "--all"],
            root: false,
            heavy: false,
        },
        Mgr {
            name: "gem",
            bin: "gem",
            what: "Ruby gems",
            check: &["gem", "outdated"],
            parse: p_gem,
            apply: &["gem", "update"],
            root: false,
            heavy: false,
        },
        Mgr {
            name: "tlmgr",
            bin: "tlmgr",
            what: "TeX Live packages",
            check: &["tlmgr", "update", "--list"],
            parse: p_tlmgr,
            apply: &["tlmgr", "update", "--self", "--all"],
            root: false,
            heavy: false,
        },
        Mgr {
            name: "gh",
            bin: "gh",
            what: "GitHub CLI extensions",
            check: &["gh", "extension", "upgrade", "--all", "--dry-run"],
            parse: p_lines,
            apply: &["gh", "extension", "upgrade", "--all"],
            root: false,
            heavy: false,
        },
        Mgr {
            name: "flatpak",
            bin: "flatpak",
            what: "Flatpak apps",
            check: &[
                "flatpak",
                "remote-ls",
                "--updates",
                "--columns=application,version",
            ],
            parse: p_ws2,
            apply: &["flatpak", "update", "-y"],
            root: false,
            heavy: false,
        },
        Mgr {
            name: "scoop",
            bin: "scoop",
            what: "Scoop apps",
            check: &["scoop", "status"],
            parse: p_lines,
            apply: &["scoop", "update", "*"],
            root: false,
            heavy: false,
        },
        Mgr {
            name: "winget",
            bin: "winget",
            what: "Windows apps (winget)",
            check: &["winget", "upgrade", "--accept-source-agreements"],
            parse: p_lines,
            apply: &[
                "winget",
                "upgrade",
                "--all",
                "--silent",
                "--accept-package-agreements",
                "--accept-source-agreements",
            ],
            root: false,
            heavy: false,
        },
        Mgr {
            name: "mas",
            bin: "mas",
            what: "Mac App Store apps",
            check: &["mas", "outdated"],
            parse: p_lines,
            apply: &["mas", "upgrade"],
            root: false,
            heavy: false,
        },
        Mgr {
            name: "claude",
            bin: "claude",
            what: "Claude Code",
            check: &[],
            parse: p_none,
            apply: &["claude", "update"],
            root: false,
            heavy: false,
        },
        Mgr {
            name: "ollama",
            bin: "ollama",
            what: "local Ollama models (large downloads)",
            check: &[],
            parse: p_none,
            apply: &["ollama", "pull", "{models}"],
            root: false,
            heavy: true,
        },
        Mgr {
            name: "conda",
            bin: "conda",
            what: "conda base environment",
            check: &[],
            parse: p_none,
            apply: &["conda", "update", "--all", "-y"],
            root: false,
            heavy: true,
        },
        Mgr {
            name: "apt",
            bin: "apt",
            what: "Debian/Ubuntu system packages",
            check: &["apt", "list", "--upgradable"],
            parse: p_apt,
            apply: &["sudo", "sh", "-c", "apt-get update && apt-get upgrade"],
            root: true,
            heavy: false,
        },
        Mgr {
            name: "dnf",
            bin: "dnf",
            what: "Fedora/RHEL system packages",
            check: &["dnf", "check-update", "-q"],
            parse: p_ws3,
            apply: &["sudo", "dnf", "upgrade"],
            root: true,
            heavy: false,
        },
        Mgr {
            name: "apk",
            bin: "apk",
            what: "Alpine and Wolfi system packages",
            check: &["apk", "list", "-u"],
            parse: p_apk,
            apply: &["sudo", "apk", "upgrade"],
            root: true,
            heavy: false,
        },
        Mgr {
            name: "pacman",
            bin: "checkupdates",
            what: "Arch system packages",
            check: &["checkupdates"],
            parse: p_arrow,
            apply: &["sudo", "pacman", "-Syu"],
            root: true,
            heavy: false,
        },
        Mgr {
            name: "snap",
            bin: "snap",
            what: "snaps",
            check: &["snap", "refresh", "--list"],
            parse: p_ws2h,
            apply: &["sudo", "snap", "refresh"],
            root: true,
            heavy: false,
        },
        Mgr {
            name: "macos",
            bin: "softwareupdate",
            what: "macOS system updates",
            check: &["softwareupdate", "-l"],
            parse: p_softup,
            apply: &["sudo", "softwareupdate", "-i", "-a"],
            root: true,
            heavy: false,
        },
        Mgr {
            name: "choco",
            bin: "choco",
            what: "Chocolatey packages (admin)",
            check: &["choco", "outdated", "-r"],
            parse: p_choco,
            apply: &["choco", "upgrade", "all", "-y"],
            root: true,
            heavy: false,
        },
    ]
}

fn it(n: &str, f: &str, t: &str) -> Item {
    Item {
        name: n.trim().into(),
        from: f.trim().into(),
        to: t.trim().into(),
    }
}

pub fn p_none(_: &str) -> Vec<Item> {
    vec![]
}
fn p_tabs(s: &str) -> Vec<Item> {
    s.lines()
        .filter_map(|l| {
            let v: Vec<&str> = l.split('\t').collect();
            (v.len() >= 3).then(|| it(v[0], v[1], v[2]))
        })
        .collect()
}
fn p_brew(s: &str) -> Vec<Item> {
    let v: Value = serde_json::from_str(s).unwrap_or(Value::Null);
    ["formulae", "casks"]
        .iter()
        .flat_map(|k| v[k].as_array().cloned().unwrap_or_default())
        .map(|x| {
            it(
                x["name"].as_str().unwrap_or("?"),
                x["installed_versions"][0].as_str().unwrap_or("?"),
                x["current_version"].as_str().unwrap_or("?"),
            )
        })
        .collect()
}
fn p_npm(s: &str) -> Vec<Item> {
    let v: Value = serde_json::from_str(s).unwrap_or(Value::Null);
    v.as_object()
        .into_iter()
        .flatten()
        .map(|(k, x)| {
            it(
                k,
                x["current"].as_str().unwrap_or("?"),
                x["latest"].as_str().unwrap_or("?"),
            )
        })
        .collect()
}
fn p_pip(s: &str) -> Vec<Item> {
    // [{"name": "requests", "version": "2.31.0", "latest_version": "2.34.2", ...}]
    let v: Value = serde_json::from_str(s.trim()).unwrap_or(Value::Null);
    v.as_array()
        .into_iter()
        .flatten()
        .map(|x| {
            it(
                x["name"].as_str().unwrap_or("?"),
                x["version"].as_str().unwrap_or("?"),
                x["latest_version"].as_str().unwrap_or("?"),
            )
        })
        .collect()
}
fn p_uv(s: &str) -> Vec<Item> {
    // "open-webui v0.11.0 [latest: 0.14.0]"
    s.lines()
        .filter_map(|l| {
            let (a, b) = l.split_once(" [latest: ")?;
            let (n, f) = a.split_once(' ')?;
            Some(it(n, f.trim_start_matches('v'), b.trim_end_matches(']')))
        })
        .collect()
}
fn p_rustup(s: &str) -> Vec<Item> {
    // "stable-aarch64-unknown-linux-gnu - update available: 1.96.1 (..) -> 1.100.1 (..)"
    s.lines()
        .filter_map(|l| {
            let (n, r) = l.split_once(" - update available")?;
            let (f, t) = r.trim_start_matches([' ', ':']).split_once(" -> ")?;
            Some(it(n, f.split(' ').next()?, t.split(' ').next()?))
        })
        .collect()
}
fn p_cargo(s: &str) -> Vec<Item> {
    // table: Package  Installed  Latest  Needs update   (rows ending in Yes)
    s.lines()
        .filter(|l| l.trim_end().ends_with("Yes"))
        .filter_map(|l| {
            let v: Vec<&str> = l.split_whitespace().collect();
            (v.len() >= 4).then(|| it(v[0], v[1], v[2]))
        })
        .collect()
}
fn p_gem(s: &str) -> Vec<Item> {
    // "bundler (4.0.11 < 4.1.1)"
    s.lines()
        .filter_map(|l| {
            let (n, r) = l.split_once(" (")?;
            let (f, t) = r.trim_end_matches(')').split_once(" < ")?;
            Some(it(n, f, t))
        })
        .collect()
}
fn p_tlmgr(s: &str) -> Vec<Item> {
    // "update:   pkgname    [123k]: local:    76000, source:    76773"
    s.lines()
        .filter_map(|l| {
            let r = l.strip_prefix("update:")?;
            let n = r.split_whitespace().next()?;
            let f = r.split("local:").nth(1)?.split(',').next()?;
            let t = r.split("source:").nth(1)?;
            Some(it(n, f, t))
        })
        .collect()
}
fn p_apt(s: &str) -> Vec<Item> {
    // "bluez-firmware/stable,stable 1.2-13+rpt3 all [upgradable from: 1.2-13+rpt2]"
    s.lines()
        .filter_map(|l| {
            let (n, r) = l.split_once('/')?;
            let to = r.split_whitespace().nth(1)?;
            let f = r.split("from: ").nth(1)?.trim_end_matches(']');
            Some(it(n, f, to))
        })
        .collect()
}
/// apk names a package and its version together, as name-version-rN, and names may hold dashes.
fn apk_split(s: &str) -> (&str, &str) {
    let rel = s.rfind('-').unwrap_or(0);
    match s[..rel].rfind('-') {
        Some(i) => (&s[..i], &s[i + 1..]),
        None => (s, ""),
    }
}
fn p_apk(s: &str) -> Vec<Item> {
    // "curl-8.11.1-r0 x86_64 {curl} (curl) [upgradable from: curl-8.11.0-r0]"
    s.lines()
        .filter_map(|l| {
            let new = l.split_whitespace().next()?;
            let old = l
                .split("[upgradable from: ")
                .nth(1)?
                .trim_end_matches(']')
                .trim();
            let (name, to) = apk_split(new);
            Some(it(name, apk_split(old).1, to))
        })
        .collect()
}
fn p_arrow(s: &str) -> Vec<Item> {
    // "name 1.0 -> 1.1"
    s.lines()
        .filter_map(|l| {
            let v: Vec<&str> = l.split_whitespace().collect();
            (v.len() == 4 && v[2] == "->").then(|| it(v[0], v[1], v[3]))
        })
        .collect()
}
fn p_ws2(s: &str) -> Vec<Item> {
    s.lines()
        .filter_map(|l| {
            let v: Vec<&str> = l.split_whitespace().collect();
            (v.len() >= 2).then(|| it(v[0], "", v[1]))
        })
        .collect()
}
fn p_ws2h(s: &str) -> Vec<Item> {
    p_ws2(&s.lines().skip(1).collect::<Vec<_>>().join("\n"))
}
fn p_ws3(s: &str) -> Vec<Item> {
    s.lines()
        .filter_map(|l| {
            let v: Vec<&str> = l.split_whitespace().collect();
            (v.len() == 3).then(|| it(v[0], "", v[1]))
        })
        .collect()
}
fn p_choco(s: &str) -> Vec<Item> {
    s.lines()
        .filter_map(|l| {
            let v: Vec<&str> = l.split('|').collect();
            (v.len() >= 3).then(|| it(v[0], v[1], v[2]))
        })
        .collect()
}
fn p_softup(s: &str) -> Vec<Item> {
    s.lines()
        .filter_map(|l| l.trim().strip_prefix("* Label: ").map(|n| it(n, "", "")))
        .collect()
}
/// Fallback for tables: every non-empty line that is not a header or rule.
fn p_lines(s: &str) -> Vec<Item> {
    s.lines()
        .map(str::trim)
        .filter(|l| {
            !l.is_empty()
                && !l.starts_with('-')
                && !l.starts_with("Name")
                && !l.starts_with("No ")
                && !l.contains("upgrades available")
                && !l.starts_with("Scoop")
        })
        .map(|l| it(l, "", ""))
        .collect()
}

pub struct Found {
    pub mgr: Mgr,
    pub out: Option<Out>,
    pub items: Vec<Item>,
}

pub fn found() -> Vec<Mgr> {
    mgrs().into_iter().filter(|m| on_path(m.bin)).collect()
}

fn nothing(_: &str) -> Vec<Item> {
    vec![]
}

/// The two GitHub lines (gh.rs): clones behind their remote, and packages installed from git.
fn github_mgr(name: &'static str) -> Mgr {
    Mgr {
        name,
        bin: "git",
        what: if name == "git" {
            "git clones behind their remote"
        } else {
            "packages installed from GitHub"
        },
        check: &[],
        parse: nothing,
        apply: &[],
        root: false,
        heavy: false,
    }
}

fn github_stale(name: &str) -> Vec<crate::gh::Stale> {
    if name == "git" {
        // your repository folders only: a check of the whole machine should not depend on
        // where it was started
        crate::gh::clones(&crate::repos::roots(&std::env::temp_dir()))
    } else {
        let home = std::env::var_os("HOME")
            .map(std::path::PathBuf::from)
            .unwrap_or_default();
        let mut v = crate::gh::r_packages();
        v.extend(crate::gh::pip_packages());
        v.extend(crate::gh::cargo_packages(&home));
        v
    }
}

/// Run every check in parallel, each with a time limit.
pub fn check(sel: &[String]) -> Vec<Found> {
    let want = |n: &str| sel.is_empty() || sel.iter().any(|s| s == n);
    let gh: Vec<_> = ["git", "github"]
        .into_iter()
        .filter(|n| want(n) && on_path("git"))
        .map(|n| {
            std::thread::spawn(move || Found {
                mgr: github_mgr(n),
                out: Some(Out::default()),
                items: github_stale(n)
                    .into_iter()
                    .map(|s| Item {
                        name: s.name,
                        from: s.have,
                        to: s.latest,
                    })
                    .collect(),
            })
        })
        .collect();
    let mut all = check_managers(sel);
    all.extend(gh.into_iter().filter_map(|h| h.join().ok()));
    all
}

fn check_managers(sel: &[String]) -> Vec<Found> {
    run_checks(
        found()
            .into_iter()
            .filter(|m| sel.is_empty() || sel.iter().any(|s| s == m.name))
            .collect(),
    )
}

/// Each manager's check on a thread of its own.
fn run_checks(ms: Vec<Mgr>) -> Vec<Found> {
    let hs: Vec<_> = ms
        .into_iter()
        .map(|m| {
            std::thread::spawn(move || {
                if m.check.is_empty() {
                    return Found {
                        mgr: m,
                        out: None,
                        items: vec![],
                    };
                }
                let mut c = Command::new(m.check[0]);
                c.args(&m.check[1..]);
                let out = exec(&mut c, Duration::from_secs(300)).unwrap_or_else(|e| Out {
                    status: -1,
                    stderr: e.to_string(),
                    ..Default::default()
                });
                let items = (m.parse)(&out.stdout);
                Found {
                    mgr: m,
                    out: Some(out),
                    items,
                }
            })
        })
        .collect();
    hs.into_iter().filter_map(|h| h.join().ok()).collect()
}

pub fn report(fs: &[Found]) -> (String, Value) {
    report_c(fs, false)
}

/// As report, coloured for a terminal when `c`: the manager bold, what it covers dim, what is
/// out of date in red, up to date in green.
pub fn report_c(fs: &[Found], c: bool) -> (String, Value) {
    let p = |code: &str, s: &str| {
        if c {
            format!("{code}{s}\x1b[0m")
        } else {
            s.to_string()
        }
    };
    let mut s = String::new();
    let mut js = vec![];
    let total: usize = fs.iter().map(|f| f.items.len()).sum();
    for f in fs {
        let m = &f.mgr;
        let state = match &f.out {
            None => "cannot list updates; --apply updates everything".to_string(),
            Some(o) if o.timed_out => "check timed out".into(),
            Some(_) if !f.items.is_empty() => format!("{} outdated", f.items.len()),
            Some(o) if o.status != 0 && !(m.name == "npm" || m.name == "dnf") => format!(
                "check failed: {}",
                o.stderr.lines().last().unwrap_or("").trim()
            ),
            Some(_) => "up to date".into(),
        };
        let st = if state.ends_with("outdated") {
            p("\x1b[1;38;2;224;83;58m", &state)
        } else if state == "up to date" {
            p("\x1b[38;2;126;198;124m", &state)
        } else {
            p("\x1b[2m", &state)
        };
        s.push_str(&format!(
            "{} {} {}{}\n",
            p("\x1b[1m", &format!("{:<8}", m.name)),
            p("\x1b[2m", &format!("{:<40}", m.what)),
            st,
            p(
                "\x1b[2m",
                if m.root {
                    "  [needs root]"
                } else if m.heavy {
                    "  [only when named]"
                } else {
                    ""
                }
            )
        ));
        for i in f.items.iter().take(12) {
            let arrow = if i.from.is_empty() && i.to.is_empty() {
                String::new()
            } else {
                format!("{} {} {}", p("\x1b[2m", &i.from), p("\x1b[2m", "→"), i.to)
            };
            s.push_str(&format!("           {:<32} {}\n", i.name, arrow));
        }
        if f.items.len() > 12 {
            s.push_str(&format!("           ... and {} more\n", f.items.len() - 12));
        }
        js.push(json!({"manager": m.name, "what": m.what, "root": m.root, "state": state,
                       "items": f.items.iter().map(|i| json!({"name": i.name, "from": i.from, "to": i.to})).collect::<Vec<_>>()}));
    }
    s.push_str(&format!(
        "\n{} updates found across {} package managers.\n",
        p("\x1b[1m", &total.to_string()),
        fs.len()
    ));
    (s, json!({"managers": js, "total": total}))
}

/// Join a command for display so it can be pasted into a shell as is.
pub fn shell_join(args: &[String]) -> String {
    args.iter()
        .map(|a| {
            if !a.is_empty()
                && a.bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"-_./=:@+%,".contains(&c))
            {
                a.clone()
            } else {
                format!("'{}'", a.replace('\'', "'\\''"))
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn ollama_models() -> Vec<String> {
    let o = Command::new("ollama")
        .arg("list")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();
    o.lines()
        .skip(1)
        .filter_map(|l| l.split_whitespace().next())
        .filter(|n| !n.contains("cloud"))
        .map(String::from)
        .collect()
}

/// Update. Records the check results first, so there is a list of what changed.
/// A name parsed from a package manager's output, safe to pass back to it as an argument: package
/// name characters only, and never something an option parser would read as an option.
pub fn safe_name(n: &str) -> bool {
    !n.is_empty()
        && !n.starts_with('-')
        && n.len() <= 214
        && n.chars()
            .all(|c| c.is_ascii_alphanumeric() || "@._/+:-".contains(c))
}

pub fn apply(home: &Path, sel: &[String]) -> Result<bool, String> {
    apply_found(home, sel, check(sel))
}

/// Apply what `fs` found: managers named in `sel` (or all but heavy ones), root ones only printed.
fn apply_found(home: &Path, sel: &[String], fs: Vec<Found>) -> Result<bool, String> {
    let (txt, js) = report(&fs);
    eprint!("{txt}");
    let dir = home.join("up");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let stamp = crate::lab::now_id();
    let _ = std::fs::write(dir.join(format!("{stamp}-before.json")), js.to_string());
    let mut ok = true;
    let mut log = vec![];
    for f in &fs {
        let m = &f.mgr;
        if m.heavy && !sel.iter().any(|s| s == m.name) {
            continue;
        }
        if f.out.is_some() && f.items.is_empty() {
            continue;
        }
        let mut args: Vec<String> = vec![];
        for a in m.apply {
            match *a {
                "{items}" => args.extend(
                    f.items
                        .iter()
                        .filter(|i| safe_name(&i.name))
                        .map(|i| format!("{}@latest", i.name)),
                ),
                "{models}" => args.extend(ollama_models().into_iter().filter(|m| safe_name(m))),
                a => args.push(a.into()),
            }
        }
        if m.root {
            if crate::sys::interactive()
                && crate::sys::ask(&format!("\n{}: {} updates need root. Run `{}` now (sudo asks for your password; pacwiz never sees it)?", m.name, f.items.len(), shell_join(&args)))
            {
                let good = crate::sys::run_attached(&args);
                ok &= good;
                log.push(json!({"manager": m.name, "ok": good}));
            } else {
                eprintln!("\n{}: needs root, run it yourself:\n  {}", m.name, shell_join(&args));
            }
            continue;
        }
        if m.name == "git" || m.name == "github" {
            for s in github_stale(m.name) {
                match crate::gh::update(&s) {
                    Ok(w) => eprintln!("  {w}"),
                    Err(e) => {
                        ok = false;
                        eprintln!("  {e}");
                    }
                }
            }
            log.push(json!({"manager": m.name, "ok": ok}));
            continue;
        }
        if m.name == "ollama" {
            // one pull per model
            for model in ollama_models().into_iter().filter(|m| safe_name(m)) {
                eprintln!("\n== ollama pull {model}");
                let st = Command::new("ollama")
                    .args(["pull", &model])
                    .stdout(std::process::Stdio::from(std::io::stderr()))
                    .status();
                ok &= st.map(|s| s.success()).unwrap_or(false);
            }
            continue;
        }
        eprintln!(
            "\n== {}: {}",
            m.name,
            shell_join(&args).chars().take(120).collect::<String>()
        );
        let st = Command::new(&args[0])
            .args(&args[1..])
            .stdout(std::process::Stdio::from(std::io::stderr()))
            .status();
        let good = st.as_ref().map(|s| s.success()).unwrap_or(false);
        ok &= good;
        log.push(json!({"manager": m.name, "ok": good}));
        eprintln!("== {}: {}", m.name, if good { "done" } else { "FAILED" });
    }
    let _ = std::fs::write(
        dir.join(format!("{stamp}-applied.json")),
        json!(log).to_string(),
    );
    let _ = std::fs::write(dir.join("last"), &stamp);
    Ok(ok)
}

/// Days since the last check, for the reminder in `aye`.
pub fn days_since(home: &Path) -> Option<u64> {
    let t = std::fs::metadata(home.join("up").join("last"))
        .ok()?
        .modified()
        .ok()?;
    Some(t.elapsed().ok()?.as_secs() / 86_400)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pip_outdated_json_is_read() {
        let v = p_pip(
            r#"[{"name": "requests", "version": "2.31.0", "latest_version": "2.34.2", "latest_filetype": "wheel"}]"#,
        );
        assert_eq!(v.len(), 1);
        assert_eq!(
            (v[0].name.as_str(), v[0].from.as_str(), v[0].to.as_str()),
            ("requests", "2.31.0", "2.34.2")
        );
        assert!(p_pip("").is_empty() && p_pip("[]").is_empty());
    }

    #[test]
    fn parsers_on_real_output() {
        // apk list -u on Alpine 3.20.0 (Wolfi prints the same)
        assert_eq!(
            p_apk("apk-tools-2.14.13-r0 aarch64 {apk-tools} (GPL-2.0-only) [upgradable from: apk-tools-2.14.4-r0]\nbusybox-binsh-1.36.1-r31 aarch64 {busybox} (GPL-2.0-only) [upgradable from: busybox-binsh-1.36.1-r28]\nca-certificates-bundle-20261020-r0 aarch64 {ca-certificates} (MPL-2.0 AND MIT) [upgradable from: ca-certificates-bundle-20240226-r0]\n"),
            vec![
                it("apk-tools", "2.14.4-r0", "2.14.13-r0"),
                it("busybox-binsh", "1.36.1-r28", "1.36.1-r31"),
                it("ca-certificates-bundle", "20240226-r0", "20261020-r0"),
            ]
        );
        assert_eq!(
            p_uv("open-webui v0.11.0 [latest: 0.14.0]\n- open-webui\n"),
            vec![it("open-webui", "0.11.0", "0.14.0")]
        );
        assert_eq!(
            p_rustup("stable-aarch64-unknown-linux-gnu - update available: 1.96.1 (31fca3adb 2026-06-26) -> 1.100.1 (20ddd0171 2026-11-25)\nrustup - update available : 1.29.0 -> 1.29.3\n"),
            vec![it("stable-aarch64-unknown-linux-gnu", "1.96.1", "1.100.1"), it("rustup", "1.29.0", "1.29.3")]
        );
        assert_eq!(p_apt("Listing...\nbluez-firmware/stable,stable 1.2-13+rpt3 all [upgradable from: 1.2-13+rpt2]\n"), vec![it("bluez-firmware", "1.2-13+rpt2", "1.2-13+rpt3")]);
        assert_eq!(
            p_gem("bundler (4.0.11 < 4.1.1)\n"),
            vec![it("bundler", "4.0.11", "4.1.1")]
        );
        assert_eq!(
            p_npm(r#"{"npm":{"current":"12.2.0","wanted":"12.2.3","latest":"12.2.3"}}"#),
            vec![it("npm", "12.2.0", "12.2.3")]
        );
        assert_eq!(
            p_brew(r#"{"formulae":[{"name":"abseil","installed_versions":["20260107.1"],"current_version":"20260817.0"}],"casks":[{"name":"dotnet-sdk","installed_versions":["10.0.300"],"current_version":"11.0.100"}]}"#).len(),
            2
        );
        assert_eq!(
            p_tabs("fixest\t0.12.1\t0.13.0\n"),
            vec![it("fixest", "0.12.1", "0.13.0")]
        );
        assert_eq!(
            p_arrow("linux 6.1 -> 6.2\n"),
            vec![it("linux", "6.1", "6.2")]
        );
        assert_eq!(
            p_choco("git|2.40|2.47|false\n"),
            vec![it("git", "2.40", "2.47")]
        );
        assert!(p_brew("not json").is_empty() && p_npm("").is_empty());
    }

    #[test]
    fn display_is_paste_safe() {
        let a: Vec<String> = [
            "sudo",
            "sh",
            "-c",
            "apt-get update && apt-get upgrade",
            "it's",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        assert_eq!(
            shell_join(&a),
            "sudo sh -c 'apt-get update && apt-get upgrade' 'it'\\''s'"
        );
    }

    #[test]
    fn root_managers_never_run_and_names_unique() {
        let ms = mgrs();
        for m in &ms {
            assert_eq!(
                m.root,
                m.apply[0] == "sudo" || m.name == "choco",
                "{}",
                m.name
            );
            assert_eq!(ms.iter().filter(|x| x.name == m.name).count(), 1);
        }
    }

    #[test]
    fn more_parsers() {
        assert_eq!(
            p_cargo("Package  Installed  Latest  Needs update\nripgrep  v14.0.0  v14.1.0  Yes\nfd  v9  v9  No\nx  Yes\n"),
            vec![it("ripgrep", "v14.0.0", "v14.1.0")]
        );
        assert_eq!(
            p_tlmgr("update:   amsmath    [123k]: local:    76000, source:    76773\nother line\n"),
            vec![it("amsmath", "76000", "76773")]
        );
        assert!(p_arrow("a 1 => 2\na 1 -> 2 3\n").is_empty());
        assert_eq!(p_ws2("a 1\nb\n"), vec![it("a", "", "1")]);
        assert_eq!(p_ws2h("Name Version\na 1\n"), vec![it("a", "", "1")]);
        assert_eq!(p_ws3("a 1 x\nb 2\nc 3 y z\n"), vec![it("a", "", "1")]);
        assert_eq!(
            p_softup("Software Update found:\n* Label: macOS 15.2-24C101\n\tTitle: macOS\n"),
            vec![it("macOS 15.2-24C101", "", "")]
        );
        assert_eq!(
            p_lines("Name Id Version\n----\n\nNo installed package found\n2 upgrades available.\nScoop is up to date\n  git  \n-x\n"),
            vec![it("git", "", "")]
        );
    }

    #[test]
    fn names_that_are_safe_to_pass_back() {
        for ok in ["ripgrep", "@scope/pkg", "a.b_c+d:e-1", &"a".repeat(214)] {
            assert!(safe_name(ok), "{ok}");
        }
        for bad in ["", "-rf", "--all", "a b", "a;b", "a$(x)", &"a".repeat(215)] {
            assert!(!safe_name(bad), "{bad}");
        }
    }

    #[test]
    fn managers_found_and_the_github_lines() {
        let all = mgrs();
        assert!(all.len() > 10 && all.iter().any(|m| m.name == "r"));
        let f = found();
        assert!(f.iter().all(|m| on_path(m.bin)));
        assert_eq!(
            f.len(),
            all.iter().filter(|m| on_path(m.bin)).count(),
            "every manager on PATH, and only those"
        );
        assert_eq!(github_mgr("git").what, "git clones behind their remote");
        assert_eq!(github_mgr("github").what, "packages installed from GitHub");
        assert!(check(&["no-such-manager".into()]).is_empty());
    }

    fn mgr(
        name: &'static str,
        check: &'static [&'static str],
        apply: &'static [&'static str],
        root: bool,
        heavy: bool,
    ) -> Mgr {
        Mgr {
            name,
            bin: "sh",
            what: "test",
            check,
            parse: p_tabs,
            apply,
            root,
            heavy,
        }
    }

    fn found_of(m: Mgr, out: Option<Out>, n: usize) -> Found {
        let items = (0..n).map(|i| it(&format!("p{i}"), "1", "2")).collect();
        Found { mgr: m, out, items }
    }

    #[test]
    fn the_report_says_each_state() {
        let ok = || Some(Out::default());
        let fs = vec![
            found_of(mgr("a", &[], &[], false, false), None, 0),
            found_of(
                mgr("b", &[], &[], true, false),
                Some(Out {
                    timed_out: true,
                    ..Default::default()
                }),
                0,
            ),
            found_of(mgr("c", &[], &[], false, true), ok(), 14),
            found_of(
                mgr("d", &[], &[], false, false),
                Some(Out {
                    status: 1,
                    stderr: "x\n  it broke \n".into(),
                    ..Default::default()
                }),
                0,
            ),
            // npm and dnf say "something is outdated" with a failing status
            found_of(
                mgr("npm", &[], &[], false, false),
                Some(Out {
                    status: 1,
                    ..Default::default()
                }),
                0,
            ),
            found_of(
                mgr("dnf", &[], &[], false, false),
                Some(Out {
                    status: 100,
                    ..Default::default()
                }),
                0,
            ),
            found_of(mgr("e", &[], &[], false, false), ok(), 0),
            found_of(
                mgr("f", &[], &[], false, false),
                Some(Out {
                    status: 1,
                    ..Default::default()
                }),
                2,
            ),
        ];
        let (txt, js) = report(&fs);
        let state = |i: usize| js["managers"][i]["state"].as_str().unwrap().to_string();
        assert_eq!(state(0), "cannot list updates; --apply updates everything");
        assert_eq!(state(1), "check timed out");
        assert_eq!(state(2), "14 outdated");
        assert_eq!(state(3), "check failed: it broke");
        assert_eq!(state(4), "up to date");
        assert_eq!(state(5), "up to date");
        assert_eq!(state(6), "up to date");
        assert_eq!(state(7), "2 outdated");
        assert_eq!(js["total"], 16);
        assert_eq!(js["managers"][1]["root"], true);
        assert!(txt.contains("[needs root]") && txt.contains("[only when named]"));
        assert!(txt.contains("p11") && !txt.contains("p12 ") && txt.contains("... and 2 more\n"));
        assert!(txt.contains("p0") && txt.contains("1 → 2"));
        assert!(
            txt.ends_with("\n16 updates found across 8 package managers.\n"),
            "{txt}"
        );
        assert!(!txt.contains('\x1b'));
        // twelve exactly: no "more" line; an item with no versions: no arrow
        let (t12, _) = report(&[found_of(mgr("g", &[], &[], false, false), ok(), 12)]);
        assert!(!t12.contains("more"));
        let mut bare = found_of(mgr("h", &[], &[], false, false), ok(), 0);
        bare.items.push(it("lonely", "", ""));
        assert!(!report(&[bare]).0.contains('→'));
        // in colour
        let (ct, _) = report_c(&fs, true);
        assert!(
            ct.contains("\x1b[1;38;2;224;83;58m14 outdated\x1b[0m"),
            "{ct}"
        );
        assert!(ct.contains("\x1b[38;2;126;198;124mup to date\x1b[0m"));
        assert!(ct.contains("\x1b[2mcheck timed out\x1b[0m"));
    }

    #[cfg(unix)]
    #[test]
    fn checks_run_and_updates_apply_where_asked() {
        let fs = run_checks(vec![
            mgr(
                "one",
                &["sh", "-c", "printf 'x\\t1\\t2\\n'"],
                &["true"],
                false,
                false,
            ),
            mgr("none", &[], &["true"], false, false),
            mgr("gone", &["/no/such/program"], &["true"], false, false),
        ]);
        assert_eq!(fs[0].items, vec![it("x", "1", "2")]);
        assert!(fs[1].out.is_none());
        let gone = fs[2].out.as_ref().unwrap();
        assert_eq!(gone.status, -1);
        assert!(!gone.stderr.is_empty());

        let home = std::env::temp_dir().join(format!("pacwiz-up-{}", crate::lab::now_id()));
        let applied = |home: &Path| -> Value {
            let d = home.join("up");
            let stamp = std::fs::read_to_string(d.join("last")).unwrap();
            assert!(d.join(format!("{stamp}-before.json")).exists());
            serde_json::from_str(
                &std::fs::read_to_string(d.join(format!("{stamp}-applied.json"))).unwrap(),
            )
            .unwrap()
        };
        let ok = || Some(Out::default());
        // one that works, one up to date (skipped), one that fails
        let r = apply_found(
            &home,
            &[],
            vec![
                found_of(mgr("good", &[], &["true"], false, false), ok(), 1),
                found_of(mgr("same", &[], &["false"], false, false), ok(), 0),
                found_of(mgr("bad", &[], &["false"], false, false), ok(), 1),
            ],
        );
        assert_eq!(r, Ok(false));
        assert_eq!(
            applied(&home),
            json!([{"manager": "good", "ok": true}, {"manager": "bad", "ok": false}])
        );
        // a manager that cannot list updates is updated anyway; heavy ones only when named;
        // root ones are printed, never run (nobody to say yes)
        let r = apply_found(
            &home,
            &["big".into()],
            vec![
                found_of(mgr("all", &[], &["true"], false, false), None, 0),
                found_of(mgr("big", &[], &["true"], false, true), ok(), 1),
                found_of(mgr("huge", &[], &["false"], false, true), ok(), 1),
                found_of(mgr("rooty", &[], &["false"], true, false), ok(), 1),
            ],
        );
        assert_eq!(r, Ok(true));
        assert_eq!(
            applied(&home),
            json!([{"manager": "all", "ok": true}, {"manager": "big", "ok": true}])
        );
        assert_eq!(days_since(&home), Some(0));
        let three_days = std::time::SystemTime::now() - Duration::from_secs(3 * 86_400 + 60);
        std::fs::File::options()
            .write(true)
            .open(home.join("up").join("last"))
            .unwrap()
            .set_modified(three_days)
            .unwrap();
        assert_eq!(days_since(&home), Some(3));
        let _ = std::fs::remove_dir_all(&home);
        assert_eq!(days_since(&home), None);
    }
}
