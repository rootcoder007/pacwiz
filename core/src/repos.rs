//! Copies of one repository scattered over the disk: a clone in ~/work/pacwiz, a second clone an
//! agent made in ~/work/pw3382, a worktree, a copied folder. This finds them, groups them by their
//! first commit (so renamed folders, plain copies and changed remote URLs still group together),
//! names the main copy, and says which copies are behind the remote, which hold commits nobody
//! pushed, which have uncommitted changes and which are safe to put away. No AI: only git.

use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

/// One copy of a repository, as git describes it.
#[derive(Clone, Debug)]
pub struct Copy {
    pub path: PathBuf,
    /// the remote's address without scheme, user and .git, e.g. github.com/owner/repo
    pub remote: Option<String>,
    /// the first commit: what all copies of one project share
    pub root: String,
    pub branch: String,
    pub head: String,
    /// seconds since 1970 of the checked-out commit
    pub when: i64,
    /// changed or untracked files (the sum of what `changes` splits up)
    pub dirty: usize,
    pub changes: Changes,
    pub stashes: usize,
    /// commits on the checked-out branch that no remote branch has
    pub unpushed: usize,
    /// the same over every local branch (what decides whether a copy is safe to put away)
    pub unpushed_all: usize,
    /// the remote's default branch, e.g. origin/main, and how far the local one is behind and ahead
    pub default: Option<String>,
    pub behind: usize,
    pub ahead: usize,
    /// true when this is a `git worktree` of another copy
    pub worktree: bool,
}

/// What a copy is, compared with the rest of its group.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    /// clean, nothing unpushed, and its commit is on the remote or in the main copy
    Spare,
    Unpushed,
    Dirty,
    Behind,
    Current,
    NoRemote,
}

/// The hooks folder for git that must run none: hooks in .git/hooks run on status (the index
/// written: post-index-change), fetch (reference-transaction) and merge (post-merge), and a copy
/// may be someone else's or one model code wrote. /dev/null holds no files; Git for Windows
/// reads /dev/null/x as C:\dev\null\x, which any user may make, so there a folder in pacwiz's
/// own (never made) instead.
pub fn no_hooks() -> String {
    if cfg!(windows) {
        format!(
            "core.hooksPath={}",
            crate::lab::home().join("no-hooks").display()
        )
    } else {
        "core.hooksPath=/dev/null".into()
    }
}
/// Run git in a folder that may hold someone else's repository: a repository's own config must
/// not run commands, so the filesystem monitor (core.fsmonitor runs a program on `git status`),
/// hooks and the ext:: transport (a remote URL that is a shell command) are off, and git never
/// prompts.
fn git(dir: &Path, args: &[&str]) -> Option<String> {
    git_in(dir, args, true)
}
/// As git(); `hooks` false keeps the repository's own hooks folder, for asking where it is.
fn git_in(dir: &Path, args: &[&str], no_hook: bool) -> Option<String> {
    let mut c = Command::new("git");
    c.args([
        "-c",
        "core.fsmonitor=false",
        "-c",
        "protocol.ext.allow=never",
    ]);
    if no_hook {
        c.arg("-c").arg(no_hooks());
    }
    c.arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_OPTIONAL_LOCKS", "0");
    // through lab::exec: inside the sandbox when a tool call asked for it
    let o = crate::lab::exec(&mut c, std::time::Duration::from_secs(60)).ok()?;
    (o.status == 0 && !o.timed_out).then(|| o.stdout.trim().to_string())
}

/// The key in a repository's own config (or one it includes) that makes git run a program when
/// it reads, checks or fetches that repository: a filter on `git status`, a hook, a pager, an
/// ssh or upload-pack command, a gpg program for signed commits in `git log`, a credential
/// helper. Such a copy is not read: it may be someone else's, or one model code wrote. Both the
/// repository's config and its worktree's (config.worktree) count.
pub fn runs_commands(dir: &Path) -> Option<String> {
    let o = Command::new("git")
        .args(["-C"])
        .arg(dir)
        .args(["config", "--list", "--show-scope", "--no-includes", "-z"])
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()
        .ok()?;
    // -z: scope NUL key [LF value] NUL, for each entry
    let out = String::from_utf8_lossy(&o.stdout).into_owned();
    let mut it = out.split('\0');
    while let (Some(scope), Some(kv)) = (it.next(), it.next()) {
        let (k, v) = kv.split_once('\n').unwrap_or((kv, ""));
        let k = k.to_lowercase();
        if matches!(scope, "local" | "worktree") && risky(&k, v) {
            return Some(k);
        }
    }
    None
}
/// risky_key, and keys that run a program only for some values: `submodule.x.update = !cmd`.
fn risky(k: &str, v: &str) -> bool {
    risky_key(k)
        || (k.starts_with("submodule.") && k.ends_with(".update") && v.trim().starts_with('!'))
}

fn risky_key(k: &str) -> bool {
    const EXACT: &[&str] = &[
        "core.fsmonitor",
        "core.hookspath",
        "core.sshcommand",
        "core.gitproxy",
        "core.pager",
        "core.editor",
        "core.askpass",
        "core.alternaterefscommand",
        "gpg.program",
        "sequence.editor",
        "diff.external",
        "credential.helper",
        "include.path",
        "uploadpack.packobjectshook",
        "gpg.ssh.defaultkeycommand",
        "interactive.difffilter",
    ];
    let last = k.rsplit('.').next().unwrap_or("");
    EXACT.contains(&k)
        || k.starts_with("includeif.")
        || k.starts_with("pager.")
        || (k.starts_with("filter.") && matches!(last, "clean" | "smudge" | "process"))
        || (k.starts_with("gpg.") && last == "program")
        || (k.starts_with("diff.") && matches!(last, "command" | "textconv"))
        || (k.starts_with("merge.") && last == "driver")
        || ((k.starts_with("difftool.") || k.starts_with("mergetool.")) && last == "cmd")
        || (k.starts_with("credential.") && last == "helper")
        || (k.starts_with("remote.") && matches!(last, "uploadpack" | "receivepack" | "vcs"))
        || k.starts_with("alias.")
}

fn count(dir: &Path, args: &[&str]) -> usize {
    git(dir, args).and_then(|s| s.parse().ok()).unwrap_or(0)
}

/// `git@github.com:Owner/Repo.git`, `https://user@github.com/Owner/Repo/` -> `github.com/Owner/Repo`.
pub fn norm_remote(url: &str) -> String {
    let mut u = url.trim();
    for p in ["https://", "http://", "ssh://", "git://", "git+ssh://"] {
        if let Some(r) = u.strip_prefix(p) {
            u = r;
        }
    }
    if let Some(i) = u.find('@') {
        if !u[..i].contains('/') {
            u = &u[i + 1..];
        }
    }
    let u = u.trim_end_matches('/').trim_end_matches(".git");
    // scp form host:path, but not a Windows drive or a port
    let u = match u.split_once(':') {
        Some((h, p)) if h.contains('.') && !p.starts_with(|c: char| c.is_ascii_digit()) => {
            format!("{h}/{p}")
        }
        _ => u.to_string(),
    };
    match u.split_once('/') {
        Some((h, p)) => format!("{}/{p}", h.to_lowercase()),
        None => u.to_lowercase(),
    }
}

/// What `git status` sees, by kind. `slow`: status took longer than its limit, so the copy is
/// treated as changed without knowing how.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Changes {
    pub staged: usize,
    pub unstaged: usize,
    pub untracked: usize,
    pub conflicts: usize,
    pub slow: bool,
}

impl Changes {
    /// From `git status --porcelain` (XY path): X is the index, Y the working tree.
    pub fn parse(out: &str) -> Changes {
        let mut c = Changes::default();
        for l in out.lines().filter(|l| l.len() >= 2) {
            let (x, y) = (l.as_bytes()[0], l.as_bytes()[1]);
            if (x, y) == (b'?', b'?') {
                c.untracked += 1;
            } else if x == b'U' || y == b'U' || (x, y) == (b'A', b'A') || (x, y) == (b'D', b'D') {
                c.conflicts += 1;
            } else {
                c.staged += usize::from(x != b' ');
                c.unstaged += usize::from(y != b' ');
            }
        }
        c
    }

    /// Files with any change (a file both staged and changed again counts once).
    pub fn files(out: &str) -> usize {
        out.lines().filter(|l| !l.trim().is_empty()).count()
    }

    /// "2 staged, 1 changed, 4 untracked", the parts that are not zero.
    pub fn describe(&self) -> String {
        let mut p: Vec<String> = [
            (self.conflicts, "in conflict"),
            (self.staged, "staged"),
            (self.unstaged, "changed"),
            (self.untracked, "untracked"),
        ]
        .iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, w)| format!("{n} {w}"))
        .collect();
        if self.slow {
            p.push("untracked files not counted (the disk was slow; run again)".into());
        }
        p.join(", ")
    }
}

/// Changed and untracked files, from `git status`. Git's untracked cache is used when the index
/// has one (status does not write the index: GIT_OPTIONAL_LOCKS=0), so a look at a big tree whose
/// own git made one is fast. A first look on a cold disk can still take long: past `limit` the
/// tracked files (staged, changed, conflicts) are counted alone, which is always quick, and the
/// untracked ones are marked as not counted. Such a copy is still treated as changed.
fn status_in(dir: &Path, limit: std::time::Duration) -> (usize, Changes) {
    let run = |untracked: &str, limit| {
        let mut c = Command::new("git");
        c.args([
            "-c",
            "core.fsmonitor=false",
            "-c",
            "core.untrackedCache=true",
            "-c",
            &no_hooks(),
            "-C",
        ])
        .arg(dir)
        .args([
            "status",
            "--porcelain",
            "--ignore-submodules=all",
            untracked,
        ])
        .env("GIT_TERMINAL_PROMPT", "0")
        // the index is not written back (no lock, no post-index-change hook)
        .env("GIT_OPTIONAL_LOCKS", "0");
        crate::lab::exec(&mut c, limit)
    };
    match run("-unormal", limit) {
        Ok(o) if !o.timed_out && o.status == 0 => {
            (Changes::files(&o.stdout), Changes::parse(&o.stdout))
        }
        Ok(o) if o.timed_out => {
            let t = run("-uno", std::time::Duration::from_secs(30));
            let out = t
                .ok()
                .filter(|t| !t.timed_out && t.status == 0)
                .map(|t| t.stdout)
                .unwrap_or_default();
            slow_counts(&out)
        }
        _ => (0, Changes::default()),
    }
}

/// The counts when the untracked files could not be counted in time: the tracked ones, and one
/// more for whatever is untracked, which is not known.
fn slow_counts(tracked: &str) -> (usize, Changes) {
    let c = Changes {
        slow: true,
        ..Changes::parse(tracked)
    };
    (Changes::files(tracked) + 1, c)
}

fn status(dir: &Path) -> (usize, Changes) {
    status_in(dir, std::time::Duration::from_secs(10))
}

/// Read many copies with a shared queue: as many workers as the machine has cores (two per core,
/// git mostly waits on the disk), so one slow copy holds up only its own worker.
fn read_all(dirs: &[PathBuf], cache: &serde_json::Map<String, Value>) -> Vec<Copy> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let n = std::thread::available_parallelism()
        .map_or(4, |n| n.get() * 2)
        .clamp(4, 32);
    let next = AtomicUsize::new(0);
    let out = std::sync::Mutex::new(vec![None; dirs.len()]);
    // the sandbox of the tool call this runs in goes with the work onto each thread
    let pol = crate::sandbox::current();
    std::thread::scope(|s| {
        for _ in 0..n.min(dirs.len()) {
            let (pol, next, out) = (pol.clone(), &next, &out);
            s.spawn(move || {
                let _g = pol.map(crate::sandbox::Guard::new);
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(d) = dirs.get(i) else { break };
                    let c = cached(d, cache).or_else(|| read(d));
                    out.lock().unwrap()[i] = c;
                }
            });
        }
    });
    let mut v: Vec<Copy> = out.into_inner().unwrap().into_iter().flatten().collect();
    // copies whose status ran out of time get one more try with a longer limit, together, now
    // that the rest is done and the first try has warmed the disk cache
    std::thread::scope(|s| {
        for c in v.iter_mut().filter(|c| c.changes.slow) {
            let pol = pol.clone();
            s.spawn(move || {
                let _g = pol.map(crate::sandbox::Guard::new);
                let (d, ch) = status_in(&c.path, std::time::Duration::from_secs(60));
                (c.dirty, c.changes) = (d, ch);
            });
        }
    });
    v
}

/// The worktrees of a full clone, wherever they are (`git worktree list`).
fn worktrees(dir: &Path) -> Vec<PathBuf> {
    let self_ = dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf());
    git(dir, &["worktree", "list", "--porcelain"])
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.strip_prefix("worktree "))
        // git prints C:/x on Windows; the walk gives \\?\C:\x, so compare canonical forms
        .filter_map(|l| PathBuf::from(l).canonicalize().ok())
        .filter(|p| p != &self_)
        .collect()
}

/// The git folder of a copy (a worktree's .git is a file naming it), and the shared one.
fn git_dirs(dir: &Path) -> Option<(PathBuf, PathBuf)> {
    let g = dir.join(".git");
    let gd = if g.is_dir() {
        g
    } else {
        let s = std::fs::read_to_string(&g).ok()?;
        let p = PathBuf::from(s.trim().strip_prefix("gitdir:")?.trim());
        if p.is_absolute() {
            p
        } else {
            dir.join(p)
        }
    };
    let common = std::fs::read_to_string(gd.join("commondir"))
        .ok()
        .map(|c| gd.join(c.trim()))
        .unwrap_or_else(|| gd.clone());
    Some((gd, common))
}

/// When git last wrote what a copy's record depends on: HEAD, the index, the refs, the config.
/// The same stamp means the same record, except for changed files, which are read every time.
// a branch nested in a folder (refs/heads/feat/x) does not change refs/heads'
// time; the record is then stale until anything else changes. Walk refs/ if it matters.
fn stamp(dir: &Path) -> Option<String> {
    let (gd, common) = git_dirs(dir)?;
    let t = |p: PathBuf| {
        std::fs::metadata(p)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_nanos())
    };
    let parts = [
        t(gd.join("HEAD")),
        t(gd.join("index")),
        t(common.join("packed-refs")),
        t(common.join("refs/heads")),
        t(common.join("refs/remotes/origin")),
        t(common.join("refs/stash")),
        t(common.join("FETCH_HEAD")),
        t(common.join("config")),
    ];
    Some(
        parts
            .iter()
            .map(|p| p.to_string())
            .collect::<Vec<_>>()
            .join("-"),
    )
}

fn cache_path(home: &Path) -> PathBuf {
    home.join("repos-cache.json")
}

fn load_cache(home: &Path) -> serde_json::Map<String, Value> {
    std::fs::read_to_string(cache_path(home))
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default()
}

fn save_cache(home: &Path, c: &serde_json::Map<String, Value>) {
    let _ = std::fs::create_dir_all(home);
    let _ = std::fs::write(cache_path(home), Value::Object(c.clone()).to_string());
}

fn to_json(c: &Copy) -> Value {
    json!({"remote": c.remote, "root": c.root, "branch": c.branch, "head": c.head, "when": c.when,
           "stashes": c.stashes, "unpushed": c.unpushed, "unpushed_all": c.unpushed_all,
           "default": c.default, "behind": c.behind, "ahead": c.ahead, "worktree": c.worktree})
}

/// A copy from the cache when its stamp is unchanged; its changed files are counted afresh.
fn cached(dir: &Path, cache: &serde_json::Map<String, Value>) -> Option<Copy> {
    let e = cache.get(&dir.display().to_string())?;
    if e["stamp"].as_str()? != stamp(dir)? {
        return None;
    }
    let j = &e["copy"];
    let n = |k: &str| j[k].as_u64().unwrap_or(0) as usize;
    let (dirty, changes) = status(dir);
    Some(Copy {
        path: dir.to_path_buf(),
        remote: j["remote"].as_str().map(String::from),
        root: j["root"].as_str()?.to_string(),
        branch: j["branch"].as_str().unwrap_or("").to_string(),
        head: j["head"].as_str().unwrap_or("").to_string(),
        when: j["when"].as_i64().unwrap_or(0),
        dirty,
        changes,
        stashes: n("stashes"),
        unpushed: n("unpushed"),
        unpushed_all: n("unpushed_all"),
        default: j["default"].as_str().map(String::from),
        behind: n("behind"),
        ahead: n("ahead"),
        worktree: j["worktree"].as_bool().unwrap_or(false),
    })
}

/// Read one copy. None when the folder is not a repository with at least one commit.
pub fn read(dir: &Path) -> Option<Copy> {
    if let Some(k) = runs_commands(dir) {
        eprintln!(
            "  pacwiz: not reading {}: its git config sets {k}, which runs a program",
            crate::guard::term(&dir.display().to_string())
        );
        return None;
    }
    let head = git(dir, &["rev-parse", "HEAD"])?;
    let root = git(dir, &["rev-list", "--max-parents=0", "HEAD"])?
        .lines()
        .min()?
        .to_string();
    let remote = git(dir, &["remote", "get-url", "origin"])
        .or_else(|| {
            let first = git(dir, &["remote"])?.lines().next()?.to_string();
            git(dir, &["remote", "get-url", &first])
        })
        .map(|u| norm_remote(&u));
    let branch = git(dir, &["rev-parse", "--abbrev-ref", "HEAD"]).unwrap_or_default();
    let when = git(dir, &["log", "-1", "--format=%ct"])
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let (dirty, changes) = status(dir);
    let stashes = git(dir, &["stash", "list"])
        .map(|s| s.lines().count())
        .unwrap_or(0);
    let has_remote_refs = git(dir, &["branch", "-r"]).is_some_and(|s| !s.is_empty());
    let (unpushed, unpushed_all) = if has_remote_refs {
        (
            count(dir, &["rev-list", "--count", "HEAD", "--not", "--remotes"]),
            count(
                dir,
                &["rev-list", "--count", "--branches", "--not", "--remotes"],
            ),
        )
    } else {
        (0, 0)
    };
    // the remote's default branch, and the local branch of the same name
    let default = git(
        dir,
        &["symbolic-ref", "--short", "refs/remotes/origin/HEAD"],
    )
    .or_else(|| {
        ["origin/main", "origin/master"]
            .iter()
            .find(|r| git(dir, &["rev-parse", "--verify", "--quiet", r]).is_some())
            .map(|r| r.to_string())
    });
    let default = default.filter(|d| !d.starts_with('-') && !d.contains(".."));
    let (mut behind, mut ahead) = (0, 0);
    if let Some(d) = &default {
        let local = d.split_once('/').map_or(d.as_str(), |x| x.1);
        if git(dir, &["rev-parse", "--verify", "--quiet", local]).is_some() {
            behind = count(dir, &["rev-list", "--count", &format!("{local}..{d}")]);
            ahead = count(dir, &["rev-list", "--count", &format!("{d}..{local}")]);
        }
    }
    let worktree = dir.join(".git").is_file();
    Some(Copy {
        path: dir.to_path_buf(),
        remote,
        root,
        branch,
        head,
        when,
        dirty,
        changes,
        stashes,
        unpushed,
        unpushed_all,
        default,
        behind,
        ahead,
        worktree,
    })
}

const SKIP: [&str; 12] = [
    "node_modules",
    "target",
    "dist",
    "build",
    "vendor",
    "venv",
    "__pycache__",
    "Library",
    "Applications",
    "Pictures",
    "Music",
    "Movies",
];

/// Folders holding a `.git`, under these roots, at most `depth` levels down. Symbolic links and
/// hidden folders are not followed; a repository's own subfolders are not searched.
pub fn scan(roots: &[PathBuf], depth: usize) -> Vec<PathBuf> {
    fn walk(d: &Path, left: usize, out: &mut Vec<PathBuf>) {
        if d.join(".git").exists() {
            out.push(d.to_path_buf());
            return;
        }
        if left == 0 {
            return;
        }
        let Ok(rd) = std::fs::read_dir(d) else {
            return;
        };
        let mut kids: Vec<PathBuf> = rd
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
            .filter(|e| {
                let n = e.file_name().to_string_lossy().to_string();
                !n.starts_with('.') && !SKIP.contains(&n.as_str())
            })
            .map(|e| e.path())
            .collect();
        kids.sort();
        for k in kids {
            walk(&k, left - 1, out);
        }
    }
    let mut out = Vec::new();
    for r in roots {
        if let Ok(r) = r.canonicalize() {
            walk(&r, depth, &mut out);
        }
    }
    out.sort();
    out.dedup();
    out
}

/// Where to look: PACWIZ_REPO_ROOTS (folders separated by ':', ';' on Windows), else the usual places under home,
/// plus the two folders above the repository the command runs in.
pub fn roots(cwd: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = match std::env::var("PACWIZ_REPO_ROOTS") {
        Ok(s) if !s.trim().is_empty() => std::env::split_paths(&s)
            .filter_map(|p| p.to_str().map(expand))
            .collect(),
        _ => {
            let h = std::env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_default();
            [
                "work",
                "src",
                "code",
                "projects",
                "dev",
                "git",
                "repos",
                "Documents/GitHub",
            ]
            .iter()
            .map(|p| h.join(p))
            .filter(|p| p.is_dir())
            .collect()
        }
    };
    // the folder around this repository and the one above it, so a copy made one level deeper
    // (~/work/tmp/x next to ~/work/x) still finds the main copy, wherever the command runs
    // (never above your home folder: from /mnt/disk/work/x that would be all of /mnt/disk)
    let home = std::env::var_os("HOME").map(PathBuf::from);
    if let Some(top) = git(cwd, &["rev-parse", "--show-toplevel"]) {
        let p = Path::new(&top);
        for (i, a) in p.ancestors().skip(1).take(2).enumerate() {
            let inside = home
                .as_ref()
                .is_some_and(|h| a.starts_with(h) && a != h.as_path());
            if a.parent().is_some() && (i == 0 || inside) {
                v.push(a.to_path_buf());
            }
        }
    }
    v.sort();
    v.dedup();
    v
}

fn expand(s: &str) -> PathBuf {
    match s.strip_prefix("~/") {
        Some(r) => std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_default()
            .join(r),
        None => PathBuf::from(s),
    }
}

/// The chosen main copies, by first commit (`pacwiz repos main PATH`).
fn mains(home: &Path) -> BTreeMap<String, PathBuf> {
    std::fs::read_to_string(home.join("repos.json"))
        .ok()
        .and_then(|s| serde_json::from_str::<BTreeMap<String, PathBuf>>(&s).ok())
        .unwrap_or_default()
}

pub fn set_main(home: &Path, dir: &Path) -> Result<String, String> {
    let c =
        read(dir).ok_or_else(|| format!("{}: not a git repository with commits", dir.display()))?;
    let mut m = mains(home);
    let p = dir.canonicalize().map_err(|e| e.to_string())?;
    m.insert(c.root, p.clone());
    std::fs::create_dir_all(home).map_err(|e| e.to_string())?;
    std::fs::write(
        home.join("repos.json"),
        serde_json::to_string_pretty(&m).unwrap(),
    )
    .map_err(|e| e.to_string())?;
    Ok(format!("main copy: {}", p.display()))
}

/// All copies of one project, the main one first.
pub struct Group {
    pub name: String,
    pub copies: Vec<Copy>,
}

/// The main copy: the one chosen with `pacwiz repos main`, else a full clone (not a worktree)
/// whose folder has the remote's name, else the clone with the newest commit.
fn pick_main(copies: &[Copy], chosen: Option<&PathBuf>) -> usize {
    if let Some(p) = chosen {
        if let Some(i) = copies.iter().position(|c| &c.path == p) {
            return i;
        }
    }
    let base = |c: &Copy| {
        c.path
            .file_name()
            .map(|n| n.to_string_lossy().to_lowercase())
    };
    let named = |c: &Copy| {
        c.remote
            .as_deref()
            .and_then(|r| r.rsplit('/').next())
            .map(str::to_lowercase)
            .is_some_and(|r| Some(r) == base(c))
    };
    let mut best = 0;
    for (i, c) in copies.iter().enumerate() {
        let b = &copies[best];
        let key = |c: &Copy| (!c.worktree, named(c), c.remote.is_some(), c.when);
        if key(c) > key(b) {
            best = i;
        }
    }
    best
}

pub fn group(home: &Path, dirs: &[PathBuf]) -> Vec<Group> {
    let chosen = mains(home);
    let mut by: BTreeMap<String, Vec<Copy>> = BTreeMap::new();
    let mut cache = load_cache(home);
    let mut copies = read_all(dirs, &cache);
    // worktrees kept outside the folders searched: each full clone knows where its are
    let mut seen: std::collections::BTreeSet<PathBuf> = dirs
        .iter()
        .chain(copies.iter().map(|c| &c.path))
        .map(|d| d.canonicalize().unwrap_or_else(|_| d.clone()))
        .collect();
    let extra: Vec<PathBuf> = copies
        .iter()
        .filter(|c| !c.worktree)
        .flat_map(|c| worktrees(&c.path))
        .filter(|p| seen.insert(p.clone()))
        .collect();
    copies.extend(read_all(&extra, &cache));
    for c in &copies {
        if let Some(st) = stamp(&c.path) {
            cache.insert(
                c.path.display().to_string(),
                json!({"stamp": st, "copy": to_json(c)}),
            );
        }
    }
    save_cache(home, &cache);
    for c in copies {
        by.entry(c.root.clone()).or_default().push(c);
    }
    by.into_iter()
        .map(|(root, mut copies)| {
            let m = pick_main(&copies, chosen.get(&root));
            copies.swap(0, m);
            let name = copies[0]
                .remote
                .clone()
                .unwrap_or_else(|| copies[0].path.display().to_string());
            Group { name, copies }
        })
        .collect()
}

/// Is this commit on one of the copy's remote branches?
fn on_remote(dir: &Path, sha: &str) -> bool {
    git(dir, &["branch", "-r", "--contains", sha]).is_some_and(|s| !s.is_empty())
}

/// Is this commit in that copy, checked out or on one of its remote branches?
fn has(dir: &Path, sha: &str) -> bool {
    git(dir, &["merge-base", "--is-ancestor", sha, "HEAD"]).is_some() || on_remote(dir, sha)
}

pub fn state(c: &Copy, main: &Copy) -> State {
    if c.unpushed > 0 || (!c.worktree && c.unpushed_all > 0) {
        State::Unpushed
    } else if c.dirty > 0 || c.stashes > 0 {
        State::Dirty
    } else if c.path != main.path && (on_remote(&c.path, &c.head) || has(&main.path, &c.head)) {
        State::Spare
    } else if c.remote.is_none() {
        State::NoRemote
    } else if c.behind > 0 {
        State::Behind
    } else {
        State::Current
    }
}

/// The warnings for one group: where the newest work is, whether the main copy is behind.
pub fn warnings(g: &Group) -> Vec<String> {
    let main = &g.copies[0];
    let mut w = Vec::new();
    let mut unseen = 0;
    for c in &g.copies[1..] {
        if c.when < main.when || has(&main.path, &c.head) {
            continue;
        }
        if on_remote(&c.path, &c.head) {
            unseen += 1;
        } else {
            w.push(format!(
                "newer work ({}) is only in {}, not in the main copy {} or on a remote",
                &c.head[..c.head.len().min(9)],
                c.path.display(),
                main.path.display()
            ));
        }
    }
    if unseen > 0 {
        w.push(format!(
            "{unseen} other cop{} pushed commits the main copy has not fetched: `pacwiz repos sync --apply`",
            if unseen == 1 { "y" } else { "ies" }
        ));
    }
    if main.behind > 0 {
        w.push(format!(
            "the main copy's {} is {} commit{} behind {} (last fetched): `pacwiz repos sync --apply`",
            main.default
                .as_deref()
                .and_then(|d| d.split_once('/'))
                .map_or("branch", |x| x.1),
            main.behind,
            if main.behind == 1 { "" } else { "s" },
            main.default.as_deref().unwrap_or("the remote")
        ));
    }
    for c in &g.copies[1..] {
        if c.unpushed > 0 {
            w.push(format!(
                "{} has {} commit{} on no remote: push or merge them before putting it away",
                c.path.display(),
                c.unpushed,
                if c.unpushed == 1 { "" } else { "s" }
            ));
        }
    }
    w
}

fn label(s: State, c: &Copy) -> String {
    match s {
        State::Spare => "spare: everything in it is on the remote or in the main copy".into(),
        State::Unpushed if c.unpushed == 0 => {
            format!("{} unpushed commit(s) on other branches", c.unpushed_all)
        }
        State::Unpushed => format!("{} unpushed commit(s)", c.unpushed),
        State::Dirty => {
            let mut p = vec![];
            if c.dirty > 0 {
                p.push(c.changes.describe());
            }
            if c.stashes > 0 {
                p.push(format!("{} stash(es)", c.stashes));
            }
            p.join("; ")
        }
        State::Behind => format!(
            "{} commit(s) behind {}",
            c.behind,
            c.default.as_deref().unwrap_or("")
        ),
        State::Current => "up to date with what was last fetched".into(),
        State::NoRemote => "no remote".into(),
    }
}

/// The report: groups with more than one copy (or any warning), as text and JSON.
pub fn report(groups: &[Group], all: bool) -> (String, Value) {
    let mut t = String::new();
    let mut js = Vec::new();
    for g in groups {
        let w = warnings(g);
        if g.copies.len() < 2 && w.is_empty() && !all {
            continue;
        }
        let main = &g.copies[0];
        t.push_str(&format!("{}  ({} copies)\n", g.name, g.copies.len()));
        let mut cj = Vec::new();
        for (i, c) in g.copies.iter().enumerate() {
            let s = state(c, main);
            t.push_str(&format!(
                "  {} {}  [{}{}]  {}\n",
                if i == 0 { "main" } else { "    " },
                c.path.display(),
                c.branch,
                if c.worktree { ", worktree" } else { "" },
                label(s, c)
            ));
            cj.push(
                json!({"path": c.path, "main": i == 0, "branch": c.branch, "head": c.head,
                "worktree": c.worktree, "state": format!("{s:?}").to_lowercase(), "dirty": c.dirty,
                "staged": c.changes.staged, "unstaged": c.changes.unstaged, "untracked": c.changes.untracked,
                "conflicts": c.changes.conflicts, "stashes": c.stashes,
                "unpushed": c.unpushed, "behind": c.behind, "ahead": c.ahead, "remote": c.remote,
                "root": c.root, "when": c.when}),
            );
        }
        for x in &w {
            t.push_str(&format!("  ! {x}\n"));
        }
        t.push('\n');
        js.push(json!({"name": g.name, "copies": cj, "warnings": w}));
    }
    if t.is_empty() {
        t.push_str("no repository has more than one copy here\n");
    }
    (t, json!(js))
}

/// A host name for ssh: letters, digits and . - _ @ only, and not starting with -, so it can never
/// be read as an ssh option.
pub fn host_ok(h: &str) -> bool {
    !h.is_empty()
        && h.len() <= 253
        && !h.starts_with('-')
        && h.chars()
            .all(|c| c.is_ascii_alphanumeric() || ".-_@".contains(c))
}

/// The copies on other machines: `pacwiz repos --json --all` there, over the user's own ssh
/// (keys and config as they are; no password prompt). A machine that cannot be reached, or has
/// no pacwiz, is reported, not skipped silently.
pub fn remote(hosts: &[String]) -> Vec<(String, Result<Value, String>)> {
    std::thread::scope(|s| {
        let hs: Vec<_> = hosts
            .iter()
            .map(|h| {
                s.spawn(move || {
                    if !host_ok(h) {
                        return (h.clone(), Err("not a host name".to_string()));
                    }
                    let o = std::process::Command::new("ssh")
                        .args(["-o", "BatchMode=yes", "-o", "ConnectTimeout=10", "--", h])
                        .args(["pacwiz", "repos", "--json", "--all"])
                        .output();
                    let r = match o {
                        Err(e) => Err(format!("ssh: {e}")),
                        Ok(o) if !o.status.success() => Err(String::from_utf8_lossy(&o.stderr)
                            .lines()
                            .last()
                            .unwrap_or("ssh failed")
                            .to_string()),
                        Ok(o) => serde_json::from_slice(&o.stdout)
                            .map_err(|e| format!("not pacwiz output: {e}")),
                    };
                    (h.clone(), r)
                })
            })
            .collect();
        hs.into_iter()
            .map(|h| h.join().unwrap_or(("?".into(), Err("failed".into()))))
            .collect()
    })
}

/// Copies of the same repositories on several machines, matched by first commit (else by remote,
/// else by name): which machine holds the newest checkout, which are behind it, and what each holds
/// that is not pushed. `machines` is (machine, its `repos --json` report).
pub fn across(machines: &[(String, Value)]) -> (String, Value) {
    let mut by: std::collections::BTreeMap<String, (String, Vec<(String, Value)>)> =
        Default::default();
    for (m, rep) in machines {
        for g in rep.as_array().into_iter().flatten() {
            for c in g["copies"].as_array().into_iter().flatten() {
                let key = c["root"]
                    .as_str()
                    .filter(|r| !r.is_empty())
                    .map(String::from)
                    .or_else(|| c["remote"].as_str().map(String::from))
                    .unwrap_or_else(|| g["name"].as_str().unwrap_or("?").to_string());
                let e = by
                    .entry(key)
                    .or_insert_with(|| (g["name"].as_str().unwrap_or("?").to_string(), vec![]));
                e.1.push((m.clone(), c.clone()));
            }
        }
    }
    let mut t = String::new();
    let mut js = vec![];
    for (name, copies) in by.values() {
        let on: std::collections::BTreeSet<&String> = copies.iter().map(|(m, _)| m).collect();
        if on.len() < 2 {
            continue; // on one machine only: `pacwiz repos` there says all there is
        }
        let newest = copies
            .iter()
            .map(|(_, c)| c["when"].as_i64().unwrap_or(0))
            .max()
            .unwrap_or(0);
        let new_head = copies
            .iter()
            .find(|(_, c)| c["when"].as_i64() == Some(newest))
            .map(|(_, c)| c["head"].clone());
        t.push_str(&format!(
            "{name}  (on {} machines)
",
            on.len()
        ));
        let mut cj = vec![];
        for (m, c) in copies {
            let w = c["when"].as_i64().unwrap_or(0);
            let state = if Some(&c["head"]) == new_head.as_ref() {
                "newest".to_string()
            } else {
                let secs = newest - w;
                let h = secs / 3600;
                if h >= 48 {
                    format!("older by {} days", h / 24)
                } else if h >= 1 {
                    format!("older by {h} h")
                } else {
                    format!("older by {} min", (secs / 60).max(1))
                }
            };
            let mut notes = vec![];
            for (k, what) in [
                ("unpushed", "unpushed commits"),
                ("dirty", "changed files"),
                ("stashes", "stashes"),
            ] {
                if let Some(n) = c[k].as_u64().filter(|n| *n > 0) {
                    notes.push(format!("{n} {what}"));
                }
            }
            t.push_str(&format!(
                "  {:<12} {}  [{}] {}  {}{}
",
                m,
                c["path"].as_str().unwrap_or("?"),
                c["branch"].as_str().unwrap_or("?"),
                c["head"]
                    .as_str()
                    .unwrap_or("")
                    .chars()
                    .take(7)
                    .collect::<String>(),
                state,
                if notes.is_empty() {
                    String::new()
                } else {
                    format!("; {}", notes.join(", "))
                }
            ));
            cj.push(json!({"machine": m, "path": c["path"], "branch": c["branch"], "head": c["head"], "state": state,
                           "unpushed": c["unpushed"], "dirty": c["dirty"], "stashes": c["stashes"]}));
        }
        t.push('\n');
        js.push(json!({"name": name, "copies": cj}));
    }
    if t.is_empty() {
        t.push_str(
            "no repository has copies on more than one of these machines
",
        );
    }
    (t, json!(js))
}

/// A Claude Code PreToolUse call (JSON on stdin): Some(true) for a `git push`, Some(false) for a
/// `git commit`, None for anything else, which the hook lets through without scanning.
pub fn hook_command(json: &str) -> Option<bool> {
    let v: Value = serde_json::from_str(json).ok()?;
    let cmd = v["tool_input"]["command"].as_str()?;
    let mut found = None;
    // each command of a pipeline or list, then its program: git after any VAR=value, then the
    // subcommand after git's own options (-C DIR and -c KEY=VALUE take a value)
    for seg in cmd.split(|c| ";&|()\n".contains(c)) {
        let mut w = seg.split_whitespace().skip_while(|x| x.contains('='));
        let prog = w.next().unwrap_or("");
        if prog != "git" && !prog.ends_with("/git") {
            continue;
        }
        let mut sub = None;
        while let Some(x) = w.next() {
            if x == "-C" || x == "-c" {
                w.next();
            } else if !x.starts_with('-') {
                sub = Some(x);
                break;
            }
        }
        match sub {
            Some("push") => return Some(true),
            Some("commit") => found = Some(false),
            _ => {}
        }
    }
    found
}

/// For hooks: is it safe to commit or push from this folder? Returns the problems (empty: fine).
pub fn check(home: &Path, cwd: &Path, push: bool) -> Result<Vec<String>, String> {
    let top = git(cwd, &["rev-parse", "--show-toplevel"]).ok_or("not inside a git repository")?;
    let here = PathBuf::from(&top)
        .canonicalize()
        .map_err(|e| e.to_string())?;
    // only copies of this project: one git call per folder to compare first commits, then the
    // full read for the few that match
    let mine = git(&here, &["rev-list", "--max-parents=0", "HEAD"])
        .and_then(|r| r.lines().min().map(String::from))
        .ok_or("this repository has no commits yet")?;
    let dirs: Vec<PathBuf> = scan(&roots(cwd), 3)
        .chunks(16)
        .flat_map(|c| {
            std::thread::scope(|s| {
                let hs: Vec<_> = c
                    .iter()
                    .map(|d| {
                        let mine = &mine;
                        s.spawn(move || {
                            git(d, &["rev-list", "--max-parents=0", "HEAD"])
                                .is_some_and(|r| r.lines().any(|l| l == mine))
                                .then(|| d.clone())
                        })
                    })
                    .collect();
                hs.into_iter()
                    .filter_map(|h| h.join().ok().flatten())
                    .collect::<Vec<_>>()
            })
        })
        .collect();
    let groups = group(home, &dirs);
    let g = groups
        .iter()
        .find(|g| g.copies.iter().any(|c| c.path == here))
        .ok_or("this repository has no commits yet")?;
    let me = g.copies.iter().find(|c| c.path == here).unwrap();
    let main = &g.copies[0];
    let mut p = Vec::new();
    if me.path != main.path {
        p.push(format!(
            "this is a copy; the main copy is {} (`pacwiz repos main {}` if this one should be)",
            main.path.display(),
            me.path.display()
        ));
    }
    if push && me.behind > 0 {
        p.push(format!(
            "{} is {} commit(s) behind {}: pull first, or the push is refused or, forced, loses them",
            me.branch,
            me.behind,
            me.default.as_deref().unwrap_or("the remote")
        ));
    }
    for c in &g.copies {
        if c.path != me.path && c.unpushed > 0 && !has(&me.path, &c.head) {
            p.push(format!(
                "{} holds {} commit(s) that are on no remote and not here",
                c.path.display(),
                c.unpushed
            ));
        }
    }
    Ok(p)
}

/// Fast-forward each group's main copy from its remote: fetch, then move the default branch only
/// when the copy is clean and the move is a fast-forward. Returns what was (or would be) done.
pub fn sync(groups: &[Group], apply: bool) -> Vec<String> {
    let mut out = Vec::new();
    for g in groups {
        let m = &g.copies[0];
        let Some(d) = &m.default else { continue };
        let Some((remote, branch)) = d.split_once('/') else {
            continue;
        };
        if !apply {
            if m.behind > 0 {
                out.push(format!(
                    "would fast-forward {} {branch} by {}",
                    m.path.display(),
                    m.behind
                ));
            }
            continue;
        }
        if git(&m.path, &["fetch", "--quiet", remote]).is_none() {
            out.push(format!("{}: fetch from {remote} failed", m.path.display()));
            continue;
        }
        let behind = count(&m.path, &["rev-list", "--count", &format!("{branch}..{d}")]);
        if behind == 0 {
            continue;
        }
        let ok = if m.branch == branch {
            m.dirty == 0 && git(&m.path, &["merge", "--ff-only", "--quiet", d]).is_some()
        } else {
            // not checked out: update the branch ref only if it is a fast-forward
            git(
                &m.path,
                &["fetch", "--quiet", remote, &format!("{branch}:{branch}")],
            )
            .is_some()
        };
        out.push(if ok {
            format!("{} {branch}: fast-forwarded by {behind}", m.path.display())
        } else {
            format!(
                "{} {branch}: {behind} behind but not fast-forwarded (changed files or local commits)",
                m.path.display()
            )
        });
    }
    out
}

/// Move spare copies (clean, nothing unpushed, everything on the remote or in the main copy) into
/// PACWIZ_HOME/attic. Nothing is deleted.
pub fn tidy(home: &Path, groups: &[Group], apply: bool) -> Vec<String> {
    let attic = home.join("attic");
    let mut out = Vec::new();
    for g in groups {
        let main = &g.copies[0];
        for c in &g.copies[1..] {
            if c.worktree || state(c, main) != State::Spare {
                continue;
            }
            let name = c
                .path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            let to = attic.join(format!("{name}-{}", crate::lab::now_id()));
            if !apply {
                out.push(format!(
                    "would move {} to {}",
                    c.path.display(),
                    to.display()
                ));
                continue;
            }
            let _ = std::fs::create_dir_all(&attic);
            out.push(match std::fs::rename(&c.path, &to) {
                Ok(()) => format!("moved {} to {}", c.path.display(), to.display()),
                Err(e) => format!("{}: not moved ({e})", c.path.display()),
            });
        }
    }
    out
}

/// Install a git pre-push hook that runs `pacwiz repos check --push` in this repository.
pub fn guard(dir: &Path) -> Result<String, String> {
    // its own hooks folder (or core.hooksPath), not the one git() turns hooks off with
    let hooks =
        git_in(dir, &["rev-parse", "--git-path", "hooks"], false).ok_or("not a git repository")?;
    let hooks = dir.join(hooks);
    let f = hooks.join("pre-push");
    if f.exists() {
        let s = std::fs::read_to_string(&f).unwrap_or_default();
        if s.contains("pacwiz repos check") {
            return Ok(format!("{} already runs pacwiz", f.display()));
        }
        return Err(format!(
            "{} exists; add this line to it: pacwiz repos check --push || exit 1",
            f.display()
        ));
    }
    std::fs::create_dir_all(&hooks).map_err(|e| e.to_string())?;
    std::fs::write(
        &f,
        "#!/bin/sh\n# installed by `pacwiz repos guard`: refuse a push from a stale copy\npacwiz repos check --push || exit 1\n",
    )
    .map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o755));
    }
    Ok(format!("installed {}", f.display()))
}

#[cfg(test)]
mod tests {

    #[test]
    fn hosts_cannot_be_ssh_options() {
        for ok in ["l14", "zeus.lan", "me@box-1", "a_b"] {
            assert!(host_ok(ok), "{ok}");
        }
        for bad in ["", "-oProxyCommand=x", "a b", "a;rm", "h:22", "$(x)"] {
            assert!(!host_ok(bad), "{bad:?}");
        }
    }

    #[test]
    fn copies_across_machines_are_matched_and_ranked() {
        let here = json!([{"name": "pacwiz", "copies": [{"path": "/a/pacwiz", "branch": "main", "head": "aaaaaaa1",
            "root": "r1", "when": 2_000_000, "unpushed": 0, "dirty": 2, "stashes": 0}]},
            {"name": "solo", "copies": [{"path": "/a/solo", "head": "s", "root": "r9", "when": 1}]}]);
        let there = json!([{"name": "pacwiz", "copies": [{"path": "/b/pacwiz", "branch": "main", "head": "bbbbbbb2",
            "root": "r1", "when": 2_000_000 - 3 * 86_400, "unpushed": 1, "dirty": 0, "stashes": 0}]}]);
        let (t, js) = across(&[("this machine".into(), here), ("zeus".into(), there)]);
        assert!(t.contains("pacwiz  (on 2 machines)"), "{t}");
        assert!(
            !t.contains("solo"),
            "a repository on one machine is not listed: {t}"
        );
        let c = &js[0]["copies"];
        assert_eq!(c[0]["state"], "newest");
        assert_eq!(c[1]["state"], "older by 3 days");
        assert!(
            t.contains("1 unpushed commits") && t.contains("2 changed files"),
            "{t}"
        );
    }

    use super::*;

    fn sh(dir: &Path, args: &[&str]) {
        let ok = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "-c",
                "init.defaultBranch=main",
            ])
            .args(args)
            .output()
            .unwrap()
            .status
            .success();
        assert!(ok, "git {args:?}");
    }

    fn commit(dir: &Path, f: &str) {
        std::fs::write(dir.join(f), f).unwrap();
        sh(dir, &["add", f]);
        sh(dir, &["commit", "-q", "-m", f]);
    }

    #[test]
    fn hook_reads_only_git_push_and_commit() {
        let c = |cmd: &str| {
            hook_command(
                &serde_json::json!({"tool_name": "Bash", "tool_input": {"command": cmd}})
                    .to_string(),
            )
        };
        assert_eq!(c("git push origin main"), Some(true));
        assert_eq!(c("cd x && git commit -m 'a' && git push"), Some(true));
        assert_eq!(c("git commit -q -F msg"), Some(false));
        assert_eq!(c("ls -la"), None);
        assert_eq!(c("echo git push"), None);
        assert_eq!(c("cargo test"), None);
        assert_eq!(c("GIT_DIR=x git -C repo push"), Some(true));
        assert_eq!(c("git log --grep push"), None);
        assert_eq!(hook_command("not json"), None);
    }

    #[test]
    fn remotes_normalise() {
        for u in [
            "git@github.com:Owner/Repo.git",
            "https://github.com/Owner/Repo",
            "https://user@GitHub.com/Owner/Repo.git/",
            "ssh://git@github.com/Owner/Repo.git",
        ] {
            assert_eq!(norm_remote(u), "github.com/Owner/Repo", "{u}");
        }
    }

    #[test]
    fn changes_by_kind() {
        let out =
            "M  staged.txt\n M changed.txt\nMM both.txt\n?? new.txt\nUU clash.txt\nAA added.txt\n";
        let c = Changes::parse(out);
        assert_eq!(
            (c.staged, c.unstaged, c.untracked, c.conflicts),
            (2, 2, 1, 2)
        );
        assert_eq!(Changes::files(out), 6);
        assert_eq!(
            c.describe(),
            "2 in conflict, 2 staged, 2 changed, 1 untracked"
        );
        let slow = Changes {
            slow: true,
            staged: 1,
            ..Changes::default()
        };
        assert_eq!(
            slow.describe(),
            "1 staged, untracked files not counted (the disk was slow; run again)"
        );
    }

    #[test]
    fn worktrees_elsewhere_are_found_and_records_are_cached() {
        if !crate::prov::on_path("git") {
            eprintln!("skip: no git");
            return;
        }
        let t = std::env::temp_dir().join(format!("pacwiz-wt-{}", crate::lab::now_id()));
        let (work, away, home) = (t.join("work"), t.join("away"), t.join("home"));
        std::fs::create_dir_all(&work).unwrap();
        std::fs::create_dir_all(&away).unwrap();
        let p = work.join("proj");
        sh(&work, &["init", "-q", "-b", "main", "proj"]);
        commit(&p, "a");
        sh(
            &p,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                "side",
                away.join("side").to_str().unwrap(),
            ],
        );
        // only work/ is searched, yet the worktree in away/ belongs to the project
        let g = group(&home, &scan(std::slice::from_ref(&work), 3));
        assert_eq!(g.len(), 1);
        assert_eq!(g[0].copies.len(), 2, "{:?}", g[0].copies);
        assert!(g[0]
            .copies
            .iter()
            .any(|c| c.worktree && c.path.ends_with("side")));
        // the second read comes from the cache, and still sees a file changed since
        assert!(cache_path(&home).is_file());
        std::fs::write(p.join("new.txt"), "x").unwrap();
        let g = group(&home, &scan(std::slice::from_ref(&work), 3));
        let main = g[0].copies.iter().find(|c| !c.worktree).unwrap();
        assert_eq!(main.dirty, 1);
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn copies_are_grouped_and_judged() {
        if !crate::prov::on_path("git") {
            eprintln!("skip: no git");
            return;
        }
        let t = std::env::temp_dir().join(format!("pacwiz-repos-{}", crate::lab::now_id()));
        let (origin, work, home) = (t.join("origin.git"), t.join("work"), t.join("home"));
        std::fs::create_dir_all(&work).unwrap();
        // a bare "remote" with two commits, and four copies of it
        sh(&t, &["init", "-q", "--bare", origin.to_str().unwrap()]);
        let seed = t.join("seed");
        sh(
            &t,
            &[
                "clone",
                "-q",
                origin.to_str().unwrap(),
                seed.to_str().unwrap(),
            ],
        );
        commit(&seed, "a");
        sh(&seed, &["push", "-q", "origin", "main"]);
        for n in ["proj", "pw3382", "spare", "dirty"] {
            sh(&work, &["clone", "-q", origin.to_str().unwrap(), n]);
        }
        // the remote moves on; one copy gets work nobody pushed; one has a changed file
        commit(&seed, "b");
        sh(&seed, &["push", "-q", "origin", "main"]);
        for n in ["proj", "pw3382", "spare", "dirty"] {
            sh(&work.join(n), &["fetch", "-q"]);
        }
        sh(
            &work.join("pw3382"),
            &["merge", "-q", "--ff-only", "origin/main"],
        );
        commit(&work.join("pw3382"), "c");
        sh(
            &work.join("spare"),
            &["merge", "-q", "--ff-only", "origin/main"],
        );
        std::fs::write(work.join("dirty").join("a"), "changed").unwrap();
        std::fs::remove_dir_all(&seed).unwrap();

        let dirs = scan(std::slice::from_ref(&work), 2);
        assert_eq!(dirs.len(), 4);
        let gs = group(&home, &dirs);
        assert_eq!(gs.len(), 1, "one project");
        let g = &gs[0];
        // no remote name matches a folder here, so the main copy is the clone with the newest commit
        set_main(&home, &work.join("proj")).unwrap();
        let gs = group(&home, &dirs);
        let g2 = &gs[0];
        assert!(g2.copies[0].path.ends_with("proj"));
        let st = |n: &str| {
            let c = g2.copies.iter().find(|c| c.path.ends_with(n)).unwrap();
            state(c, &g2.copies[0])
        };
        assert_eq!(st("pw3382"), State::Unpushed);
        assert_eq!(st("spare"), State::Spare);
        assert_eq!(st("dirty"), State::Dirty);
        assert_eq!(st("proj"), State::Behind);
        let w = warnings(g2);
        assert!(
            w.iter()
                .any(|x| x.contains("newer work") && x.contains("pw3382")),
            "{w:?}"
        );
        assert!(
            !w.iter()
                .any(|x| x.contains("newer work") && x.contains("spare")),
            "{w:?}"
        );
        assert!(w.iter().any(|x| x.contains("behind")), "{w:?}");
        assert!(g.copies.len() == 4);
        // tidy moves only the spare copy, and only with apply
        assert_eq!(tidy(&home, &gs, false).len(), 1);
        let moved = tidy(&home, &gs, true);
        assert!(
            moved[0].starts_with("moved") && !work.join("spare").exists(),
            "{moved:?}"
        );
        assert!(work.join("pw3382").exists() && work.join("dirty").exists());
        // sync fast-forwards the main copy
        let s = sync(&gs, true);
        assert!(s.iter().any(|x| x.contains("fast-forwarded by 1")), "{s:?}");
        assert_eq!(read(&work.join("proj")).unwrap().behind, 0);
        // the hook installs once
        assert!(guard(&work.join("proj")).unwrap().starts_with("installed"));
        assert!(guard(&work.join("proj")).unwrap().contains("already"));
        let _ = std::fs::remove_dir_all(&t);
    }

    /// Tests that set PACWIZ_REPO_ROOTS, one at a time.
    static ROOTS: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn tmpd(n: &str) -> PathBuf {
        let t = std::env::temp_dir().join(format!("pacwiz-r{n}-{}", crate::lab::now_id()));
        std::fs::create_dir_all(&t).unwrap();
        t
    }

    /// A copy record on a plain folder (git finds nothing there).
    fn copy(path: &Path) -> Copy {
        Copy {
            path: path.to_path_buf(),
            remote: Some("github.com/o/proj".into()),
            root: "r".into(),
            branch: "main".into(),
            head: "0123456789abcdef".into(),
            when: 100,
            dirty: 0,
            changes: Changes::default(),
            stashes: 0,
            unpushed: 0,
            unpushed_all: 0,
            default: Some("origin/main".into()),
            behind: 0,
            ahead: 0,
            worktree: false,
        }
    }

    fn git_ok() -> bool {
        crate::prov::on_path("git")
    }

    #[test]
    fn remotes_with_a_colon_are_scp_only_after_a_dotted_host() {
        assert_eq!(
            norm_remote("git.example.org:team/proj.git"),
            "git.example.org/team/proj"
        );
        assert_eq!(
            norm_remote("https://Example.com:8080/x"),
            "example.com:8080/x"
        );
        assert_eq!(norm_remote("localhost:repo"), "localhost:repo");
        assert_eq!(norm_remote("C:/Users/x/repo"), "c:/Users/x/repo");
    }

    #[test]
    fn every_kind_of_conflict_counts() {
        let c = Changes::parse("DD a\nAU b\nUD c\nDU d\n");
        assert_eq!((c.conflicts, c.staged, c.unstaged), (4, 0, 0));
    }

    #[test]
    fn status_counts_and_falls_back_when_slow() {
        if !git_ok() {
            return;
        }
        let t = tmpd("st");
        sh(&t, &["init", "-q"]);
        commit(&t, "a");
        assert_eq!(
            status_in(&t, std::time::Duration::from_secs(10)),
            (0, Changes::default())
        );
        std::fs::write(t.join("a"), "changed").unwrap();
        std::fs::write(t.join("new"), "x").unwrap();
        let (n, c) = status_in(&t, std::time::Duration::from_secs(10));
        assert_eq!((n, c.unstaged, c.untracked, c.slow), (2, 1, 1, false));
        // past the limit: the tracked files alone, one more for what was not counted
        let (n, c) = slow_counts(" M a\nM  b\n");
        assert_eq!(
            (n, c.unstaged, c.staged, c.untracked, c.slow),
            (3, 1, 1, 0, true)
        );
        assert_eq!(slow_counts("").0, 1);
        let plain = tmpd("plain");
        assert_eq!(
            status_in(&plain, std::time::Duration::from_secs(10)),
            (0, Changes::default())
        );
        let _ = std::fs::remove_dir_all(&t);
        let _ = std::fs::remove_dir_all(&plain);
    }

    #[test]
    fn a_copy_is_remembered_until_git_changes_something() {
        if !git_ok() {
            return;
        }
        let t = tmpd("st2");
        let r = t.join("r");
        std::fs::create_dir(&r).unwrap();
        sh(&r, &["init", "-q"]);
        commit(&r, "a");
        assert_eq!(stamp(&t), None, "no repository, no stamp");
        let s1 = stamp(&r).unwrap();
        assert_eq!(s1.matches('-').count(), 7);
        assert!(s1.split('-').any(|p| p != "0"));
        std::thread::sleep(std::time::Duration::from_millis(20));
        commit(&r, "b");
        assert_ne!(stamp(&r).unwrap(), s1);
        // the record, saved and read back, stands in for reading the copy
        let home = t.join("home");
        let c = read(&r).unwrap();
        let mut m = serde_json::Map::new();
        m.insert(
            r.display().to_string(),
            json!({"stamp": stamp(&r).unwrap(), "copy": to_json(&c)}),
        );
        save_cache(&home, &m);
        let back = load_cache(&home);
        assert_eq!(back, m);
        let k = cached(&r, &back).unwrap();
        assert_eq!(
            (k.head, k.root, k.branch, k.when),
            (c.head.clone(), c.root.clone(), c.branch.clone(), c.when)
        );
        let mut stale = back.clone();
        stale.insert(
            r.display().to_string(),
            json!({"stamp": "0", "copy": to_json(&c)}),
        );
        assert!(
            cached(&r, &stale).is_none(),
            "a changed stamp is read again"
        );
        // a worktree's .git is a file naming its folder, relative or not
        let wt = t.join("wt");
        sh(
            &r,
            &["worktree", "add", "-q", "-b", "w", wt.to_str().unwrap()],
        );
        let (gd, common) = git_dirs(&wt).unwrap();
        assert!(gd.ends_with("worktrees/wt") || gd.to_string_lossy().contains("worktrees"));
        assert_eq!(
            common.canonicalize().unwrap(),
            r.join(".git").canonicalize().unwrap()
        );
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn scanning_stops_at_its_depth_and_skips_build_and_hidden_folders() {
        let t = tmpd("scan");
        for d in [
            "a/b/deep/.git",
            "a/near/.git",
            "node_modules/x/.git",
            ".hidden/x/.git",
            "top/.git",
        ] {
            std::fs::create_dir_all(t.join(d)).unwrap();
        }
        let names = |depth| -> Vec<String> {
            scan(std::slice::from_ref(&t), depth)
                .iter()
                .map(|p| {
                    p.strip_prefix(t.canonicalize().unwrap())
                        .unwrap()
                        .display()
                        .to_string()
                        .replace('\\', "/")
                })
                .collect()
        };
        assert_eq!(names(1), ["top"]);
        assert_eq!(names(2), ["a/near", "top"]);
        assert_eq!(names(3), ["a/b/deep", "a/near", "top"]);
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn roots_come_from_the_setting_or_the_usual_folders_and_the_repository_here() {
        let _g = ROOTS.lock().unwrap_or_else(|e| e.into_inner());
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_default();
        assert_eq!(expand("~/x"), home.join("x"));
        assert_eq!(expand("/x"), PathBuf::from("/x"));
        let plain = tmpd("roots");
        let list = std::env::join_paths([PathBuf::from("~/x"), PathBuf::from("/abs")]).unwrap();
        std::env::set_var("PACWIZ_REPO_ROOTS", &list);
        let mut want = vec![PathBuf::from("/abs"), home.join("x")];
        want.sort();
        assert_eq!(roots(&plain), want);
        std::env::set_var("PACWIZ_REPO_ROOTS", "  ");
        assert!(
            !roots(&plain).contains(&PathBuf::from("  ")),
            "a blank setting is no setting"
        );
        if git_ok() {
            // inside a repository outside home: its parent is searched, not the folder above that
            let r = plain.join("p").join("repo");
            std::fs::create_dir_all(&r).unwrap();
            sh(&r, &["init", "-q"]);
            std::env::set_var("PACWIZ_REPO_ROOTS", "/abs");
            // one spelling for every path (Windows: \\?\ from canonicalize, / from git)
            let norm = |p: &Path| {
                p.to_string_lossy()
                    .trim_start_matches(r"\\?\")
                    .replace('\\', "/")
                    .to_lowercase()
            };
            let v: Vec<String> = roots(&r).iter().map(|p| norm(p)).collect();
            let top = r.canonicalize().unwrap();
            assert!(v.contains(&norm(top.parent().unwrap())), "{v:?}");
            let outside_home = !norm(&top).starts_with(&norm(&home));
            if outside_home {
                assert!(
                    !v.contains(&norm(top.parent().unwrap().parent().unwrap())),
                    "{v:?}"
                );
            }
        }
        std::env::remove_var("PACWIZ_REPO_ROOTS");
        let _ = std::fs::remove_dir_all(&plain);
    }

    #[test]
    fn the_main_copy_is_the_chosen_one_else_a_full_clone_named_for_its_remote_else_the_newest() {
        let t = tmpd("pick");
        let mk = |n: &str| copy(&t.join(n));
        let mut wt = mk("proj");
        wt.worktree = true;
        wt.when = 999;
        let other = mk("elsewhere");
        let named = mk("proj");
        let v = vec![wt.clone(), other.clone(), named.clone()];
        assert_eq!(
            pick_main(&v, None),
            2,
            "named after its remote, and not a worktree"
        );
        assert_eq!(pick_main(&v, Some(&t.join("elsewhere"))), 1);
        assert_eq!(pick_main(&v, Some(&t.join("missing"))), 2);
        let mut newer = mk("b");
        newer.when = 200;
        assert_eq!(pick_main(&[mk("a"), newer.clone()], None), 1);
        assert_eq!(
            pick_main(&[mk("a"), mk("c")], None),
            0,
            "a tie keeps the first"
        );
        let mut no_remote = mk("z");
        no_remote.remote = None;
        no_remote.when = 300;
        assert_eq!(
            pick_main(&[mk("a"), no_remote], None),
            0,
            "a remote counts before age"
        );
    }

    #[test]
    fn each_state_and_its_words() {
        let t = tmpd("state");
        let main = copy(&t.join("main"));
        let with = |f: &dyn Fn(&mut Copy)| {
            let mut c = copy(&t.join("c"));
            f(&mut c);
            c
        };
        let s = |c: &Copy| state(c, &main);
        assert_eq!(s(&with(&|c| c.unpushed = 1)), State::Unpushed);
        assert_eq!(s(&with(&|c| c.unpushed_all = 1)), State::Unpushed);
        assert_eq!(
            s(&with(&|c| {
                c.unpushed_all = 1;
                c.worktree = true;
            })),
            State::Current,
            "a worktree's other branches are its clone's"
        );
        assert_eq!(s(&with(&|c| c.dirty = 1)), State::Dirty);
        assert_eq!(s(&with(&|c| c.stashes = 1)), State::Dirty);
        assert_eq!(s(&with(&|c| c.remote = None)), State::NoRemote);
        assert_eq!(s(&with(&|c| c.behind = 1)), State::Behind);
        assert_eq!(s(&with(&|_| {})), State::Current);
        assert_eq!(state(&main, &main), State::Current);
        // the words
        let l = |st, f: &dyn Fn(&mut Copy)| label(st, &with(f));
        assert_eq!(
            l(State::Unpushed, &|c| c.unpushed_all = 3),
            "3 unpushed commit(s) on other branches"
        );
        assert_eq!(
            l(State::Unpushed, &|c| c.unpushed = 2),
            "2 unpushed commit(s)"
        );
        assert_eq!(
            l(State::Dirty, &|c| {
                c.dirty = 1;
                c.changes.unstaged = 1;
                c.stashes = 2;
            }),
            "1 changed; 2 stash(es)"
        );
        assert_eq!(l(State::Dirty, &|c| c.stashes = 1), "1 stash(es)");
        assert_eq!(
            l(State::Behind, &|c| c.behind = 4),
            "4 commit(s) behind origin/main"
        );
        assert_eq!(
            l(State::Current, &|_| {}),
            "up to date with what was last fetched"
        );
        assert_eq!(l(State::NoRemote, &|_| {}), "no remote");
        assert!(l(State::Spare, &|_| {}).starts_with("spare"));
    }

    #[test]
    fn warnings_name_newer_work_a_main_copy_behind_and_unpushed_commits() {
        let t = tmpd("warn");
        let mut main = copy(&t.join("main"));
        main.behind = 1;
        let mut same_time = copy(&t.join("same"));
        same_time.when = main.when;
        let mut older = copy(&t.join("older"));
        older.when = main.when - 1;
        let mut one = copy(&t.join("one"));
        one.when = 0;
        one.unpushed = 1;
        let mut two = copy(&t.join("two"));
        two.when = 0;
        two.unpushed = 2;
        let g = Group {
            name: "g".into(),
            copies: vec![main.clone(), same_time, older, one, two],
        };
        let w = warnings(&g);
        assert!(
            w.iter()
                .any(|x| x.contains("newer work (012345678) is only in") && x.contains("same")),
            "{w:?}"
        );
        assert!(
            !w.iter()
                .any(|x| x.contains("/older") || x.contains("\\older")),
            "older work is not newer: {w:?}"
        );
        assert!(
            w.iter()
                .any(|x| x.contains("main copy's main is 1 commit behind origin/main")),
            "{w:?}"
        );
        assert!(
            w.iter()
                .any(|x| x.contains("one has 1 commit on no remote")),
            "{w:?}"
        );
        assert!(
            w.iter()
                .any(|x| x.contains("two has 2 commits on no remote")),
            "{w:?}"
        );
        main.behind = 3;
        let w = warnings(&Group {
            name: "g".into(),
            copies: vec![main.clone()],
        });
        assert_eq!(w, ["the main copy's main is 3 commits behind origin/main (last fetched): `pacwiz repos sync --apply`"]);
        main.behind = 0;
        assert!(warnings(&Group {
            name: "g".into(),
            copies: vec![main]
        })
        .is_empty());
    }

    #[test]
    fn copies_pushed_but_not_fetched_by_the_main_copy_are_counted() {
        if !git_ok() {
            return;
        }
        let t = tmpd("unseen");
        let origin = t.join("o.git");
        sh(&t, &["init", "-q", "--bare", origin.to_str().unwrap()]);
        let (a, b) = (t.join("a"), t.join("b"));
        sh(
            &t,
            &["clone", "-q", origin.to_str().unwrap(), a.to_str().unwrap()],
        );
        commit(&a, "x");
        sh(&a, &["push", "-q", "origin", "main"]);
        sh(
            &t,
            &["clone", "-q", origin.to_str().unwrap(), b.to_str().unwrap()],
        );
        commit(&b, "y");
        sh(&b, &["push", "-q", "origin", "main"]);
        let (ca, cb) = (read(&a).unwrap(), read(&b).unwrap());
        assert!(has(&b, &ca.head) && has(&a, &ca.head));
        assert!(!has(&a, &cb.head), "a has not fetched b's commit");
        let mut cb2 = cb.clone();
        cb2.when = ca.when.max(cb.when);
        let w = warnings(&Group {
            name: "g".into(),
            copies: vec![ca.clone(), cb2.clone()],
        });
        assert!(
            w.iter().any(|x| x.contains("1 other copy pushed commits")),
            "{w:?}"
        );
        let w = warnings(&Group {
            name: "g".into(),
            copies: vec![ca, cb2.clone(), cb2],
        });
        assert!(
            w.iter()
                .any(|x| x.contains("2 other copies pushed commits")),
            "{w:?}"
        );
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn the_report_lists_groups_with_more_than_one_copy_or_a_warning() {
        let t = tmpd("rep");
        let solo = Group {
            name: "solo".into(),
            copies: vec![copy(&t.join("s"))],
        };
        let (txt, js) = report(std::slice::from_ref(&solo), false);
        assert_eq!(txt, "no repository has more than one copy here\n");
        assert_eq!(js, json!([]));
        let (txt, js) = report(std::slice::from_ref(&solo), true);
        assert!(txt.starts_with("solo  (1 copies)\n  main "), "{txt}");
        assert_eq!(js[0]["copies"][0]["main"], true);
        let mut behind = copy(&t.join("b"));
        behind.behind = 1;
        let (txt, _) = report(
            &[Group {
                name: "w".into(),
                copies: vec![behind],
            }],
            false,
        );
        assert!(
            txt.contains("  ! the main copy's main is 1 commit behind"),
            "a warning lists a single copy: {txt}"
        );
        let mut wt = copy(&t.join("w2"));
        wt.worktree = true;
        let two = Group {
            name: "two".into(),
            copies: vec![copy(&t.join("m")), wt],
        };
        let (txt, js) = report(&[two], false);
        assert!(
            txt.contains("[main, worktree]") && txt.contains("\n       "),
            "{txt}"
        );
        assert_eq!(js[0]["copies"][1]["main"], false);
        assert_eq!(js[0]["copies"][1]["state"], "current");
    }

    #[test]
    fn a_bad_host_is_refused_before_ssh_and_a_failure_is_ssh_s_own_words() {
        let r = remote(&["-oProxyCommand=x".to_string()]);
        assert_eq!(r[0].1.as_ref().unwrap_err(), "not a host name");
        if crate::prov::on_path("ssh") {
            let r = remote(&["pacwiz-no-such-host.invalid".to_string()]);
            let e = r[0].1.as_ref().unwrap_err();
            assert!(!e.starts_with("not pacwiz output"), "{e}");
        }
    }

    #[test]
    fn across_machines_copies_meet_by_remote_without_a_root_and_ages_read_well() {
        let c = |when: i64, head: &str| json!({"path": "/p", "branch": "main", "head": head, "root": "", "remote": "github.com/o/p", "when": when});
        let base = 1_000_000;
        let (t, _) = across(&[
            (
                "a".into(),
                json!([{"name": "p", "copies": [c(base, "new")]}]),
            ),
            (
                "b".into(),
                json!([{"name": "p", "copies": [c(base - 48 * 3600, "b")]}]),
            ),
            (
                "c".into(),
                json!([{"name": "p", "copies": [c(base - 47 * 3600, "c")]}]),
            ),
            (
                "d".into(),
                json!([{"name": "p", "copies": [c(base - 30, "d")]}]),
            ),
        ]);
        assert!(t.contains("p  (on 4 machines)"), "{t}");
        assert!(
            t.contains("older by 2 days")
                && t.contains("older by 47 h")
                && t.contains("older by 1 min"),
            "{t}"
        );
    }

    #[test]
    fn options_before_the_git_command_are_skipped() {
        let c = |cmd: &str| hook_command(&json!({"tool_input": {"command": cmd}}).to_string());
        assert_eq!(c("git -c user.name=x push"), Some(true));
        assert_eq!(c("git --no-pager push"), Some(true));
        assert_eq!(c("/usr/bin/git commit -m x"), Some(false));
    }

    #[test]
    fn a_dry_sync_names_only_what_is_behind() {
        let t = tmpd("sync");
        let mut m = copy(&t.join("m"));
        assert!(sync(
            &[Group {
                name: "g".into(),
                copies: vec![m.clone()]
            }],
            false
        )
        .is_empty());
        m.behind = 2;
        let s = sync(
            &[Group {
                name: "g".into(),
                copies: vec![m.clone()],
            }],
            false,
        );
        assert_eq!(
            s,
            [format!(
                "would fast-forward {} main by 2",
                t.join("m").display()
            )]
        );
        m.default = None;
        assert!(sync(
            &[Group {
                name: "g".into(),
                copies: vec![m]
            }],
            false
        )
        .is_empty());
    }

    #[test]
    fn check_says_what_to_know_before_committing_or_pushing_here() {
        if !git_ok() {
            return;
        }
        let _g = ROOTS.lock().unwrap_or_else(|e| e.into_inner());
        let t = tmpd("check");
        let (origin, work, home) = (t.join("o.git"), t.join("work"), t.join("home"));
        std::fs::create_dir_all(&work).unwrap();
        sh(&t, &["init", "-q", "--bare", origin.to_str().unwrap()]);
        let seed = t.join("seed");
        sh(
            &t,
            &[
                "clone",
                "-q",
                origin.to_str().unwrap(),
                seed.to_str().unwrap(),
            ],
        );
        commit(&seed, "a");
        sh(&seed, &["push", "-q", "origin", "main"]);
        for n in ["proj", "other"] {
            sh(&work, &["clone", "-q", origin.to_str().unwrap(), n]);
        }
        commit(&seed, "b");
        sh(&seed, &["push", "-q", "origin", "main"]);
        let (proj, other) = (work.join("proj"), work.join("other"));
        sh(&other, &["fetch", "-q"]);
        commit(&other, "local");
        std::env::set_var("PACWIZ_REPO_ROOTS", work.to_str().unwrap());
        set_main(&home, &proj).unwrap();
        let p = check(&home, &other, true).unwrap();
        assert!(
            p.iter()
                .any(|x| x.starts_with("this is a copy; the main copy is")),
            "{p:?}"
        );
        assert!(
            p.iter()
                .any(|x| x.contains("main is 1 commit(s) behind origin/main")),
            "{p:?}"
        );
        assert!(
            !check(&home, &other, false)
                .unwrap()
                .iter()
                .any(|x| x.contains("behind")),
            "only a push asks"
        );
        let p = check(&home, &proj, false).unwrap();
        assert!(
            p.iter()
                .any(|x| x.contains("holds 1 commit(s) that are on no remote")),
            "{p:?}"
        );
        assert!(!p.iter().any(|x| x.starts_with("this is a copy")), "{p:?}");
        assert!(check(&home, &t, false).is_err(), "not a repository");
        std::env::remove_var("PACWIZ_REPO_ROOTS");
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn a_copy_whose_config_runs_programs_is_not_read() {
        for k in [
            "filter.x.clean",
            "filter.lfs.process",
            "core.fsmonitor",
            "core.hookspath",
            "core.sshcommand",
            "gpg.program",
            "gpg.ssh.program",
            "remote.origin.uploadpack",
            "diff.x.textconv",
            "merge.x.driver",
            "credential.helper",
            "credential.https://a.example.helper",
            "include.path",
            "includeif.gitdir:/x.path",
            "pager.log",
            "alias.st",
            "gpg.ssh.defaultkeycommand",
            "interactive.difffilter",
            "difftool.x.cmd",
            "mergetool.x.cmd",
        ] {
            assert!(risky_key(k), "{k}");
        }
        assert!(risky("submodule.a.update", "!sh -c x") && !risky("submodule.a.update", "rebase"));
        for k in [
            "core.bare",
            "remote.origin.url",
            "branch.main.remote",
            "filter.x.required",
            "user.name",
        ] {
            assert!(!risky_key(k), "{k}");
        }
        if !git_ok() {
            return;
        }
        let t = tmpd("hostile");
        let r = t.join("r");
        std::fs::create_dir_all(&r).unwrap();
        sh(&r, &["init", "-q"]);
        sh(&r, &["config", "user.email", "t@example.com"]);
        sh(&r, &["config", "user.name", "t"]);
        std::fs::write(r.join("a"), "1").unwrap();
        sh(&r, &["add", "a"]);
        sh(&r, &["commit", "-q", "-m", "a"]);
        assert!(
            runs_commands(&r).is_none() && read(&r).is_some(),
            "a plain copy is read"
        );
        let marker = t.join("ran");
        sh(
            &r,
            &[
                "config",
                "filter.x.clean",
                &format!("touch {}", marker.display()),
            ],
        );
        std::fs::write(r.join(".gitattributes"), "* filter=x\n").unwrap();
        std::fs::write(r.join("a"), "2").unwrap();
        assert_eq!(runs_commands(&r).as_deref(), Some("filter.x.clean"));
        assert!(read(&r).is_none());
        assert!(!marker.exists(), "the filter never ran");
        // the same in the worktree's own config
        sh(&r, &["config", "--unset", "filter.x.clean"]);
        assert!(runs_commands(&r).is_none());
        sh(&r, &["config", "extensions.worktreeConfig", "true"]);
        sh(
            &r,
            &[
                "config",
                "--worktree",
                "filter.x.clean",
                &format!("touch {}", marker.display()),
            ],
        );
        assert_eq!(runs_commands(&r).as_deref(), Some("filter.x.clean"));
        assert!(read(&r).is_none());
        assert!(!marker.exists(), "the filter never ran");
        let _ = std::fs::remove_dir_all(&t);
    }
    #[cfg(unix)]
    #[test]
    fn hooks_in_a_copy_never_run() {
        use std::os::unix::fs::PermissionsExt;
        if !git_ok() {
            return;
        }
        let t = tmpd("hooks");
        let r = t.join("r");
        std::fs::create_dir_all(&r).unwrap();
        sh(&r, &["init", "-q"]);
        sh(&r, &["config", "user.email", "t@example.com"]);
        sh(&r, &["config", "user.name", "t"]);
        std::fs::write(r.join("a"), "1").unwrap();
        sh(&r, &["add", "a"]);
        sh(&r, &["commit", "-q", "-m", "a"]);
        let marker = t.join("ran");
        for h in ["post-index-change", "reference-transaction", "post-merge"] {
            let f = r.join(".git/hooks").join(h);
            std::fs::write(
                &f,
                format!("#!/bin/sh\necho {h} >> '{}'\n", marker.display()),
            )
            .unwrap();
            std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        // a change to the file whose index entry status would refresh and write back
        std::fs::write(r.join("a"), "1").unwrap();
        assert!(read(&r).is_some());
        let _ = status_in(&r, std::time::Duration::from_secs(10));
        assert!(git(&r, &["update-ref", "refs/heads/x", "HEAD"]).is_some());
        assert!(
            !marker.exists(),
            "a hook ran: {:?}",
            std::fs::read_to_string(&marker)
        );
        // where the hooks are is still the repository's own folder (guard installs there)
        assert!(git_in(&r, &["rev-parse", "--git-path", "hooks"], false)
            .is_some_and(|h| h.ends_with("hooks") && h != "/dev/null"));
        let _ = std::fs::remove_dir_all(&t);
    }
}
