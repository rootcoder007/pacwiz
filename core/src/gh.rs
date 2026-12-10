//! What you cloned or installed from GitHub (or any git remote) goes stale without a package
//! manager noticing: a clone you build from, an R package from remotes or pak, a pip install from
//! git+https, a cargo install --git. `pacwiz up` checks them as two more lines:
//! - git: the main clone of each project under your repository folders (the ones `pacwiz repos`
//!   searches), fetched, and how far behind their remote's default branch it is. --apply fast-forwards clean clones.
//! - github: packages whose install record names a git commit (R's Remote* fields, pip's
//!   direct_url.json, cargo's .crates2.json), compared with the newest commit on the remote.
//!   --apply reinstalls them from the remote.
//!
//! Everything read from those records is checked before it reaches a command line.

use crate::lab::{exec, Out};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

#[derive(Clone, Debug, PartialEq)]
pub enum Src {
    Clone(PathBuf),
    R {
        pkg: String,
        repo: String,
        refname: String,
    },
    Pip {
        dist: String,
        url: String,
        refname: String,
    },
    Cargo {
        krate: String,
        url: String,
    },
}

#[derive(Clone, Debug)]
pub struct Stale {
    pub src: Src,
    pub name: String,
    pub have: String,
    pub latest: String,
}

fn run(c: &mut Command, secs: u64) -> Out {
    exec(c, Duration::from_secs(secs)).unwrap_or_default()
}

fn git() -> Command {
    let mut c = Command::new("git");
    // no hooks on merge (a copy whose own config runs programs is not read at all:
    // repos::runs_commands)
    c.args([
        "-c",
        "core.fsmonitor=false",
        "-c",
        "protocol.ext.allow=never",
        "-c",
        &crate::repos::no_hooks(),
    ])
    // never wait for someone to type: no password prompt, no SSH host-key or passphrase prompt
    .env("GIT_TERMINAL_PROMPT", "0")
    .env("GCM_INTERACTIVE", "never")
    .env(
        "GIT_SSH_COMMAND",
        "ssh -o BatchMode=yes -o ConnectTimeout=10",
    );
    c
}

/// Plain names only: letters, digits and . _ - / (no spaces, quotes, options or `..`).
pub fn plain(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('-')
        && !s.contains("..")
        && s.len() <= 200
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || "._-/".contains(c))
}

/// An https git URL with nothing a shell or option parser could misread.
pub fn plain_url(u: &str) -> bool {
    u.starts_with("https://")
        && u.len() <= 300
        && u.chars()
            .all(|c| c.is_ascii_alphanumeric() || ":/._-~+@".contains(c))
}

/// The newest commit of `refname` (HEAD when empty) on a remote.
pub fn remote_head(url: &str, refname: &str) -> Option<String> {
    if !plain_url(url) || !(refname.is_empty() || plain(refname)) {
        return None;
    }
    let r = if refname.is_empty() { "HEAD" } else { refname };
    let o = run(git().args(["ls-remote", url, r]), 30);
    o.stdout
        .split_whitespace()
        .next()
        .map(String::from)
        .filter(|s| s.len() >= 7)
}

fn short(s: &str) -> String {
    s.chars().take(9).collect()
}

/// Is the clone in `d` behind its remote's default branch? Asks the remote for that branch's
/// newest commit (git ls-remote) instead of fetching, so a read-only check downloads nothing;
/// the count is exact when that commit is already here, and --apply fetches it otherwise.
fn behind(d: &Path) -> Option<Stale> {
    let c = crate::repos::read(d)?;
    let def = c.default.clone()?;
    let (remote, br) = def.split_once('/')?;
    let g = |args: &[&str], secs| run(git().arg("-C").arg(d).args(args), secs);
    let tip = g(&["ls-remote", remote, &format!("refs/heads/{br}")], 30)
        .stdout
        .split_whitespace()
        .next()?
        .to_string();
    let local = g(&["rev-parse", "--verify", "--quiet", br], 10)
        .stdout
        .trim()
        .to_string();
    if local.is_empty() || tip == local {
        return None;
    }
    let here = g(&["cat-file", "-e", &format!("{tip}^{{commit}}")], 10).status == 0;
    let latest = if here {
        if g(&["merge-base", "--is-ancestor", &tip, &local], 10).status == 0 {
            return None; // the local branch has everything the remote has
        }
        let n = g(&["rev-list", "--count", &format!("{local}..{tip}")], 10)
            .stdout
            .trim()
            .to_string();
        format!("{n} commit(s) behind {def}")
    } else {
        format!("behind {def}: new commits, not fetched yet (--apply fetches them)")
    };
    Some(Stale {
        src: Src::Clone(d.to_path_buf()),
        name: d.display().to_string(),
        have: format!("{} {}", c.branch, short(&c.head)),
        latest,
    })
}

/// Clones behind their remote (in parallel, eight at a time).
pub fn clones(roots: &[PathBuf]) -> Vec<Stale> {
    // the main copy of each project only: other copies are what `pacwiz repos` is for
    let dirs: Vec<PathBuf> =
        crate::repos::group(&crate::lab::home(), &crate::repos::scan(roots, 3))
            .into_iter()
            .map(|g| g.copies[0].path.clone())
            .collect();
    let mut out = vec![];
    for chunk in dirs.chunks(8) {
        let got: Vec<Option<Stale>> = std::thread::scope(|s| {
            let hs: Vec<_> = chunk
                .iter()
                .map(|d| {
                    s.spawn(move || {
                        if d.join(".git").is_file() {
                            return None; // a worktree: its main clone is checked
                        }
                        behind(d)
                    })
                })
                .collect();
            hs.into_iter().map(|h| h.join().ok().flatten()).collect()
        });
        out.extend(got.into_iter().flatten());
    }
    out
}

/// R packages installed from GitHub (remotes, pak, devtools) whose commit is not the newest.
pub fn r_packages() -> Vec<Stale> {
    if !crate::prov::on_path("Rscript") {
        return vec![];
    }
    let code = "ip <- installed.packages(fields = c('RemoteType','RemoteUsername','RemoteRepo','RemoteRef','RemoteSha')); \
                ip <- ip[!is.na(ip[, 'RemoteType']) & ip[, 'RemoteType'] == 'github', , drop = FALSE]; \
                for (i in seq_len(nrow(ip))) cat(ip[i, 'Package'], paste0(ip[i, 'RemoteUsername'], '/', ip[i, 'RemoteRepo']), \
                ifelse(is.na(ip[i, 'RemoteRef']), 'HEAD', ip[i, 'RemoteRef']), ip[i, 'RemoteSha'], sep = '\\t', fill = TRUE)";
    let o = run(Command::new("Rscript").args(["--vanilla", "-e", code]), 120);
    let rows: Vec<(String, String, String, String)> = o
        .stdout
        .lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').map(str::trim).collect();
            (f.len() == 4).then(|| {
                (
                    f[0].to_string(),
                    f[1].to_string(),
                    f[2].to_string(),
                    f[3].to_string(),
                )
            })
        })
        .filter(|(p, r, rf, _)| plain(p) && plain(r) && r.matches('/').count() == 1 && plain(rf))
        .collect();
    stale_of(rows, |(pkg, repo, refname, sha)| {
        let url = format!("https://github.com/{repo}");
        let rf = if refname == "HEAD" {
            ""
        } else {
            refname.as_str()
        };
        let new = remote_head(&url, rf)?;
        (!new.starts_with(sha.as_str()) && !sha.starts_with(new.as_str())).then(|| Stale {
            src: Src::R {
                pkg: pkg.clone(),
                repo: repo.clone(),
                refname: refname.clone(),
            },
            name: format!("R {pkg} ({repo})"),
            have: short(sha),
            latest: short(&new),
        })
    })
}

/// pip installs from git (PEP 610 direct_url.json) whose commit is not the newest.
pub fn pip_packages() -> Vec<Stale> {
    let py = if crate::prov::on_path("python3") {
        "python3"
    } else {
        "python"
    };
    if !crate::prov::on_path(py) {
        return vec![];
    }
    let code = "import json, importlib.metadata as m\n\
                for d in m.distributions():\n    \
                  t = d.read_text('direct_url.json')\n    \
                  if not t: continue\n    \
                  u = json.loads(t); v = u.get('vcs_info') or {}\n    \
                  if v.get('vcs') == 'git': print(d.metadata['Name'], u.get('url', ''), v.get('requested_revision') or 'HEAD', v.get('commit_id', ''), sep='\\t')";
    let o = run(Command::new(py).args(["-I", "-c", code]), 60);
    let rows: Vec<(String, String, String, String)> = o
        .stdout
        .lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').map(str::trim).collect();
            (f.len() == 4).then(|| {
                (
                    f[0].to_string(),
                    f[1].to_string(),
                    f[2].to_string(),
                    f[3].to_string(),
                )
            })
        })
        .filter(|(n, u, r, _)| plain(n) && plain_url(u) && plain(r))
        .collect();
    stale_of(rows, |(dist, url, refname, sha)| {
        let rf = if refname == "HEAD" {
            ""
        } else {
            refname.as_str()
        };
        let new = remote_head(url, rf)?;
        (new != *sha).then(|| Stale {
            src: Src::Pip {
                dist: dist.clone(),
                url: url.clone(),
                refname: refname.clone(),
            },
            name: format!("pip {dist}"),
            have: short(sha),
            latest: short(&new),
        })
    })
}

/// cargo install --git, from ~/.cargo/.crates2.json: "name version (git+URL?branch=b#sha)".
pub fn cargo_packages(home: &Path) -> Vec<Stale> {
    let Ok(s) = std::fs::read_to_string(home.join(".cargo").join(".crates2.json")) else {
        return vec![];
    };
    let v: serde_json::Value = serde_json::from_str(&s).unwrap_or_default();
    let rows: Vec<(String, String, String, String)> = v["installs"]
        .as_object()
        .map(|m| m.keys().filter_map(|k| parse_crate_key(k)).collect())
        .unwrap_or_default();
    stale_of(rows, |(krate, url, branch, sha)| {
        let new = remote_head(url, branch)?;
        (new != *sha).then(|| Stale {
            src: Src::Cargo {
                krate: krate.clone(),
                url: url.clone(),
            },
            name: format!("cargo {krate}"),
            have: short(sha),
            latest: short(&new),
        })
    })
}

/// "name version (git+https://host/x/y?branch=b#sha)" -> (name, url, branch, sha).
pub fn parse_crate_key(k: &str) -> Option<(String, String, String, String)> {
    let name = k.split_whitespace().next()?;
    let src = k.split_once("(git+")?.1.strip_suffix(')')?;
    let (rest, sha) = src.split_once('#')?;
    let (url, query) = rest.split_once('?').unwrap_or((rest, ""));
    let branch = query
        .split('&')
        .find_map(|q| q.strip_prefix("branch=").or_else(|| q.strip_prefix("tag=")))
        .unwrap_or("");
    (plain(name) && plain_url(url) && (branch.is_empty() || plain(branch)))
        .then(|| (name.into(), url.into(), branch.into(), sha.into()))
}

/// Check each row (in parallel, eight at a time).
fn stale_of<T: Sync>(rows: Vec<T>, f: impl Fn(&T) -> Option<Stale> + Sync) -> Vec<Stale> {
    let mut out = vec![];
    for chunk in rows.chunks(8) {
        let got: Vec<Option<Stale>> = std::thread::scope(|s| {
            let hs: Vec<_> = chunk.iter().map(|r| s.spawn(|| f(r))).collect();
            hs.into_iter().map(|h| h.join().ok().flatten()).collect()
        });
        out.extend(got.into_iter().flatten());
    }
    out
}

/// Bring one up to date. Ok(what was done) or Err(why not).
pub fn update(s: &Stale) -> Result<String, String> {
    let ok = |o: Out, what: String| {
        if o.status == 0 {
            Ok(what)
        } else {
            Err(format!(
                "{what} failed: {}",
                o.stderr.lines().last().unwrap_or("").trim()
            ))
        }
    };
    match &s.src {
        Src::Clone(d) => {
            let c = crate::repos::read(d).ok_or("no longer a repository")?;
            let def = c.default.clone().ok_or("no default branch on the remote")?;
            let local = def
                .split_once('/')
                .map_or(def.as_str(), |x| x.1)
                .to_string();
            if c.dirty > 0 || c.branch != local || c.ahead > 0 {
                return Err(format!(
                    "{}: not fast-forwarded (changed files, local commits, or {} not checked out)",
                    d.display(),
                    local
                ));
            }
            // the list asked the remote without fetching: fetch now, then fast-forward
            let remote = def.split_once('/').map_or("origin", |x| x.0);
            let f = run(
                git().arg("-C").arg(d).args(["fetch", "--quiet", remote]),
                300,
            );
            if f.status != 0 {
                return Err(format!(
                    "{}: fetch failed: {}",
                    d.display(),
                    f.stderr.trim()
                ));
            }
            ok(
                run(
                    git()
                        .arg("-C")
                        .arg(d)
                        .args(["merge", "--ff-only", "--quiet", &def]),
                    120,
                ),
                format!("{}: fast-forwarded to {def}", d.display()),
            )
        }
        Src::R { pkg, repo, refname } => {
            let target = if refname == "HEAD" {
                repo.clone()
            } else {
                format!("{repo}@{refname}")
            };
            let code = format!(
                "if (requireNamespace('pak', quietly = TRUE)) pak::pkg_install('{target}', ask = FALSE) else remotes::install_github('{target}', upgrade = 'never')"
            );
            ok(
                run(Command::new("Rscript").args(["-e", &code]), 1200),
                format!("R {pkg} from {target}"),
            )
        }
        Src::Pip { dist, url, refname } => {
            let py = if crate::prov::on_path("python3") {
                "python3"
            } else {
                "python"
            };
            let spec = if refname == "HEAD" {
                format!("git+{url}")
            } else {
                format!("git+{url}@{refname}")
            };
            ok(
                run(
                    Command::new(py).args(["-m", "pip", "install", "--quiet", "--upgrade", &spec]),
                    1200,
                ),
                format!("pip {dist} from {spec}"),
            )
        }
        Src::Cargo { krate, url } => ok(
            run(
                Command::new("cargo").args(["install", "--quiet", "--force", "--git", url, krate]),
                3600,
            ),
            format!("cargo {krate} from {url}"),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_records_are_checked() {
        assert!(plain("t2sde") && plain("owner/repo") && plain("v1.2.3"));
        for bad in ["", "-x", "a b", "a;b", "a'b", "../x", "$(x)"] {
            assert!(!plain(bad), "{bad:?}");
        }
        assert!(plain_url("https://github.com/rxrbln/t2sde"));
        for bad in [
            "http://x",
            "https://x/a b",
            "https://x/'a'",
            "file:///etc",
            "ext::sh -c x",
        ] {
            assert!(!plain_url(bad), "{bad:?}");
        }
        let k = "ripgrep 14.1.0 (git+https://github.com/BurntSushi/ripgrep?branch=master#abc1234)";
        assert_eq!(
            parse_crate_key(k).unwrap(),
            (
                "ripgrep".into(),
                "https://github.com/BurntSushi/ripgrep".into(),
                "master".into(),
                "abc1234".into()
            )
        );
        assert!(parse_crate_key(
            "serde 1.0.0 (registry+https://github.com/rust-lang/crates.io-index)"
        )
        .is_none());
    }

    /// A clone behind its remote is found and fast-forwarded; one with local changes is not.
    #[test]
    fn clones_behind_are_found_and_fast_forwarded() {
        if !crate::prov::on_path("git") {
            eprintln!("skip: no git");
            return;
        }
        let t = std::env::temp_dir().join(format!("pacwiz-gh-{}", crate::lab::now_id()));
        let sh = |d: &Path, a: &[&str]| {
            assert!(Command::new("git")
                .arg("-C")
                .arg(d)
                .args([
                    "-c",
                    "user.name=t",
                    "-c",
                    "user.email=t@t",
                    "-c",
                    "init.defaultBranch=main"
                ])
                .args(a)
                .output()
                .unwrap()
                .status
                .success());
        };
        let work = t.join("work");
        std::fs::create_dir_all(&work).unwrap();
        // two projects, each cloned once, each remote one commit ahead of its clone
        for (n, file) in [("t2sde", "a"), ("edited", "b")] {
            let origin = t.join(format!("{n}.git"));
            let seed = t.join(format!("{n}-seed"));
            sh(&t, &["init", "-q", "--bare", origin.to_str().unwrap()]);
            sh(
                &t,
                &[
                    "clone",
                    "-q",
                    origin.to_str().unwrap(),
                    seed.to_str().unwrap(),
                ],
            );
            std::fs::write(seed.join(file), n).unwrap();
            sh(&seed, &["add", file]);
            sh(&seed, &["commit", "-q", "-m", n]);
            sh(&seed, &["push", "-q", "origin", "main"]);
            sh(&work, &["clone", "-q", origin.to_str().unwrap(), n]);
            std::fs::write(seed.join("more"), "2").unwrap();
            sh(&seed, &["add", "more"]);
            sh(&seed, &["commit", "-q", "-m", "more"]);
            sh(&seed, &["push", "-q", "origin", "main"]);
        }
        std::fs::write(work.join("edited").join("b"), "changed").unwrap();
        let st = clones(std::slice::from_ref(&work));
        assert_eq!(st.len(), 2, "{st:?}");
        assert!(
            st.iter()
                .all(|s| s.latest.starts_with("behind origin/main: new commits")),
            "a read-only check fetches nothing: {st:?}"
        );
        let t2 = st.iter().find(|s| s.name.ends_with("t2sde")).unwrap();
        assert!(update(t2).unwrap().contains("fast-forwarded"));
        let ed = st.iter().find(|s| s.name.ends_with("edited")).unwrap();
        assert!(update(ed).is_err(), "changed files are left alone");
        assert!(clones(std::slice::from_ref(&work))
            .iter()
            .all(|s| s.name.ends_with("edited")));
        let _ = std::fs::remove_dir_all(&t);
    }
}
