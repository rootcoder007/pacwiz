//! Lab: a throwaway R library plus one fresh R process per call, with a record of every step.

use serde_json::{json, Value};
use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const CUT: usize = 20_000;

pub struct Lab {
    pub dir: PathBuf,
    pub lib: PathBuf,
    pub allow_install: bool,
    pub timeout: Duration,
    /// show install progress on stderr
    pub live: bool,
    /// may ask the user (e.g. to install a missing system library)
    pub interactive: bool,
    /// run in the user's own setup (their R libraries and settings, their Python, the current
    /// folder) and install where packages usually live, instead of the throwaway lab
    pub here: bool,
    /// the model may apply updates (pacwiz up --apply) with the update tool
    pub allow_update: bool,
    /// network for code the model writes (installs always have it)
    pub allow_net: bool,
    pub step: u32,
    /// outside material in this session looked like orders to the model (guard.rs): from then on
    /// approvals ask the user for every flagged step
    pub tainted: std::sync::atomic::AtomicBool,
}

#[derive(Debug, Default)]
pub struct Out {
    pub status: i32,
    pub stdout: String,
    pub stderr: String,
    pub secs: f64,
    pub timed_out: bool,
}

impl Out {
    pub fn ok(&self) -> bool {
        self.status == 0 && !self.timed_out
    }
    /// What the model sees: output, then errors, then a status line on failure.
    pub fn text(&self) -> String {
        let mut s = self.stdout.trim_end().to_string();
        if !self.stderr.trim().is_empty() {
            if !s.is_empty() {
                s.push('\n');
            }
            s.push_str("--- messages ---\n");
            s.push_str(self.stderr.trim_end());
        }
        if self.timed_out {
            s.push_str(&format!("\n[killed after {:.0} s time limit]", self.secs));
        } else if self.status != 0 {
            s.push_str(&format!("\n[exit status {}]", self.status));
        }
        if s.is_empty() {
            s = "(no output)".into();
        }
        s
    }
}

pub fn now_id() -> String {
    let t = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    // a counter too: subtasks and background agents start labs from several threads at once,
    // and the same microsecond in the same process must still give two names
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    format!(
        "{}-{:x}{:x}{n:x}",
        t.as_secs(),
        t.subsec_micros(),
        std::process::id()
    )
}

#[test]
fn ids_differ_across_threads() {
    let ids: Vec<String> = (0..8)
        .map(|_| std::thread::spawn(now_id))
        .collect::<Vec<_>>()
        .into_iter()
        .map(|h| h.join().unwrap())
        .chain((0..1000).map(|_| now_id()))
        .collect();
    let mut u = ids.clone();
    u.sort();
    u.dedup();
    assert_eq!(u.len(), ids.len());
}

/// Keep head and tail of long text, cut on char boundaries.
pub fn clip(s: &str, max: usize) -> String {
    if s.len() <= max {
        return s.to_string();
    }
    let mut a = max / 2;
    while !s.is_char_boundary(a) {
        a -= 1;
    }
    let mut b = s.len() - max / 2;
    while !s.is_char_boundary(b) {
        b += 1;
    }
    format!("{}\n[... {} bytes cut ...]\n{}", &s[..a], b - a, &s[b..])
}

/// R string literal. JSON string escapes are valid R escapes.
pub fn rq(s: &str) -> String {
    serde_json::to_string(s).unwrap()
}

pub fn rpath(p: &Path) -> String {
    rq(&p.to_string_lossy().replace('\\', "/"))
}

fn kill_tree(pid: u32) {
    // ponytail: process group kill on unix; on Windows only the R process dies, children may linger.
    #[cfg(unix)]
    let _ = Command::new("kill")
        .args(["-s", "KILL", "--", &format!("-{pid}")])
        .status();
    #[cfg(windows)]
    let _ = Command::new("taskkill")
        .args(["/F", "/T", "/PID", &pid.to_string()])
        .status();
}

/// Run a command with a wall-clock limit; stdout/stderr read on threads so pipes never block.
pub fn exec(cmd: &mut Command, limit: Duration) -> io::Result<Out> {
    exec_live(cmd, limit, None)
}

/// As exec, and echo stderr lines that pass `live` to our stderr as they arrive (progress).
pub fn exec_live(
    cmd: &mut Command,
    limit: Duration,
    live: Option<fn(&str) -> bool>,
) -> io::Result<Out> {
    // inside the sandbox when a model tool call is in progress (see sandbox.rs)
    let mut wrapped = crate::sandbox::wrap(cmd).map_err(io::Error::other)?;
    let cmd = &mut wrapped;
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    let t0 = Instant::now();
    let mut ch = cmd.spawn()?;
    let pid = ch.id();
    let mut so = ch.stdout.take().unwrap();
    let mut se = ch.stderr.take().unwrap();
    let ra = thread::spawn(move || {
        let mut b = Vec::new();
        let _ = so.read_to_end(&mut b);
        b
    });
    let rb = thread::spawn(move || {
        let mut b = Vec::new();
        match live {
            None => {
                let _ = se.read_to_end(&mut b);
            }
            Some(f) => {
                use std::io::BufRead;
                let mut r = io::BufReader::new(se);
                let mut line = Vec::new();
                while r
                    .read_until(b'\n', &mut line)
                    .map(|n| n > 0)
                    .unwrap_or(false)
                {
                    let l = String::from_utf8_lossy(&line);
                    if f(&l) {
                        eprint!("    | {}", crate::guard::term(&l));
                    }
                    b.extend_from_slice(&line);
                    line.clear();
                }
            }
        }
        b
    });
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(ch.wait());
    });
    // the child has a process group of its own, so Ctrl-C does not reach it: stop it here when
    // the time limit passes or the user pressed Ctrl-C (agent::STOP)
    let mut timed_out = false;
    let st = loop {
        match rx.recv_timeout(Duration::from_millis(200)) {
            Ok(r) => break r?,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                let stop = crate::tasks::stopped();
                if stop || t0.elapsed() >= limit {
                    timed_out = !stop;
                    kill_tree(pid);
                    break rx.recv().map_err(io::Error::other)??;
                }
            }
            Err(e) => return Err(io::Error::other(e)),
        }
    };
    let stdout = String::from_utf8_lossy(&ra.join().unwrap_or_default()).into_owned();
    let stderr = String::from_utf8_lossy(&rb.join().unwrap_or_default()).into_owned();
    Ok(Out {
        status: st.code().unwrap_or(-1),
        stdout: clip(&stdout, CUT),
        stderr: clip(&stderr, CUT),
        secs: t0.elapsed().as_secs_f64(),
        timed_out,
    })
}

/// Where pacwiz keeps labs, skills and records: $PACWIZ_HOME, else the platform data folder.
pub fn home() -> PathBuf {
    if let Some(h) = std::env::var_os("PACWIZ_HOME") {
        return PathBuf::from(h);
    }
    let h = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    if cfg!(windows) {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or(h)
            .join("pacwiz")
    } else if cfg!(target_os = "macos") {
        h.join("Library/Application Support/pacwiz")
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| h.join(".local/share"))
            .join("pacwiz")
    }
}

/// home(), made if it is not there and closed to other users (0700 on Unix): labs hold questions,
/// data and what the model said, and the sessions what was asked (CWE-276).
pub fn private_home() -> PathBuf {
    let h = home();
    close_to_others(&h);
    h
}

fn close_to_others(d: &Path) {
    let _ = fs::create_dir_all(d);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if fs::metadata(d).is_ok_and(|m| m.permissions().mode() & 0o077 != 0) {
            let _ = fs::set_permissions(d, fs::Permissions::from_mode(0o700));
        }
    }
}

pub fn rscript() -> String {
    std::env::var("PACWIZ_RSCRIPT").unwrap_or_else(|_| "Rscript".into())
}

pub fn cran() -> String {
    std::env::var("PACWIZ_CRAN").unwrap_or_else(|_| "https://cloud.r-project.org".into())
}

/// CRAN package names: letters, digits, dots; start with a letter; no trailing dot.
pub fn valid_pkg(p: &str) -> bool {
    let b = p.as_bytes();
    !b.is_empty()
        && b.len() <= 64
        && b[0].is_ascii_alphabetic()
        && b[b.len() - 1] != b'.'
        && b.iter().all(|c| c.is_ascii_alphanumeric() || *c == b'.')
}

/// GitHub / r-universe user names: letters, digits, hyphens.
pub fn valid_user(u: &str) -> bool {
    !u.is_empty() && u.len() <= 39 && u.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
}

/// R code that installs `pkgs` into the library `lib` (an R expression), with dependencies:
/// "pkg" from CRAN, "user/pkg" from that r-universe (then CRAN for its dependencies),
/// "github:owner/repo[/subdir][@ref]" from GitHub through the remotes package.
pub fn install_code(lib: &str, pkgs: &[String]) -> Result<String, String> {
    if pkgs.is_empty() {
        return Err("no packages given".into());
    }
    let (mut names, mut repos, mut gh) = (vec![], vec![], vec![]);
    for p in pkgs {
        if let Some(spec) = p.strip_prefix("github:") {
            if !valid_github(spec) {
                return Err(format!(
                    "not a GitHub spec (owner/repo[/subdir][@ref]): {p:?}"
                ));
            }
            gh.push(rq(spec));
            continue;
        }
        let (user, name) = match p.split_once('/') {
            Some((u, n)) => (Some(u), n),
            None => (None, p.as_str()),
        };
        if !valid_pkg(name) || user.is_some_and(|u| !valid_user(u)) {
            return Err(format!(
                "not a package name (use pkg, user/pkg or github:owner/repo): {p:?}"
            ));
        }
        if let Some(u) = user {
            let r = rq(&format!("https://{u}.r-universe.dev"));
            if !repos.contains(&r) {
                repos.push(r);
            }
        }
        names.push(rq(name));
    }
    repos.push(rq(&cran()));
    let mut code = format!(
        "lib <- {lib}\n# the user agent R itself sends, so package managers that serve binaries by R version (Posit) can\nif (is.null(getOption(\"HTTPUserAgent\")) || !grepl(\"^R/\", getOption(\"HTTPUserAgent\"))) options(HTTPUserAgent = sprintf(\"R/%s R (%s)\", getRversion(), paste(getRversion(), R.version[[\"platform\"]], R.version[[\"arch\"]], R.version[[\"os\"]])))\nrepos <- c({})\nnc <- max(1L, parallel::detectCores() - 1L)\nwant <- c({})\n# present is not enough: one older than CRAN's or r-universe's is installed again, newest\nip <- utils::installed.packages()\nip <- ip[!duplicated(ip[, \"Package\"]), , drop = FALSE]\nneed <- setdiff(want, rownames(ip))\nhave <- intersect(setdiff(want, need), rownames(ip))\nap <- if (length(have)) tryCatch(utils::available.packages(repos = repos), error = function(e) NULL)\nif (!is.null(ap)) for (p in intersect(have, rownames(ap))) {{\n  if (isTRUE(tryCatch(package_version(ip[p, \"Version\"]) < package_version(ap[p, \"Version\"]), error = function(e) FALSE))) {{\n    message(\"newer: \", p, \" \", ip[p, \"Version\"], \" -> \", ap[p, \"Version\"], \", installing it\")\n    need <- c(need, p)\n  }}\n}}\nif (length(need)) utils::install.packages(need, lib = lib, repos = repos, Ncpus = nc)\n",
        repos.join(", "),
        names.join(", ")
    );
    if !gh.is_empty() {
        code.push_str(&format!(
            "if (!requireNamespace(\"remotes\", quietly = TRUE)) utils::install.packages(\"remotes\", lib = lib, repos = repos)\n# on CI with no token of its own, remotes sends a bundled one GitHub rejects (401): ask anonymously\nif (!nzchar(Sys.getenv(\"GITHUB_PAT\")) && !nzchar(Sys.getenv(\"GITHUB_TOKEN\"))) Sys.unsetenv(\"CI\")\nfor (g in c({})) want <- c(want, remotes::install_github(g, lib = lib, repos = repos, upgrade = \"never\", dependencies = NA, Ncpus = nc))\n",
            gh.join(", ")
        ));
    }
    code.push_str("ok <- vapply(want, requireNamespace, NA, quietly = TRUE)\nprint(data.frame(package = want, installed = ok, version = vapply(want, function(p) if (requireNamespace(p, quietly = TRUE)) utils::packageDescription(p, fields = \"Version\") else NA_character_, \"\"), row.names = NULL))\nif (!all(ok)) quit(status = 1)\n");
    Ok(code)
}

/// "owner/repo", "owner/repo/subdir", optionally "@ref".
pub fn valid_github(spec: &str) -> bool {
    let (path, rf) = spec.split_once('@').unwrap_or((spec, "main"));
    let ok = |s: &str, extra: &[u8]| {
        !s.is_empty()
            && s.bytes()
                .all(|c| c.is_ascii_alphanumeric() || extra.contains(&c))
    };
    let parts: Vec<&str> = path.split('/').collect();
    parts.len() >= 2
        && valid_user(parts[0])
        && parts[1..]
            .iter()
            .all(|p| ok(p, b"._-") && !p.contains("..") && *p != ".")
        && ok(rf, b"._-/")
        && !rf.contains("..")
}

/// install.packages progress lines worth showing live.
pub fn progress(l: &str) -> bool {
    l.starts_with("* installing")
        || l.starts_with("* DONE")
        || l.starts_with("ERROR")
        || l.contains("fatal error:")
        || l.starts_with("Warning: installation of")
}

impl Lab {
    pub fn new(home: &Path, allow_install: bool) -> io::Result<Lab> {
        Lab::open(home.join("labs").join(now_id()), allow_install)
    }

    /// Open (or create) a lab folder; steps continue after the existing log.
    pub fn open(dir: PathBuf, allow_install: bool) -> io::Result<Lab> {
        let lib = dir.join("lib");
        fs::create_dir_all(&lib)?;
        let step = fs::read_to_string(dir.join("log.jsonl"))
            .map(|s| s.lines().count() as u32)
            .unwrap_or(0);
        let timeout = std::env::var("PACWIZ_TIMEOUT")
            .ok()
            .and_then(|s| s.parse().ok())
            .map(Duration::from_secs)
            .unwrap_or(Duration::from_secs(300));
        Ok(Lab {
            dir,
            lib,
            allow_install,
            timeout,
            live: std::env::var_os("PACWIZ_QUIET").is_none(),
            interactive: false,
            here: false,
            allow_update: false,
            allow_net: std::env::var("PACWIZ_NET").is_ok_and(|v| v == "1"),
            step,
            tainted: Default::default(),
        })
    }

    pub fn id(&self) -> String {
        self.dir
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    /// Run R code in a fresh process with the lab library first on the library path.
    pub fn run_r(&mut self, kind: &str, code: &str, input: &Value) -> Out {
        self.step += 1;
        let n = self.step;
        let code_f = self.dir.join(format!("{n:03}-{kind}.R"));
        let wrap_f = self.dir.join(format!("{n:03}-{kind}.run.R"));
        let pkgs_f = self.dir.join(format!("{n:03}-{kind}.pkgs"));
        let wrap = format!(
            "tryCatch(source({}, echo = FALSE, print.eval = TRUE, encoding = \"UTF-8\"),\n  finally = {{\n    p <- sort(loadedNamespaces())\n    v <- vapply(p, function(x) tryCatch(utils::packageDescription(x, fields = \"Version\"), error = function(e) \"?\"), \"\")\n    writeLines(c(paste(\"R\", format(getRversion()), sep = \"\\t\"), paste(p, v, sep = \"\\t\")), {})\n  }})\n",
            rpath(&code_f),
            rpath(&pkgs_f)
        );
        let out = match fs::write(&code_f, code).and_then(|_| fs::write(&wrap_f, wrap)) {
            Err(e) => Out {
                status: -1,
                stderr: format!("cannot write lab files: {e}"),
                ..Default::default()
            },
            Ok(_) => {
                let sep = if cfg!(windows) { ";" } else { ":" };
                let mut libs = self.lib.to_string_lossy().into_owned();
                if let Ok(old) = std::env::var("R_LIBS") {
                    if !old.is_empty() {
                        libs = format!("{libs}{sep}{old}");
                    }
                }
                let mut cmd = Command::new(rscript());
                if self.here {
                    // your own R: your libraries and start-up files, in the folder you are in
                    let cwd = std::env::current_dir().unwrap_or_else(|_| self.dir.clone());
                    cmd.arg(&wrap_f).current_dir(cwd).env_remove("R_TESTS");
                } else {
                    cmd.arg("--vanilla")
                        .arg(&wrap_f)
                        .current_dir(&self.dir)
                        .env("R_LIBS", libs)
                        .env_remove("R_TESTS");
                }
                let live = (self.live && kind == "install").then_some(progress as fn(&str) -> bool);
                exec_live(&mut cmd, self.timeout, live).unwrap_or_else(|e| Out {
                    status: -1,
                    stderr: format!(
                        "cannot start {}: {e} (install R, or set PACWIZ_RSCRIPT)",
                        rscript()
                    ),
                    ..Default::default()
                })
            }
        };
        let pkgs: Vec<String> = fs::read_to_string(&pkgs_f)
            .map(|s| s.lines().map(|l| l.replace('\t', " ")).collect())
            .unwrap_or_default();
        self.log(json!({
            "step": n, "tool": kind, "input": input, "status": out.status,
            "timed_out": out.timed_out, "secs": (out.secs * 1000.0).round() / 1000.0,
            "stdout": out.stdout, "stderr": out.stderr, "pkgs": pkgs,
        }));
        out
    }

    /// Install packages into the lab library (see install_code). On a build failure caused by a
    /// missing system library, offers to install it (interactive only) and retries once.
    pub fn install(&mut self, pkgs: &[String]) -> Out {
        let code = match install_code(&rpath(&self.lib), pkgs) {
            Ok(c) => c,
            Err(m) => {
                return Out {
                    status: 2,
                    stderr: m,
                    ..Default::default()
                }
            }
        };
        let mut out = self.run_r("install", &code, &json!({ "pkgs": pkgs }));
        if !out.ok() {
            let log = format!("{}\n{}", out.stdout, out.stderr);
            if self.interactive && crate::sys::offer(&log) {
                out = self.run_r("install", &code, &json!({ "pkgs": pkgs, "retry": true }));
            } else {
                let h = crate::sys::hints(&log);
                if !h.is_empty() {
                    out.stderr.push_str(&format!("\n{h}"));
                }
            }
        }
        out
    }

    /// The next step number (steps count across every language in the lab).
    pub fn next_step(&mut self) -> u32 {
        self.step += 1;
        self.step
    }

    /// Append one step to the lab record.
    pub fn record(&self, n: u32, kind: &str, input: &Value, out: &Out, pkgs: Vec<String>) {
        self.log(json!({
            "step": n, "tool": kind, "input": input, "status": out.status,
            "timed_out": out.timed_out, "secs": (out.secs * 1000.0).round() / 1000.0,
            "stdout": out.stdout, "stderr": out.stderr, "pkgs": pkgs,
        }));
    }

    fn log(&self, rec: Value) {
        if let Ok(mut f) = OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.dir.join("log.jsonl"))
        {
            let _ = writeln!(f, "{rec}");
        }
    }
}

/// Re-run every install and run step of a recorded lab in a new lab; report which outputs changed.
pub fn replay(home: &Path, src: &Path) -> io::Result<(String, bool)> {
    let log = fs::read_to_string(src.join("log.jsonl"))?;
    let mut lab = Lab::new(home, true)?;
    let mut rep = format!("replay of {} in lab {}\n", src.display(), lab.id());
    let mut same = true;
    for line in log.lines() {
        let r: Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(_) => continue,
        };
        let step = r["step"].as_u64().unwrap_or(0);
        let out = match r["tool"].as_str() {
            Some("install") => {
                let p: Vec<String> = r["input"]["pkgs"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(|x| x.as_str().map(String::from))
                            .collect()
                    })
                    .unwrap_or_default();
                crate::poly::install(&mut lab, &p)
            }
            Some("run") => crate::poly::run(
                &mut lab,
                r["input"]["lang"].as_str().unwrap_or("r"),
                r["input"]["code"].as_str().unwrap_or(""),
            ),
            _ => continue,
        };
        let was = r["stdout"].as_str().unwrap_or("");
        // installs print timings and download sizes: compare whether they worked; runs: the output too
        let worked = out.ok() == (r["status"] == 0);
        let eq = if r["tool"] == "install" {
            worked
        } else {
            worked && out.stdout == was
        };
        same &= eq;
        rep.push_str(&format!(
            "step {step} {}: {} ({:.1} s)\n",
            r["tool"].as_str().unwrap_or("?"),
            if eq { "same" } else { "DIFFERENT" },
            out.secs
        ));
        if !eq {
            rep.push_str(&format!(
                "  before: {}\n  now:    {}\n",
                clip(was.trim(), 400),
                clip(out.stdout.trim(), 400)
            ));
        }
    }
    Ok((rep, same))
}

/// Cells a spreadsheet would run as a formula (CSV injection), in the CSV and TSV files under `dir`
/// changed since `since`: text starting with = + - @ (not a plain number), a tab or a carriage
/// return. Opened in Excel or LibreOffice, `=HYPERLINK(...)` or `=cmd|...` acts. Each finding is
/// "file: cell"; at most a few per file, and large files are read only in part.
pub fn formula_cells(dir: &Path, since: std::time::SystemTime) -> Vec<String> {
    fn risky(c: &str) -> bool {
        let c = c.trim_matches('"');
        let Some(f) = c.chars().next() else {
            return false;
        };
        match f {
            '=' | '@' | '\t' | '\r' => c.len() > 1,
            '+' | '-' => c.len() > 1 && c.trim().parse::<f64>().is_err(),
            _ => false,
        }
    }
    let mut out = vec![];
    let mut stack = vec![(dir.to_path_buf(), 0)];
    while let Some((d, depth)) = stack.pop() {
        let Ok(rd) = fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            let Ok(m) = e.metadata() else { continue };
            if m.is_dir() {
                if depth < 3 && !p.ends_with("node_modules") && !p.ends_with("lib") {
                    stack.push((p, depth + 1));
                }
                continue;
            }
            let ext = p
                .extension()
                .and_then(|x| x.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if !matches!(ext.as_str(), "csv" | "tsv") || m.modified().map_or(true, |t| t < since) {
                continue;
            }
            let Ok(f) = fs::File::open(&p) else { continue };
            let sep = if ext == "tsv" { '\t' } else { ',' };
            let mut found = vec![];
            for line in std::io::BufRead::lines(std::io::BufReader::new(f.take(20 << 20)))
                .map_while(Result::ok)
                .take(100_000)
            {
                for cell in line.split(sep) {
                    if risky(cell) && found.len() < 3 {
                        found.push(cell.chars().take(60).collect::<String>());
                    }
                }
                if found.len() >= 3 {
                    break;
                }
            }
            if !found.is_empty() {
                // the same on every system: what the model reads should not change with it
                let name = p
                    .strip_prefix(dir)
                    .unwrap_or(&p)
                    .display()
                    .to_string()
                    .replace('\\', "/");
                out.push(format!("{name}: {}", found.join(" | ")));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clip_keeps_ends_and_char_boundaries() {
        let s = "é".repeat(100);
        let c = clip(&s, 51);
        assert!(c.starts_with('é') && c.ends_with('é') && c.contains("bytes cut"));
        assert_eq!(clip("short", 10), "short");
    }

    #[test]
    fn pkg_names() {
        for ok in ["fixest", "data.table", "R6", "a"] {
            assert!(valid_pkg(ok), "{ok}");
        }
        for bad in ["", "1abc", "abc.", "a b", "x;system('rm')", "a\"b", "ä"] {
            assert!(!valid_pkg(bad), "{bad}");
        }
    }

    #[test]
    fn install_rejects_bad_names_before_running_r() {
        let home = std::env::temp_dir().join(format!("pacwiz-test-inst-{}", now_id()));
        let mut lab = Lab::new(&home, true).unwrap();
        for bad in ["a/b/c", "bad user/pkg", "user/1pkg", "x\";q()"] {
            let o = lab.install(&[bad.to_string()]);
            assert_eq!(o.status, 2, "{bad}");
        }
        assert!(lab.install(&[]).stderr.contains("no packages"));
        assert!(!lab.dir.join("log.jsonl").exists());
        let _ = fs::remove_dir_all(home);
    }

    #[test]
    fn github_specs_and_header_hints() {
        for ok in [
            "oyvble/euroformix",
            "a-b/c.d/sub/dir",
            "o/r@v1.2",
            "o/r@feature/x",
        ] {
            assert!(valid_github(ok), "{ok}");
        }
        for bad in [
            "o",
            "o/",
            "o/r@",
            "o/../x",
            "o/r@a..b",
            "o/r;rm",
            "bad user/r",
            "o/r@x y",
            "2/2..",
            "o/..r",
        ] {
            assert!(!valid_github(bad), "{bad}");
        }
        assert!(progress("* installing *source* package 'fs' ...") && !progress("gcc -O2 x.c"));
    }

    #[test]
    fn r_literal_escapes() {
        assert_eq!(rq("a\"b\\c\n"), "\"a\\\"b\\\\c\\n\"");
    }

    #[cfg(unix)]
    #[test]
    fn exec_timeout_kills() {
        let mut c = Command::new("sh");
        c.args(["-c", "sleep 30 & sleep 30"]);
        let o = exec(&mut c, Duration::from_millis(300)).unwrap();
        assert!(o.timed_out && o.secs < 5.0, "{o:?}");
    }

    fn have_r() -> bool {
        Command::new(rscript()).arg("--version").output().is_ok()
    }

    fn tmp_home(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("pacwiz-test-{tag}-{}", now_id()));
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn r_run_ok_error_and_record() {
        if !have_r() {
            eprintln!("skip: no Rscript");
            return;
        }
        let home = tmp_home("run");
        let mut lab = Lab::new(&home, false).unwrap();
        let o = lab.run_r(
            "run",
            "x <- 1 + 1\nx\nwarning('careful')",
            &json!({"code": "x"}),
        );
        assert!(o.ok(), "{o:?}");
        assert!(o.stdout.contains("[1] 2"));
        assert!(o.stderr.contains("careful"));
        let e = lab.run_r("run", "stop('boom')", &json!({}));
        assert!(!e.ok() && e.stderr.contains("boom"));
        let log = fs::read_to_string(lab.dir.join("log.jsonl")).unwrap();
        assert_eq!(log.lines().count(), 2);
        let first: Value = serde_json::from_str(log.lines().next().unwrap()).unwrap();
        assert!(first["pkgs"][0].as_str().unwrap().starts_with("R "));
        // reopening continues the step count
        let lab2 = Lab::open(lab.dir.clone(), false).unwrap();
        assert_eq!(lab2.step, 2);
        let _ = fs::remove_dir_all(home);
    }

    #[test]
    fn r_timeout_and_replay() {
        if !have_r() {
            return;
        }
        let home = tmp_home("replay");
        let mut lab = Lab::new(&home, false).unwrap();
        lab.timeout = Duration::from_secs(2);
        let o = lab.run_r("run", "Sys.sleep(20)", &json!({"code": "Sys.sleep(20)"}));
        assert!(o.timed_out && o.secs < 10.0);
        let mut lab = Lab::new(&home, false).unwrap();
        lab.run_r(
            "run",
            "set.seed(1); round(mean(rnorm(100)), 6)",
            &json!({"code": "set.seed(1); round(mean(rnorm(100)), 6)"}),
        );
        let (rep, same) = replay(&home, &lab.dir).unwrap();
        assert!(same, "{rep}");
        let _ = fs::remove_dir_all(home);
    }

    #[test]
    fn what_the_model_reads_of_a_run() {
        let o = |stdout: &str, stderr: &str, status: i32, timed_out: bool| Out {
            status,
            stdout: stdout.into(),
            stderr: stderr.into(),
            secs: 3.2,
            timed_out,
        };
        assert_eq!(o("a\n", "", 0, false).text(), "a");
        assert_eq!(o("", "E\n", 0, false).text(), "--- messages ---\nE");
        assert_eq!(o("a", "E", 0, false).text(), "a\n--- messages ---\nE");
        assert_eq!(
            o("a", " \n", 0, false).text(),
            "a",
            "blank messages are none"
        );
        assert_eq!(o("a", "", 1, false).text(), "a\n[exit status 1]");
        assert_eq!(
            o("a", "", 0, true).text(),
            "a\n[killed after 3 s time limit]"
        );
        assert_eq!(o("", "", 0, false).text(), "(no output)");
        assert!(o("", "", 0, false).ok() && !o("", "", 1, false).ok() && !o("", "", 0, true).ok());
    }

    #[test]
    fn clip_cuts_the_middle_exactly() {
        assert_eq!(clip("abcdefghij", 4), "ab\n[... 6 bytes cut ...]\nij");
        // two-byte characters: both cuts move outwards to a character boundary
        assert_eq!(clip("ééééé", 6), "é\n[... 6 bytes cut ...]\né");
    }

    #[test]
    fn paths_names_and_places() {
        assert_eq!(rpath(Path::new("C:\\a\\b")), "\"C:/a/b\"");
        match std::env::var_os("PACWIZ_HOME") {
            Some(h) => assert_eq!(home(), PathBuf::from(h)),
            None => assert!(
                home().ends_with("pacwiz") && home().is_absolute(),
                "{:?}",
                home()
            ),
        }
        assert_eq!(
            rscript(),
            std::env::var("PACWIZ_RSCRIPT").unwrap_or("Rscript".into())
        );
        assert_eq!(
            cran(),
            std::env::var("PACWIZ_CRAN").unwrap_or("https://cloud.r-project.org".into())
        );
        let l = Lab::open(tmp_home("id").join("lab-7"), false).unwrap();
        assert_eq!(l.id(), "lab-7");
        for line in [
            "* installing *source* package 'x'",
            "* DONE (x)",
            "ERROR: compilation failed",
            "x.c:1: fatal error: y.h",
            "Warning: installation of package 'x' had non-zero exit status",
        ] {
            assert!(progress(line), "{line}");
        }
        assert!(!progress("installing") && !progress("  * DONE"));
    }

    #[test]
    fn install_code_by_source() {
        assert!(install_code("lib", &["github:not a spec".into()]).is_err());
        assert!(install_code("lib", &["bad user/pkg".into()]).is_err());
        let cran_only = install_code("lib", &["fixest".into()]).unwrap();
        assert!(cran_only.contains("want <- c(\"fixest\")") && !cran_only.contains("remotes"));
        let both = install_code("lib", &["u/pkg".into(), "github:o/r@v1".into()]).unwrap();
        assert!(both.contains("\"https://u.r-universe.dev\""), "{both}");
        assert!(both.contains("for (g in c(\"o/r@v1\"))") && both.contains("install_github"));
    }

    #[test]
    fn steps_are_numbered_and_recorded() {
        let mut l = Lab::open(tmp_home("rec").join("lab"), false).unwrap();
        assert_eq!((l.next_step(), l.next_step()), (1, 2));
        let out = Out {
            status: 0,
            stdout: "42".into(),
            stderr: String::new(),
            secs: 1.23456,
            timed_out: false,
        };
        l.record(
            2,
            "run",
            &json!({"code": "6*7"}),
            &out,
            vec!["R 4.5".into()],
        );
        let r: Value =
            serde_json::from_str(fs::read_to_string(l.dir.join("log.jsonl")).unwrap().trim())
                .unwrap();
        assert_eq!(r["step"], 2);
        assert_eq!(r["tool"], "run");
        assert_eq!(r["stdout"], "42");
        assert_eq!(r["secs"], 1.235);
        assert_eq!(r["pkgs"][0], "R 4.5");
        // a lab whose folder is gone says so instead of running
        let gone = l.dir.clone();
        fs::remove_dir_all(&gone).unwrap();
        let o = l.run_r("run", "1", &json!({}));
        assert_eq!(o.status, -1);
        assert!(o.stderr.starts_with("cannot write lab files"), "{o:?}");
    }

    #[test]
    fn replay_says_which_steps_changed() {
        if !have_r() {
            return;
        }
        let home = tmp_home("replay2");
        let src = home.join("old");
        fs::create_dir_all(&src).unwrap();
        let rec = |step: u32, tool: &str, input: Value, status: i32, stdout: &str| {
            json!({"step": step, "tool": tool, "input": input, "status": status, "stdout": stdout})
                .to_string()
        };
        let log = [
            rec(1, "install", json!({"pkgs": ["1bad"]}), 2, ""),
            "not json".to_string(),
            rec(2, "find", json!({}), 0, ""),
            rec(3, "run", json!({"code": "cat(1)"}), 0, "1"),
            rec(4, "run", json!({"code": "cat(2)"}), 0, "3"),
            rec(5, "run", json!({"code": "stop('x')"}), 0, ""),
        ]
        .join("\n");
        fs::write(src.join("log.jsonl"), log).unwrap();
        let (rep, same) = replay(&home, &src).unwrap();
        assert!(!same, "{rep}");
        assert!(rep.contains("step 1 install: same"), "{rep}");
        assert!(!rep.contains("step 2"), "{rep}");
        assert!(rep.contains("step 3 run: same"), "{rep}");
        assert!(
            rep.contains("step 4 run: DIFFERENT") && rep.contains("  before: 3\n  now:    2"),
            "{rep}"
        );
        assert!(
            rep.contains("step 5 run: DIFFERENT"),
            "a step that worked and now fails: {rep}"
        );
        fs::write(
            src.join("log.jsonl"),
            rec(1, "run", json!({"code": "cat(1)"}), 0, "1"),
        )
        .unwrap();
        assert!(replay(&home, &src).unwrap().1);
        let _ = fs::remove_dir_all(home);
    }

    #[test]
    fn formula_cells_are_found_where_a_spreadsheet_would_run_them() {
        let d = tmp_home("cells");
        let before = std::time::SystemTime::now() - Duration::from_secs(5);
        fs::write(
            d.join("a.csv"),
            "x,y\n=1+1,2\n-3,+4\n-x,@\n\"=HYPERLINK()\",=\n",
        )
        .unwrap();
        fs::write(d.join("b.tsv"), "a\t+cmd\n").unwrap();
        fs::write(d.join("c.txt"), "=1\n").unwrap();
        fs::create_dir_all(d.join("lib")).unwrap();
        fs::write(d.join("lib").join("x.csv"), "=1\n").unwrap();
        fs::create_dir_all(d.join("1/2/3")).unwrap();
        fs::write(d.join("1/2/3/deep.csv"), "=1\n").unwrap();
        fs::create_dir_all(d.join("1/2/3/4")).unwrap();
        fs::write(d.join("1/2/3/4/deeper.csv"), "=1\n").unwrap();
        fs::write(d.join("many.csv"), "=a,=b,=c,=d\n").unwrap();
        let mut f = formula_cells(&d, before);
        f.sort();
        assert_eq!(
            f,
            [
                "1/2/3/deep.csv: =1",
                "a.csv: =1+1 | -x | \"=HYPERLINK()\"",
                "b.tsv: +cmd",
                "many.csv: =a | =b | =c",
            ]
        );
        let later = std::time::SystemTime::now() + Duration::from_secs(60);
        assert!(
            formula_cells(&d, later).is_empty(),
            "only files changed since"
        );
        let _ = fs::remove_dir_all(d);
    }

    #[cfg(unix)]
    #[test]
    fn the_home_folder_is_closed_to_others() {
        use std::os::unix::fs::PermissionsExt;
        let d = tmp_home("priv");
        fs::set_permissions(&d, fs::Permissions::from_mode(0o755)).unwrap();
        close_to_others(&d);
        assert_eq!(
            fs::metadata(&d).unwrap().permissions().mode() & 0o777,
            0o700
        );
        let new = d.join("new");
        close_to_others(&new);
        assert_eq!(
            fs::metadata(&new).unwrap().permissions().mode() & 0o777,
            0o700
        );
        let _ = fs::remove_dir_all(d);
    }
}
