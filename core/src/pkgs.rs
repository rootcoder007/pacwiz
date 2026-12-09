//! Installing where packages usually live (pacwiz add, and aye --here): each ecosystem's own
//! user-level place, never a system location and never root.
//!   R: the first writable R library (R_LIBS_USER is created if needed), your normal R settings
//!   pypi: the active virtualenv or conda environment; else pip --user (refused, with the way out,
//!         when the Python is managed by the system: PEP 668; pacwiz never forces past that)
//!   npm: npm install -g (your npm prefix)
//!   crates: cargo install (programs, into ~/.cargo/bin)
//!   go: go install (programs, into ~/go/bin)
//!   gem: gem install --user-install
//!   maven: ~/.m2/repository, the local Maven repository (mvn dependency:get, or the jar fetched
//!          straight into its place in the repository when Maven is missing)

use crate::lab::{exec, exec_live, install_code, progress, rscript, Out};
use crate::poly::{valid_crate, valid_gem, valid_gomod, valid_maven, valid_npm, valid_pypi};
use crate::prov::on_path;
use std::process::Command;
use std::time::Duration;

const LONG: Duration = Duration::from_secs(7200);

fn fail(m: String) -> Out {
    Out {
        status: 2,
        stderr: m,
        ..Default::default()
    }
}

fn merge(all: &mut Out, o: Out) {
    all.status = if all.status != 0 {
        all.status
    } else {
        o.status
    };
    all.timed_out |= o.timed_out;
    all.secs += o.secs;
    all.stdout.push_str(&o.stdout);
    all.stderr.push_str(&o.stderr);
}

/// R code's library expression: the first writable library, making R_LIBS_USER if needed.
pub const R_USER_LIB: &str = "local({ w <- .libPaths()[file.access(.libPaths(), 2) == 0]; if (!length(w)) { d <- Sys.getenv(\"R_LIBS_USER\"); dir.create(d, recursive = TRUE, showWarnings = FALSE); .libPaths(d); w <- d }; message(\"installing into \", w[1]); w[1] })";

fn run(mut c: Command, live: bool) -> Out {
    let f = if live {
        Some(progress as fn(&str) -> bool)
    } else {
        None
    };
    exec_live(&mut c, LONG, f).unwrap_or_else(|e| fail(e.to_string()))
}

/// The Python that "usual place" means: the active virtualenv, the active conda environment,
/// or python3 (then with --user).
fn user_python() -> (String, bool) {
    for var in ["VIRTUAL_ENV", "CONDA_PREFIX"] {
        if let Some(d) = std::env::var_os(var) {
            let p = std::path::Path::new(&d).join(if cfg!(windows) {
                "Scripts/python.exe"
            } else {
                "bin/python"
            });
            if p.exists() {
                return (p.to_string_lossy().into_owned(), false);
            }
        }
    }
    (
        if cfg!(windows) {
            "python".into()
        } else {
            "python3".into()
        },
        true,
    )
}

/// Install a mixed list into the usual places. Returns everything the installers printed.
pub fn add(pkgs: &[String], live: bool) -> Out {
    let mut by: std::collections::BTreeMap<&str, Vec<String>> = Default::default();
    for p in pkgs {
        let (k, name, ok) = match p.split_once(':') {
            Some(("pypi", x)) => ("pypi", x, valid_pypi(x)),
            Some(("npm", x)) => ("npm", x, valid_npm(x)),
            Some(("crates", x)) => ("crates", x, valid_crate(x)),
            Some(("go", x)) => ("go", x, valid_gomod(x)),
            Some(("gem", x)) => ("gem", x, valid_gem(x)),
            Some(("maven", x)) => ("maven", x, valid_maven(x)),
            _ => ("r", p.as_str(), true), // checked by install_code
        };
        if !ok {
            return fail(format!("not a valid {k} package: {p:?}"));
        }
        by.entry(k).or_default().push(name.to_string());
    }
    if by.is_empty() {
        return fail("no packages given".into());
    }
    let mut all = Out::default();
    for (k, list) in &by {
        let o = match *k {
            "r" => match install_code(R_USER_LIB, list) {
                Err(e) => fail(e),
                Ok(code) => {
                    let f =
                        std::env::temp_dir().join(format!("pacwiz-add-{}.R", crate::lab::now_id()));
                    if let Err(e) = std::fs::write(&f, code) {
                        fail(e.to_string())
                    } else {
                        let mut c = Command::new(rscript());
                        c.arg(&f);
                        let o = run(c, live);
                        let _ = std::fs::remove_file(f);
                        o
                    }
                }
            },
            "pypi" => {
                let (py, user) = user_python();
                // an environment made by uv has no pip inside: uv installs into it from outside
                // present is not enough: the named packages go to their newest (their
                // dependencies only as far as they need)
                let mut c = if !user && on_path("uv") {
                    let mut c = Command::new("uv");
                    c.args(["pip", "install", "--python", &py]);
                    for x in list {
                        let n = x
                            .split(|ch: char| "<>=!~[;@ ".contains(ch))
                            .next()
                            .unwrap_or(x);
                        c.args(["--upgrade-package", n]);
                    }
                    c
                } else {
                    let mut c = Command::new(&py);
                    c.args([
                        "-m",
                        "pip",
                        "install",
                        "--upgrade",
                        "--disable-pip-version-check",
                    ]);
                    if user {
                        c.arg("--user");
                    }
                    c
                };
                c.arg("--").args(list);
                let mut o = run(c, live);
                if o.stderr.contains("externally-managed-environment") {
                    o.stderr.push_str("\nThis Python is managed by your system, so pacwiz will not install into it. Activate a virtual environment (python3 -m venv .venv && . .venv/bin/activate, or uv venv) and run pacwiz add again.");
                }
                o
            }
            "npm" => {
                let mut c = Command::new(if cfg!(windows) { "npm.cmd" } else { "npm" });
                c.args(["install", "-g", "--no-audit", "--no-fund", "--"])
                    .args(list);
                run(c, live)
            }
            "crates" => {
                let mut o = Out::default();
                for x in list {
                    let (n, v) = x
                        .split_once('@')
                        .map_or((x.as_str(), None), |(a, b)| (a, Some(b)));
                    let mut c = Command::new("cargo");
                    c.args(["install", "--locked", n]);
                    if let Some(v) = v {
                        c.args(["--version", v]);
                    }
                    merge(&mut o, run(c, live));
                }
                if o.stderr.contains("there is nothing to install")
                    || o.stderr.contains("no binaries")
                {
                    o.stderr.push_str("\nThat crate is a library, not a program: use it inside a question (pacwiz aye), where the lab's cargo project gets it.");
                }
                o
            }
            "go" => {
                let mut o = Out::default();
                for x in list {
                    let mut c = Command::new("go");
                    c.args([
                        "install",
                        if x.contains('@') {
                            x.clone()
                        } else {
                            format!("{x}@latest")
                        }
                        .as_str(),
                    ]);
                    merge(&mut o, run(c, live));
                }
                o
            }
            "gem" => {
                let mut o = Out::default();
                for x in list {
                    let (n, v) = x
                        .split_once(':')
                        .map_or((x.as_str(), None), |(a, b)| (a, Some(b)));
                    let mut c = Command::new("gem");
                    c.args(["install", "--user-install", "--no-document", n]);
                    if let Some(v) = v {
                        c.args(["-v", v]);
                    }
                    merge(&mut o, run(c, live));
                }
                o
            }
            _ => {
                // maven: into ~/.m2/repository, where Maven looks first
                let mut o = Out::default();
                for x in list {
                    let p: Vec<&str> = x.split(':').collect();
                    if on_path("mvn") {
                        let mut c = Command::new(if cfg!(windows) { "mvn.cmd" } else { "mvn" });
                        c.args(["-q", "-B", "dependency:get", &format!("-Dartifact={x}")]);
                        merge(&mut o, run(c, live));
                    } else {
                        let home = std::env::var_os("HOME")
                            .or_else(|| std::env::var_os("USERPROFILE"))
                            .map(std::path::PathBuf::from)
                            .unwrap_or_default();
                        let dir = home
                            .join(".m2/repository")
                            .join(p[0].replace('.', "/"))
                            .join(p[1])
                            .join(p[2]);
                        let _ = std::fs::create_dir_all(&dir);
                        let jar = dir.join(format!("{}-{}.jar", p[1], p[2]));
                        let url = format!(
                            "https://repo1.maven.org/maven2/{}/{}/{}/{}-{}.jar",
                            p[0].replace('.', "/"),
                            p[1],
                            p[2],
                            p[1],
                            p[2]
                        );
                        let mut c = Command::new("curl");
                        c.args(["-fsSL", "-o"]).arg(&jar).arg(&url);
                        let mut r = exec(&mut c, LONG).unwrap_or_else(|e| fail(e.to_string()));
                        if r.status == 0 {
                            r.stdout.push_str(&format!("{x} -> {}\n(Maven is not installed: the jar alone, without its own dependencies)\n", jar.display()));
                        }
                        merge(&mut o, r);
                    }
                }
                o
            }
        };
        if !o.ok() {
            let h = crate::sys::hints(&format!("{}\n{}", o.stdout, o.stderr));
            if !h.is_empty() {
                let mut o2 = o;
                o2.stderr.push_str(&format!("\n{h}"));
                merge(&mut all, o2);
                continue;
            }
        }
        merge(&mut all, o);
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bad_names_never_reach_an_installer() {
        for bad in [
            "pypi:-e x",
            "npm:../x",
            "crates:a b",
            "go:fmt",
            "gem:-x",
            "maven:a:b",
            "x;rm -rf /",
        ] {
            assert_eq!(add(&[bad.to_string()], false).status, 2, "{bad}");
        }
        assert_eq!(add(&[], false).status, 2);
    }
}
