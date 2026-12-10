//! Python and Node in the lab, next to R: each lab gets its own Python environment (lab/py, made
//! with uv when it is there, else python -m venv) and its own node_modules (lab/node). Code runs in
//! a new process per call, with the same time limit and record as R.

use crate::lab::{exec, read_lab_file, write_lab_file, Lab, Out, SMALL_MAX};
use crate::prov::on_path;
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

pub const LANGS: &[&str] = &[
    "r",
    "python",
    "node",
    "typescript",
    "rust",
    "go",
    "ruby",
    "java",
];

fn fail(m: String) -> Out {
    Out {
        status: 2,
        stderr: m,
        ..Default::default()
    }
}

/// PyPI requirement: name with an optional ==, >=, <=, ~= or != version. No URLs, paths or options.
pub fn valid_pypi(s: &str) -> bool {
    let cut = s.find(['=', '>', '<', '~', '!']).unwrap_or(s.len());
    let (name, ver) = s.split_at(cut);
    // extras: name[extra,extra] (psycopg[binary], requests[socks])
    let (name, extras_ok) = match name.split_once('[') {
        Some((n, e)) => (
            n,
            e.strip_suffix(']').is_some_and(|e| {
                !e.is_empty()
                    && e.bytes()
                        .all(|c| c.is_ascii_alphanumeric() || b",._-".contains(&c))
            }),
        ),
        None => (name, true),
    };
    let name_ok = !name.is_empty()
        && name.len() <= 100
        && name.as_bytes()[0].is_ascii_alphanumeric()
        && name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
        && !name.contains("..");
    let ver_ok = ver.is_empty()
        || (["==", ">=", "<=", "~=", "!="]
            .iter()
            .any(|op| ver.starts_with(op))
            && ver.len() > 2
            && ver[2..]
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b".*+-".contains(&c)));
    name_ok && extras_ok && ver_ok
}

/// npm package: name or @scope/name, lowercase, with an optional @version or tag. No URLs or paths.
pub fn valid_npm(s: &str) -> bool {
    let (name, ver) = match s.strip_prefix('@') {
        Some(rest) => match rest.split_once('@') {
            Some((n, v)) => (format!("@{n}"), Some(v)),
            None => (s.to_string(), None),
        },
        None => match s.split_once('@') {
            Some((n, v)) => (n.to_string(), Some(v)),
            None => (s.to_string(), None),
        },
    };
    let part = |p: &str| {
        !p.is_empty()
            && !p.starts_with('.')
            && !p.starts_with('-')
            && p.bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || b"._-~".contains(&c))
    };
    let name_ok = name.len() <= 214
        && match name.strip_prefix('@') {
            Some(sc) => sc.split_once('/').is_some_and(|(a, b)| part(a) && part(b)),
            None => part(&name),
        };
    let ver_ok = ver.is_none_or(|v| {
        !v.is_empty()
            && v.bytes()
                .all(|c| c.is_ascii_alphanumeric() || b".^~<>=*+-x ".contains(&c))
            && !v.contains("..")
    });
    name_ok && ver_ok
}

/// crates.io name with an optional @version requirement.
pub fn valid_crate(s: &str) -> bool {
    let (n, v) = s.split_once('@').map_or((s, None), |(a, b)| (a, Some(b)));
    !n.is_empty()
        && n.len() <= 64
        && n.as_bytes()[0].is_ascii_alphabetic()
        && n.bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
        && v.is_none_or(|v| {
            !v.is_empty()
                && v.bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b".^~=<>*+-".contains(&c))
        })
}

/// Go module path (a domain first, e.g. github.com/owner/repo) with an optional @version.
pub fn valid_gomod(s: &str) -> bool {
    let (m, v) = s.split_once('@').map_or((s, None), |(a, b)| (a, Some(b)));
    let parts: Vec<&str> = m.split('/').collect();
    parts.len() >= 2
        && parts[0].contains('.')
        && !m.contains("..")
        && parts.iter().all(|p| {
            !p.is_empty()
                && !p.starts_with('.')
                && !p.starts_with('-')
                && p.bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"._~-".contains(&c))
        })
        && v.is_none_or(|v| {
            !v.is_empty()
                && v.bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b".+-".contains(&c))
        })
}

/// RubyGems name with an optional :version.
pub fn valid_gem(s: &str) -> bool {
    let (n, v) = s.split_once(':').map_or((s, None), |(a, b)| (a, Some(b)));
    !n.is_empty()
        && n.len() <= 100
        && n.as_bytes()[0].is_ascii_alphanumeric()
        && n.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
        && v.is_none_or(|v| {
            !v.is_empty() && v.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'.')
        })
}

/// Maven coordinates group:artifact:version.
pub fn valid_maven(s: &str) -> bool {
    let p: Vec<&str> = s.split(':').collect();
    p.len() == 3
        && p.iter().all(|x| {
            !x.is_empty()
                && !x.starts_with('.')
                && !x.starts_with('-')
                && x.bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
                && !x.contains("..")
        })
}

fn sub(lab: &Lab, name: &str) -> PathBuf {
    lab.dir.join(name)
}

fn need(bin: &str, what: &str) -> Result<(), String> {
    if on_path(bin) {
        Ok(())
    } else {
        Err(format!("{bin} is not on PATH: install {what}"))
    }
}

fn ensure_rust(lab: &Lab) -> Result<PathBuf, String> {
    need("cargo", "Rust (https://rustup.rs)")?;
    let d = sub(lab, "rust");
    if !d.join("Cargo.toml").exists() {
        fs::create_dir_all(&d).map_err(|e| e.to_string())?;
        let st = Command::new("cargo")
            .args(["init", "--quiet", "--bin", "--name", "lab"])
            .current_dir(&d)
            .status()
            .map_err(|e| e.to_string())?;
        if !st.success() {
            return Err("cargo init failed".into());
        }
    }
    Ok(d)
}

fn ensure_go(lab: &Lab) -> Result<PathBuf, String> {
    need("go", "Go (https://go.dev/dl)")?;
    let d = sub(lab, "go");
    if !d.join("go.mod").exists() {
        fs::create_dir_all(&d).map_err(|e| e.to_string())?;
        let st = Command::new("go")
            .args(["mod", "init", "lab"])
            .current_dir(&d)
            .output()
            .map_err(|e| e.to_string())?;
        if !st.status.success() {
            return Err("go mod init failed".into());
        }
    }
    Ok(d)
}

fn ensure_dir(lab: &Lab, name: &str, bin: &str, what: &str) -> Result<PathBuf, String> {
    need(bin, what)?;
    let d = sub(lab, name);
    fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d)
}

/// Up to 60 lines a lab tool prints. Sandboxed through exec: cargo, go and gem read the lab's
/// own config and plugins, which the model's code can write.
fn lines_of(mut c: Command) -> Vec<String> {
    exec(&mut c, Duration::from_secs(120))
        .map(|o| {
            o.stdout
                .lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty())
                .take(60)
                .collect()
        })
        .unwrap_or_default()
}

fn java_jars(d: &std::path::Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(d.join("lib"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".jar"))
        .collect();
    v.sort();
    v
}

const POM_HEAD: &str = "<project xmlns=\"http://maven.apache.org/POM/4.0.0\"><modelVersion>4.0.0</modelVersion><groupId>lab</groupId><artifactId>lab</artifactId><version>0</version><dependencies>\n";

fn py_dir(lab: &Lab) -> PathBuf {
    lab.dir.join("py")
}

/// Is this Python module importable in the lab's environment?
pub fn has_py(lab: &Lab, module: &str) -> bool {
    // a module name only: it goes into Python code
    let name_ok = !module.is_empty()
        && module.split('.').all(|p| {
            p.chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
                && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        });
    // the lab's python is the model's to replace: run it as the model's code runs (CWE-653)
    name_ok
        && py_exe(lab).exists()
        && exec(
            Command::new(py_exe(lab)).args(["-I", "-c", &format!("import {module}")]),
            Duration::from_secs(60),
        )
        .is_ok_and(|o| o.ok())
}

pub fn py_exe(lab: &Lab) -> PathBuf {
    if cfg!(windows) {
        py_dir(lab).join("Scripts").join("python.exe")
    } else {
        py_dir(lab).join("bin").join("python")
    }
}

fn python() -> String {
    std::env::var("PACWIZ_PYTHON").unwrap_or_else(|_| {
        if cfg!(windows) {
            "python".into()
        } else {
            "python3".into()
        }
    })
}

/// Make the lab's Python environment once.
fn ensure_py(lab: &Lab) -> Result<(), String> {
    if py_exe(lab).exists() {
        return Ok(());
    }
    let d = py_dir(lab);
    let st = if on_path("uv") {
        Command::new("uv").args(["venv", "-q"]).arg(&d).status()
    } else {
        let full = Command::new(python())
            .args(["-m", "venv"])
            .arg(&d)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        if full.as_ref().is_ok_and(|s| s.success()) {
            full
        } else {
            // Debian and Ubuntu ship python3 without ensurepip (python3-venv is a package of its
            // own): an environment without pip still runs code; installs then need uv or pip
            let _ = std::fs::remove_dir_all(&d);
            Command::new(python())
                .args(["-m", "venv", "--without-pip"])
                .arg(&d)
                .status()
        }
    };
    match st {
        Ok(s) if s.success() => Ok(()),
        _ => Err(format!(
            "cannot make a Python environment (install uv, or {} with venv)",
            python()
        )),
    }
}

fn node_dir(lab: &Lab) -> PathBuf {
    lab.dir.join("node")
}

fn ensure_node(lab: &Lab) -> Result<(), String> {
    let d = node_dir(lab);
    fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    let pj = d.join("package.json");
    if !pj.exists() {
        write_lab_file(
            &lab.dir,
            &pj,
            r#"{"name":"pacwiz-lab","private":true,"type":"module"}"#,
        )
        .map_err(|e| e.to_string())?;
    }
    if on_path("node") {
        Ok(())
    } else {
        Err("node is not on PATH (install Node.js)".into())
    }
}

/// Versions of the Python distributions the code imported, and of everything in the node lab.
const PY_WRAP: &str = r#"import sys, runpy, json
try:
    runpy.run_path(sys.argv[1], run_name="__main__")
finally:
    try:
        import importlib.metadata as m
        top = {k.split(".")[0] for k in list(sys.modules)}
        pd = m.packages_distributions()
        seen = sorted({d for t in top for d in pd.get(t, [])})
        v = ["Python " + sys.version.split()[0]] + [f"{d} {m.version(d)}" for d in seen]
        open(sys.argv[2], "w").write("\n".join(v))
    except Exception:
        pass
"#;

fn node_versions(lab: &Lab) -> Vec<String> {
    let mut v = vec![];
    if let Ok(o) = Command::new("node").arg("--version").output() {
        v.push(format!(
            "node {}",
            String::from_utf8_lossy(&o.stdout).trim()
        ));
    }
    let pj: Value = read_lab_file(&lab.dir, &node_dir(lab).join("package.json"), SMALL_MAX)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or(Value::Null);
    for name in pj["dependencies"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(k, _)| k)
    {
        // the lab's package.json is the model's to write: a name is one folder, or @scope/one,
        // never .. or a path out of node_modules (read_lab_file refuses links on the way)
        let parts: Vec<&str> = name.split('/').collect();
        let ok = match parts[..] {
            [n] => !n.starts_with('@'),
            [s, n] => s.len() > 1 && s.starts_with('@') && !n.starts_with('@'),
            _ => false,
        } && parts
            .iter()
            .all(|p| !p.is_empty() && *p != "." && *p != ".." && !p.contains(['\\', ':']));
        if !ok {
            continue;
        }
        let p: Value = read_lab_file(
            &lab.dir,
            &node_dir(lab)
                .join("node_modules")
                .join(name)
                .join("package.json"),
            SMALL_MAX,
        )
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or(Value::Null);
        v.push(format!("{name} {}", p["version"].as_str().unwrap_or("?")));
    }
    v
}

/// Run code in a language; R goes to Lab::run_r.
pub fn run(lab: &mut Lab, lang: &str, code: &str) -> Out {
    let input = json!({"code": code, "lang": lang});
    match lang {
        "" | "r" => lab.run_r("run", code, &json!({"code": code})),
        "python" => {
            if !lab.here {
                if let Err(e) = ensure_py(lab) {
                    return fail(e);
                }
            }
            let n = lab.next_step();
            let f = lab.dir.join(format!("{n:03}-run.py"));
            let w = lab.dir.join(format!("{n:03}-run.wrap.py"));
            let pk = lab.dir.join(format!("{n:03}-run.pkgs"));
            if let Err(e) = write_lab_file(&lab.dir, &f, code)
                .and_then(|_| write_lab_file(&lab.dir, &w, PY_WRAP))
            {
                return fail(e.to_string());
            }
            let mut c = if lab.here {
                // your own Python: the active virtualenv or conda environment, else python3
                let py = ["VIRTUAL_ENV", "CONDA_PREFIX"]
                    .iter()
                    .filter_map(std::env::var_os)
                    .map(|d| {
                        PathBuf::from(d).join(if cfg!(windows) {
                            "Scripts/python.exe"
                        } else {
                            "bin/python"
                        })
                    })
                    .find(|p| p.exists())
                    .unwrap_or_else(|| PathBuf::from(python()));
                let mut c = Command::new(py);
                c.arg(&w)
                    .arg(&f)
                    .arg(&pk)
                    .current_dir(std::env::current_dir().unwrap_or_else(|_| lab.dir.clone()));
                c
            } else {
                let mut c = Command::new(py_exe(lab));
                // -I ignores PYTHON* variables, so UTF-8 is asked for with -X: on Windows, piped
                // output is otherwise cp1252, and printing any other character stops the code
                c.args(["-I", "-X", "utf8"])
                    .arg(&w)
                    .arg(&f)
                    .arg(&pk)
                    .current_dir(&lab.dir);
                c
            };
            c.env("PYTHONIOENCODING", "utf-8").env("PYTHONUTF8", "1");
            let out = exec(&mut c, lab.timeout).unwrap_or_else(|e| fail(e.to_string()));
            let pkgs: Vec<String> = read_lab_file(&lab.dir, &pk, SMALL_MAX)
                .map(|s| s.lines().map(String::from).collect())
                .unwrap_or_default();
            lab.record(n, "run", &input, &out, pkgs);
            out
        }
        "node" | "typescript" => {
            if let Err(e) = ensure_node(lab) {
                return fail(e);
            }
            let n = lab.next_step();
            let ts = lang == "typescript";
            let f = node_dir(lab).join(format!("{n:03}-run.{}", if ts { "mts" } else { "mjs" }));
            if let Err(e) = write_lab_file(&lab.dir, &f, code) {
                return fail(e.to_string());
            }
            let mut c = Command::new("node");
            if ts {
                // Node runs TypeScript itself from 22.6 (types are stripped, not checked); the
                // flag is needed before 23.6 and accepted after
                c.args([
                    "--experimental-strip-types",
                    "--disable-warning=ExperimentalWarning",
                ]);
            }
            c.arg(&f).current_dir(node_dir(lab));
            let out = exec(&mut c, lab.timeout).unwrap_or_else(|e| fail(e.to_string()));
            let v = node_versions(lab);
            lab.record(n, "run", &input, &out, v);
            out
        }
        "rust" | "go" | "ruby" | "java" => {
            let (dir, file, cmd): (PathBuf, PathBuf, Vec<String>) = match lang {
                "rust" => match ensure_rust(lab) {
                    Ok(d) => (
                        d.clone(),
                        d.join("src").join("main.rs"),
                        vec!["cargo".into(), "run".into(), "--quiet".into()],
                    ),
                    Err(e) => return fail(e),
                },
                "go" => match ensure_go(lab) {
                    Ok(d) => (
                        d.clone(),
                        d.join("main.go"),
                        vec!["go".into(), "run".into(), ".".into()],
                    ),
                    Err(e) => return fail(e),
                },
                "ruby" => match ensure_dir(lab, "ruby", "ruby", "Ruby (https://www.ruby-lang.org)")
                {
                    Ok(d) => (
                        d.clone(),
                        d.join("main.rb"),
                        vec!["ruby".into(), "main.rb".into()],
                    ),
                    Err(e) => return fail(e),
                },
                _ => match ensure_dir(
                    lab,
                    "java",
                    "java",
                    "Java 11 or later (https://adoptium.net)",
                ) {
                    Ok(d) => {
                        let sep = if cfg!(windows) { ";" } else { ":" };
                        (
                            d.clone(),
                            d.join("Main.java"),
                            vec![
                                "java".into(),
                                "-cp".into(),
                                format!("lib/*{sep}."),
                                "Main.java".into(),
                            ],
                        )
                    }
                    Err(e) => return fail(e),
                },
            };
            // a Java snippet without a class gets one
            let body = if lang == "java" && !code.contains("class ") {
                format!("public class Main {{\n  public static void main(String[] args) throws Exception {{\n{code}\n  }}\n}}\n")
            } else {
                code.to_string()
            };
            let n = lab.next_step();
            let _ = crate::lab::make_dirs(&lab.dir, file.parent().unwrap_or(&dir));
            if let Err(e) = write_lab_file(&lab.dir, &file, &body) {
                return fail(e.to_string());
            }
            let _ = write_lab_file(
                &lab.dir,
                &lab.dir.join(format!(
                    "{n:03}-run.{}",
                    file.extension().and_then(|x| x.to_str()).unwrap_or("txt")
                )),
                &body,
            );
            if lang == "go" {
                let _ = exec(
                    Command::new("go")
                        .args(["mod", "tidy", "-e"])
                        .current_dir(&dir),
                    lab.timeout,
                );
            }
            let mut c = Command::new(&cmd[0]);
            c.args(&cmd[1..]).current_dir(&dir);
            if lang == "ruby" {
                c.env("GEM_HOME", dir.join("gems"))
                    .env("GEM_PATH", dir.join("gems"));
            }
            let out = exec(&mut c, lab.timeout).unwrap_or_else(|e| fail(e.to_string()));
            let v = versions(lab, lang);
            lab.record(n, "run", &input, &out, v);
            out
        }
        other => fail(format!(
            "unknown language {other:?}: use r, python, node, typescript, rust, go, ruby or java"
        )),
    }
}

/// What a lab has for a language, for the record.
fn versions(lab: &Lab, lang: &str) -> Vec<String> {
    match lang {
        "rust" => {
            let mut c = Command::new("cargo");
            c.args(["tree", "--depth", "1", "--prefix", "none", "--offline"])
                .current_dir(sub(lab, "rust"));
            lines_of(c)
        }
        "go" => {
            let mut c = Command::new("go");
            c.args(["list", "-m", "all"]).current_dir(sub(lab, "go"));
            lines_of(c)
        }
        "ruby" => {
            let mut c = Command::new("gem");
            c.args(["list", "--local"])
                .env("GEM_HOME", sub(lab, "ruby").join("gems"))
                .env("GEM_PATH", sub(lab, "ruby").join("gems"));
            lines_of(c)
        }
        "java" => java_jars(&sub(lab, "java")),
        _ => vec![],
    }
}

/// Install a mixed list: pypi:NAME and npm:NAME here, the rest (CRAN, r-universe, GitHub) in R.
pub fn install(lab: &mut Lab, pkgs: &[String]) -> Out {
    if lab.here {
        // where packages usually live (pacwiz add), recorded like any lab step
        let n = lab.next_step();
        let o = crate::pkgs::add(pkgs, lab.live);
        lab.record(
            n,
            "install",
            &json!({"pkgs": pkgs, "here": true}),
            &o,
            vec![],
        );
        return o;
    }
    let (mut py, mut js, mut r) = (vec![], vec![], vec![]);
    let (mut rs, mut gom, mut gems, mut mvn) = (vec![], vec![], vec![], vec![]);
    for p in pkgs {
        let bad = |what: &str| fail(format!("not {what}: {p:?}"));
        if let Some(x) = p.strip_prefix("crates:") {
            if !valid_crate(x) {
                return bad("a crate (crates:name or crates:name@version)");
            }
            rs.push(x.to_string());
        } else if let Some(x) = p.strip_prefix("go:") {
            if !valid_gomod(x) {
                return bad("a Go module (go:github.com/owner/repo[@version])");
            }
            gom.push(x.to_string());
        } else if let Some(x) = p.strip_prefix("gem:") {
            if !valid_gem(x) {
                return bad("a gem (gem:name or gem:name:version)");
            }
            gems.push(x.to_string());
        } else if let Some(x) = p.strip_prefix("maven:") {
            if !valid_maven(x) {
                return bad("Maven coordinates (maven:group:artifact:version)");
            }
            mvn.push(x.to_string());
        } else if let Some(x) = p.strip_prefix("pypi:") {
            if !valid_pypi(x) {
                return fail(format!("not a PyPI requirement: {p:?}"));
            }
            py.push(x.to_string());
        } else if let Some(x) = p.strip_prefix("npm:") {
            if !valid_npm(x) {
                return fail(format!("not an npm package: {p:?}"));
            }
            js.push(x.to_string());
        } else {
            r.push(p.clone());
        }
    }
    if pkgs.is_empty() {
        return fail("no packages given".into());
    }
    let mut all = Out::default();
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
    if !r.is_empty() {
        merge(&mut all, lab.install(&r));
    }
    if !py.is_empty() {
        merge(
            &mut all,
            match ensure_py(lab) {
                Err(e) => fail(e),
                // an environment made without pip (Debian, Ubuntu): installs need uv or the venv package
                Ok(())
                    if !on_path("uv")
                        && !exec(
                            Command::new(py_exe(lab)).args(["-m", "pip", "--version"]),
                            Duration::from_secs(60),
                        )
                        .is_ok_and(|o| o.ok()) =>
                {
                    fail("installing Python packages needs uv (https://docs.astral.sh/uv/) or pip in Python's venv (Debian, Ubuntu: apt install python3-venv)".into())
                }
                Ok(()) => {
                    let n = lab.next_step();
                    let mut c = if on_path("uv") {
                        let mut c = Command::new("uv");
                        c.args(["pip", "install", "--python"]).arg(py_exe(lab));
                        // an earlier step's older copy is not kept: the named packages, newest
                        for x in &py {
                            let n = x.split(|ch: char| "<>=!~[;@ ".contains(ch)).next().unwrap_or(x);
                            c.args(["--upgrade-package", n]);
                        }
                        c
                    } else {
                        let mut c = Command::new(py_exe(lab));
                        c.args(["-m", "pip", "install", "--upgrade", "--disable-pip-version-check"]);
                        c
                    };
                    c.arg("--").args(&py).current_dir(&lab.dir);
                    let o = exec(&mut c, lab.timeout.max(Duration::from_secs(600)))
                        .unwrap_or_else(|e| fail(e.to_string()));
                    lab.record(
                    n,
                    "install",
                    &json!({"pkgs": py.iter().map(|x| format!("pypi:{x}")).collect::<Vec<_>>()}),
                    &o,
                    vec![],
                );
                    o
                }
            },
        );
    }
    if !js.is_empty() {
        merge(
            &mut all,
            match ensure_node(lab) {
                Err(e) => fail(e),
                Ok(()) => {
                    let n = lab.next_step();
                    let npm = if cfg!(windows) { "npm.cmd" } else { "npm" };
                    let mut c = Command::new(npm);
                    c.args([
                        "install",
                        "--no-audit",
                        "--no-fund",
                        "--ignore-scripts",
                        "--",
                    ])
                    .args(&js)
                    .current_dir(node_dir(lab));
                    let o = exec(&mut c, lab.timeout.max(Duration::from_secs(600)))
                        .unwrap_or_else(|e| fail(e.to_string()));
                    let v = node_versions(lab);
                    lab.record(
                        n,
                        "install",
                        &json!({"pkgs": js.iter().map(|x| format!("npm:{x}")).collect::<Vec<_>>()}),
                        &o,
                        v,
                    );
                    o
                }
            },
        );
    }
    let step = |lab: &mut Lab,
                tag: &str,
                list: &[String],
                dir: Result<PathBuf, String>,
                mk: &dyn Fn(&std::path::Path, &str) -> Command|
     -> Out {
        let d = match dir {
            Ok(d) => d,
            Err(e) => return fail(e),
        };
        let n = lab.next_step();
        let mut o = Out::default();
        for x in list {
            let mut c = mk(&d, x);
            let r = exec(&mut c, lab.timeout.max(Duration::from_secs(900)))
                .unwrap_or_else(|e| fail(e.to_string()));
            o.status = if o.status != 0 { o.status } else { r.status };
            o.timed_out |= r.timed_out;
            o.secs += r.secs;
            o.stdout.push_str(&r.stdout);
            o.stderr.push_str(&r.stderr);
        }
        let lang = match tag {
            "crates" => "rust",
            "go" => "go",
            "gem" => "ruby",
            _ => "java",
        };
        let v = versions(lab, lang);
        lab.record(
            n,
            "install",
            &json!({"pkgs": list.iter().map(|x| format!("{tag}:{x}")).collect::<Vec<_>>()}),
            &o,
            v,
        );
        o
    };
    if !rs.is_empty() {
        let d = ensure_rust(lab);
        merge(
            &mut all,
            step(lab, "crates", &rs, d, &|d, x| {
                let mut c = Command::new("cargo");
                c.args(["add", "--quiet", "--", x]).current_dir(d);
                c
            }),
        );
    }
    if !gom.is_empty() {
        let d = ensure_go(lab);
        merge(
            &mut all,
            step(lab, "go", &gom, d, &|d, x| {
                let mut c = Command::new("go");
                c.args([
                    "get",
                    "--",
                    if x.contains('@') {
                        x.to_string()
                    } else {
                        format!("{x}@latest")
                    }
                    .as_str(),
                ])
                .current_dir(d);
                c
            }),
        );
    }
    if !gems.is_empty() {
        let d = ensure_dir(lab, "ruby", "gem", "Ruby (https://www.ruby-lang.org)");
        merge(
            &mut all,
            step(lab, "gem", &gems, d, &|d, x| {
                let (n, v) = x.split_once(':').map_or((x, None), |(a, b)| (a, Some(b)));
                let mut c = Command::new("gem");
                c.args(["install", "--no-document", "--install-dir"])
                    .arg(d.join("gems"))
                    .arg(n);
                if let Some(v) = v {
                    c.args(["-v", v]);
                }
                c.current_dir(d);
                c
            }),
        );
    }
    if !mvn.is_empty() {
        let d = ensure_dir(
            lab,
            "java",
            "java",
            "Java 11 or later (https://adoptium.net)",
        );
        if let Ok(dd) = &d {
            // the lab's pom lists every artifact so far; Maven copies them with their dependencies
            let pom = dd.join("pom.xml");
            let mut deps: Vec<String> = read_lab_file(&lab.dir, &dd.join("deps.txt"), SMALL_MAX)
                .map(|s| s.lines().map(String::from).collect())
                .unwrap_or_default();
            for x in &mvn {
                if !deps.contains(x) {
                    deps.push(x.clone());
                }
            }
            let _ = write_lab_file(&lab.dir, &dd.join("deps.txt"), deps.join("\n"));
            let body: String = deps
                .iter()
                .map(|g| {
                    let p: Vec<&str> = g.split(':').collect();
                    format!("<dependency><groupId>{}</groupId><artifactId>{}</artifactId><version>{}</version></dependency>\n", p[0], p[1], p[2])
                })
                .collect();
            let _ = write_lab_file(
                &lab.dir,
                &pom,
                format!("{POM_HEAD}{body}</dependencies></project>\n"),
            );
            let _ = crate::lab::make_dirs(&lab.dir, &dd.join("lib"));
        }
        if on_path("mvn") {
            merge(
                &mut all,
                step(lab, "maven", &["(all)".to_string()], d, &|d, _| {
                    let mut c = Command::new(if cfg!(windows) { "mvn.cmd" } else { "mvn" });
                    c.args([
                        "-q",
                        "-B",
                        "dependency:copy-dependencies",
                        "-DoutputDirectory=lib",
                    ])
                    .current_dir(d);
                    c
                }),
            );
        } else {
            // no Maven: fetch each jar from Maven Central directly (its own dependencies are not resolved)
            merge(
                &mut all,
                step(lab, "maven", &mvn, d, &|d, x| {
                    let p: Vec<&str> = x.split(':').collect();
                    let url = format!(
                        "https://repo1.maven.org/maven2/{}/{}/{}/{}-{}.jar",
                        p[0].replace('.', "/"),
                        p[1],
                        p[2],
                        p[1],
                        p[2]
                    );
                    let mut c = Command::new("curl");
                    c.args(["-fsSL", "-o"])
                        .arg(d.join("lib").join(format!("{}-{}.jar", p[1], p[2])))
                        .arg(url);
                    c
                }),
            );
            all.stderr.push_str("\n(note: Maven is not installed, so only these jars were fetched, without their own dependencies)");
        }
    }
    all
}

/// Documentation: pydoc for Python, the README for an npm package.
pub fn help(lab: &mut Lab, lang: &str, pkg: &str, topic: &str) -> Out {
    match lang {
        "python" => {
            let target = if topic.is_empty() {
                pkg.to_string()
            } else {
                format!("{pkg}.{topic}")
            };
            if !target
                .split('.')
                .all(|p| !p.is_empty() && p.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_'))
            {
                return fail(format!("not a Python name: {target:?}"));
            }
            if let Err(e) = ensure_py(lab) {
                return fail(e);
            }
            let mut c = Command::new(py_exe(lab));
            c.args(["-I", "-m", "pydoc", &target])
                .env("PAGER", "cat")
                .current_dir(&lab.dir);
            exec(&mut c, Duration::from_secs(60)).unwrap_or_else(|e| fail(e.to_string()))
        }
        "node" | "typescript" => {
            if !valid_npm(pkg) {
                return fail(format!("not an npm package: {pkg:?}"));
            }
            let d = node_dir(lab).join("node_modules").join(pkg);
            let readme = ["README.md", "readme.md", "Readme.md", "README"]
                .iter()
                .find_map(|f| read_lab_file(&lab.dir, &d.join(f), SMALL_MAX).ok());
            match readme {
                Some(t) => Out { stdout: crate::lab::clip(&t, 30_000), ..Default::default() },
                None => fail(format!("{pkg} is not installed in this lab (install npm:{pkg} first), or has no README")),
            }
        }
        "go" => {
            let target = if topic.is_empty() { pkg.to_string() } else { format!("{pkg}.{topic}") };
            // a leading - would be one of go doc's options
            if !target.bytes().all(|c| c.is_ascii_alphanumeric() || b"._/-".contains(&c)) || target.contains("..") || target.starts_with('-') {
                return fail(format!("not a Go package: {target:?}"));
            }
            match ensure_go(lab) {
                Err(e) => fail(e),
                Ok(d) => {
                    let mut c = Command::new("go");
                    c.args(["doc", "-all", &target]).current_dir(d);
                    exec(&mut c, Duration::from_secs(60)).unwrap_or_else(|e| fail(e.to_string()))
                }
            }
        }
        "rust" => Out { stdout: format!("Rust documentation is on https://docs.rs/{pkg} (install crates:{pkg}, then read it there or run cargo doc in the lab)."), ..Default::default() },
        "java" => Out { stdout: format!("Java documentation for Maven artifacts is on https://javadoc.io (search {pkg})."), ..Default::default() },
        "ruby" => Out { stdout: format!("Ruby documentation is on https://rubydoc.info/gems/{pkg}."), ..Default::default() },
        other => fail(format!("unknown language {other:?}")),
    }
}

/// What the registries say about packages the model wants to install: (missing, unusual).
/// A name a model makes up can be registered by someone else (slopsquatting), so a package that
/// does not exist is refused, and one that is new or little used needs the user's yes. CRAN is
/// reviewed by people; Go and Maven install from the paths given; those are not looked up. A
/// registry that cannot be reached says nothing (the install itself will fail or not).
pub fn vet(pkgs: &[String]) -> (Vec<String>, Vec<String>) {
    let (mut missing, mut odd) = (vec![], vec![]);
    for p in pkgs {
        match look(p) {
            Look::Missing => missing.push(p.clone()),
            Look::Odd(why) => odd.push(format!("{p} ({why})")),
            Look::Fine => {}
        }
    }
    (missing, odd)
}

enum Look {
    Fine,
    Odd(String),
    Missing,
}

/// The registry name, and the URL that describes the package.
fn registry_url(p: &str) -> Option<(&'static str, String)> {
    let enc = |n: &str| n.replace('/', "%2F");
    if let Some(x) = p.strip_prefix("pypi:") {
        let n = x.split(['=', '<', '>', '~', '!', '[']).next()?.trim();
        return Some(("pypi", format!("https://pypi.org/pypi/{n}/json")));
    }
    if let Some(x) = p.strip_prefix("npm:") {
        let n = match x.rfind('@') {
            Some(i) if i > 0 => &x[..i],
            _ => x,
        };
        return Some((
            "npm",
            format!("https://api.npmjs.org/downloads/point/last-week/{n}"),
        ));
    }
    if let Some(x) = p.strip_prefix("crates:") {
        let n = x.split('@').next()?;
        return Some((
            "crates",
            format!("https://crates.io/api/v1/crates/{}", enc(n)),
        ));
    }
    if let Some(x) = p.strip_prefix("gem:") {
        let n = x.split(':').next()?;
        return Some((
            "gem",
            format!("https://rubygems.org/api/v1/gems/{}.json", enc(n)),
        ));
    }
    None
}

fn look(p: &str) -> Look {
    // tests only: names that stand for a missing and an unusual package, without the network
    #[cfg(test)]
    match p {
        "test:missing" => return Look::Missing,
        "test:odd" => return Look::Odd("new".into()),
        _ => {}
    }
    let Some((reg, url)) = registry_url(p) else {
        return Look::Fine;
    };
    let r = ureq::get(&url)
        .header(
            "User-Agent",
            concat!(
                "pacwiz/",
                env!("PACWIZ_VERSION"),
                " (https://pacwiz.crimlab.dev)"
            ),
        )
        .config()
        .timeout_global(Some(Duration::from_secs(15)))
        .build()
        .call();
    let v: Value = match r {
        Ok(r) => match r.into_body().read_json() {
            Ok(v) => v,
            Err(_) => return Look::Fine,
        },
        Err(ureq::Error::StatusCode(404)) => return Look::Missing,
        Err(_) => return Look::Fine,
    };
    match judge(reg, &v, now_days()) {
        Some(why) => Look::Odd(why),
        None => Look::Fine,
    }
}

/// Days since 1970 for a date that starts YYYY-MM-DD.
fn days(iso: &str) -> Option<i64> {
    let y: i64 = iso.get(0..4)?.parse().ok()?;
    let m: i64 = iso.get(5..7)?.parse().ok()?;
    let d: i64 = iso.get(8..10)?.parse().ok()?;
    // civil to days (Howard Hinnant's algorithm)
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146097 + doe - 719468)
}

fn now_days() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64 / 86400)
        .unwrap_or(0)
}

/// Why a package is unusual (new or little used), from its registry record; None when it is not.
fn judge(reg: &str, v: &Value, today: i64) -> Option<String> {
    const NEW_DAYS: i64 = 30;
    let young = |first: Option<i64>| {
        first
            .filter(|f| today - f < NEW_DAYS)
            .map(|f| format!("first published {} days ago", today - f))
    };
    let few = |n: Option<u64>, low: u64, per: &str| {
        n.filter(|&n| n < low)
            .map(|n| format!("{n} downloads{per}"))
    };
    match reg {
        "pypi" => {
            // the oldest file of any release
            let first = v["releases"]
                .as_object()?
                .values()
                .flat_map(|fs| fs.as_array().into_iter().flatten())
                .filter_map(|f| f["upload_time_iso_8601"].as_str().and_then(days))
                .min();
            young(first)
        }
        "npm" => few(v["downloads"].as_u64(), 500, " last week"),
        "crates" => young(v["crate"]["created_at"].as_str().and_then(days))
            .or_else(|| few(v["crate"]["downloads"].as_u64(), 1000, " in all")),
        "gem" => few(v["downloads"].as_u64(), 1000, " in all"),
        _ => None,
    }
}

/// npm registry search; PyPI has no search API, so a name is looked up exactly.
pub fn find(eco: &str, q: &str) -> Result<String, String> {
    let get = |url: &str| -> Result<Value, String> {
        ureq::get(url)
            .config()
            .timeout_global(Some(Duration::from_secs(20)))
            .build()
            .call()
            .map_err(|e| e.to_string())?
            .into_body()
            .read_json()
            .map_err(|e| e.to_string())
    };
    match eco {
        "npm" => {
            let r: Value = ureq::get("https://registry.npmjs.org/-/v1/search")
                .query("text", q)
                .query("size", "12")
                .config()
                .timeout_global(Some(Duration::from_secs(20)))
                .build()
                .call()
                .map_err(|e| e.to_string())?
                .into_body()
                .read_json()
                .map_err(|e| e.to_string())?;
            let mut out = String::new();
            for o in r["objects"].as_array().into_iter().flatten() {
                let p = &o["package"];
                out.push_str(&format!(
                    "npm:{} {}: {}\n",
                    p["name"].as_str().unwrap_or("?"),
                    p["version"].as_str().unwrap_or(""),
                    p["description"]
                        .as_str()
                        .unwrap_or("")
                        .chars()
                        .take(140)
                        .collect::<String>()
                ));
            }
            Ok(if out.is_empty() {
                "no packages found".into()
            } else {
                out
            })
        }
        "pypi" => {
            let name: String = q
                .trim()
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || "._-".contains(*c))
                .collect();
            if name.is_empty() {
                return Err("give a package name: PyPI has no search API".into());
            }
            match get(&format!("https://pypi.org/pypi/{name}/json")) {
                Ok(v) => Ok(format!(
                    "pypi:{} {}: {}\n(PyPI has no search API: this is an exact name lookup)",
                    v["info"]["name"].as_str().unwrap_or(&name),
                    v["info"]["version"].as_str().unwrap_or(""),
                    v["info"]["summary"].as_str().unwrap_or("")
                )),
                Err(_) => Ok(format!(
                    "no PyPI package named {name:?} (PyPI has no search API: give an exact name)"
                )),
            }
        }
        "crates" => {
            let r: Value = ureq::get("https://crates.io/api/v1/crates")
                .header("User-Agent", "pacwiz")
                .query("q", q)
                .query("per_page", "12")
                .config()
                .timeout_global(Some(Duration::from_secs(20)))
                .build()
                .call()
                .map_err(|e| e.to_string())?
                .into_body()
                .read_json()
                .map_err(|e| e.to_string())?;
            let mut out = String::new();
            for c in r["crates"].as_array().into_iter().flatten() {
                out.push_str(&format!(
                    "crates:{} {}: {} [{} downloads]\n",
                    c["name"].as_str().unwrap_or("?"),
                    c["max_stable_version"].as_str().unwrap_or(""),
                    c["description"]
                        .as_str()
                        .unwrap_or("")
                        .trim()
                        .chars()
                        .take(140)
                        .collect::<String>(),
                    c["downloads"].as_u64().unwrap_or(0)
                ));
            }
            Ok(if out.is_empty() {
                "no crates found".into()
            } else {
                out
            })
        }
        "gems" => {
            let r: Value = ureq::get("https://rubygems.org/api/v1/search.json")
                .query("query", q)
                .config()
                .timeout_global(Some(Duration::from_secs(20)))
                .build()
                .call()
                .map_err(|e| e.to_string())?
                .into_body()
                .read_json()
                .map_err(|e| e.to_string())?;
            let mut out = String::new();
            for g in r.as_array().into_iter().flatten().take(12) {
                out.push_str(&format!(
                    "gem:{} {}: {}\n",
                    g["name"].as_str().unwrap_or("?"),
                    g["version"].as_str().unwrap_or(""),
                    g["info"]
                        .as_str()
                        .unwrap_or("")
                        .trim()
                        .chars()
                        .take(140)
                        .collect::<String>()
                ));
            }
            Ok(if out.is_empty() {
                "no gems found".into()
            } else {
                out
            })
        }
        "maven" => {
            let r: Value = ureq::get("https://search.maven.org/solrsearch/select")
                .query("q", q)
                .query("rows", "12")
                .query("wt", "json")
                .config()
                .timeout_global(Some(Duration::from_secs(20)))
                .build()
                .call()
                .map_err(|e| e.to_string())?
                .into_body()
                .read_json()
                .map_err(|e| e.to_string())?;
            let mut out = String::new();
            for d in r["response"]["docs"].as_array().into_iter().flatten() {
                out.push_str(&format!(
                    "maven:{}:{}:{}\n",
                    d["g"].as_str().unwrap_or("?"),
                    d["a"].as_str().unwrap_or("?"),
                    d["latestVersion"].as_str().unwrap_or("?")
                ));
            }
            Ok(if out.is_empty() {
                "no artifacts found".into()
            } else {
                out
            })
        }
        _ => Err(format!("unknown ecosystem {eco:?}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pypi_extras_are_requirements() {
        for ok in [
            "psycopg[binary]",
            "requests[socks,security]>=2.31",
            "a_b[x-y.z]==1.0",
        ] {
            assert!(valid_pypi(ok), "{ok}");
        }
        for bad in [
            "psycopg[binary",
            "psycopg[]",
            "x[a b]",
            "x[$(id)]",
            "[binary]",
        ] {
            assert!(!valid_pypi(bad), "{bad}");
        }
    }

    #[test]
    fn unusual_packages_are_named() {
        let today = days("2026-12-09").unwrap();
        assert_eq!(days("1970-01-01"), Some(0));
        assert_eq!(days("2000-03-01T12:00:00Z"), Some(11017));
        let pypi = |d: &str| json!({"releases": {"1.0": [{"upload_time_iso_8601": d}], "0.1": []}});
        assert!(judge("pypi", &pypi("2026-12-01T00:00:00Z"), today)
            .unwrap()
            .contains("8 days"));
        assert!(judge("pypi", &pypi("2019-05-01T00:00:00Z"), today).is_none());
        assert!(judge("npm", &json!({"downloads": 12}), today)
            .unwrap()
            .contains("12 downloads"));
        assert!(judge("npm", &json!({"downloads": 90000}), today).is_none());
        let cr = |d: &str, n: u64| json!({"crate": {"created_at": d, "downloads": n}});
        assert!(judge("crates", &cr("2026-11-30T00:00:00Z", 5_000_000), today).is_some());
        assert!(judge("crates", &cr("2018-01-01T00:00:00Z", 40), today)
            .unwrap()
            .contains("40 downloads"));
        assert!(judge("crates", &cr("2018-01-01T00:00:00Z", 900_000), today).is_none());
        assert!(judge("gem", &json!({"downloads": 3}), today).is_some());
        assert_eq!(
            registry_url("npm:@scope/pkg@1.2").unwrap().1,
            "https://api.npmjs.org/downloads/point/last-week/@scope/pkg"
        );
        assert_eq!(
            registry_url("pypi:requests==2.0").unwrap().1,
            "https://pypi.org/pypi/requests/json"
        );
        assert!(registry_url("fixest").is_none() && registry_url("go:github.com/a/b").is_none());
    }

    #[test]
    fn more_package_names() {
        for ok in ["serde", "serde@1", "tokio-util@^0.7"] {
            assert!(valid_crate(ok), "{ok}");
        }
        for bad in ["", "1x", "x y", "../x", "x@", "x@1;rm"] {
            assert!(!valid_crate(bad), "{bad}");
        }
        for ok in [
            "github.com/mark3labs/mcp-go",
            "golang.org/x/text@v0.20.0",
            "gonum.org/v1/gonum",
        ] {
            assert!(valid_gomod(ok), "{ok}");
        }
        for bad in [
            "fmt",
            "github.com/../x",
            "-x.com/y",
            "github.com/a b",
            "github.com/x@",
        ] {
            assert!(!valid_gomod(bad), "{bad}");
        }
        for ok in ["rake", "nokogiri:1.16.7", "ruby-openai"] {
            assert!(valid_gem(ok), "{ok}");
        }
        for bad in ["", "-x", "x;y", "x:"] {
            assert!(!valid_gem(bad), "{bad}");
        }
        for ok in [
            "com.google.code.gson:gson:2.11.0",
            "org.slf4j:slf4j-api:2.0.16",
        ] {
            assert!(valid_maven(ok), "{ok}");
        }
        for bad in ["gson", "a:b", "a:b:c:d", "a:../b:1", "a:b:-1"] {
            assert!(!valid_maven(bad), "{bad}");
        }
    }

    #[test]
    fn package_names() {
        for ok in [
            "numpy",
            "scikit-learn",
            "pandas==2.2.3",
            "zope.interface>=5",
            "a_b~=1.0",
        ] {
            assert!(valid_pypi(ok), "{ok}");
        }
        for bad in [
            "",
            "-e x",
            "git+https://x",
            "../x",
            "x y",
            "x==",
            "x;rm",
            "x @ file:///etc",
            "./x",
        ] {
            assert!(!valid_pypi(bad), "{bad}");
        }
        for ok in [
            "lodash",
            "@modelcontextprotocol/sdk",
            "ai@4",
            "@scope/x@^1.2.0",
            "left-pad@latest",
        ] {
            assert!(valid_npm(ok), "{ok}");
        }
        for bad in [
            "",
            "Lodash",
            "../x",
            "file:../x",
            "git+https://x",
            "@scope",
            "-x",
            ".x",
            "x@",
            "@a/b@1..2",
        ] {
            assert!(!valid_npm(bad), "{bad}");
        }
    }

    fn home(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!("pacwiz-test-poly-{tag}-{}", crate::lab::now_id()))
    }

    #[test]
    fn python_and_node_runs() {
        let h = home("run");
        let mut lab = Lab::new(&h, false).unwrap();
        if Command::new(python()).arg("--version").output().is_ok() {
            let o = run(
                &mut lab,
                "python",
                "import json\nprint(json.dumps({'x': 6 * 7}))",
            );
            assert!(o.ok() && o.stdout.contains("\"x\": 42"), "{o:?}");
            let e = run(&mut lab, "python", "raise ValueError('boom')");
            assert!(!e.ok() && e.stderr.contains("boom"));
        }
        if on_path("node") {
            let o = run(&mut lab, "node", "console.log(6 * 7)");
            assert!(o.ok() && o.stdout.trim() == "42", "{o:?}");
            let t = run(
                &mut lab,
                "typescript",
                "const n: number = 6 * 7;\nconsole.log(n);",
            );
            assert!(t.ok() && t.stdout.trim() == "42", "{t:?}");
        }
        assert_eq!(run(&mut lab, "cobol", "x").status, 2);
        let log = fs::read_to_string(lab.dir.join("log.jsonl")).unwrap_or_default();
        assert!(log.lines().all(|l| l.contains("\"step\"")));
        let _ = fs::remove_dir_all(h);
    }

    #[test]
    fn install_checks_names_first() {
        let h = home("inst");
        let mut lab = Lab::new(&h, true).unwrap();
        assert_eq!(install(&mut lab, &["pypi:-e x".into()]).status, 2);
        assert_eq!(install(&mut lab, &["npm:../evil".into()]).status, 2);
        assert!(!lab.dir.join("log.jsonl").exists());
        let _ = fs::remove_dir_all(h);
    }

    #[test]
    fn the_edges_of_new_and_little_used() {
        let today = days("2026-12-09").unwrap();
        let pypi = |d: &str| json!({"releases": {"1.0": [{"upload_time_iso_8601": d}]}});
        // 30 days old is no longer new; 29 is
        assert!(judge("pypi", &pypi("2026-11-09T00:00:00Z"), today).is_none());
        assert!(judge("pypi", &pypi("2026-11-10T00:00:00Z"), today)
            .unwrap()
            .contains("29 days"));
        // 500 downloads a week is enough for npm; 1000 in all for crates and gems
        assert!(judge("npm", &json!({"downloads": 500}), today).is_none());
        assert!(judge("npm", &json!({"downloads": 499}), today).is_some());
        let cr = |n: u64| json!({"crate": {"created_at": "2018-01-01T00:00:00Z", "downloads": n}});
        assert!(judge("crates", &cr(1000), today).is_none());
        assert!(judge("crates", &cr(999), today).is_some());
        assert!(judge("gem", &json!({"downloads": 1000}), today).is_none());
        assert!(judge("other", &json!({"downloads": 1}), today).is_none());
        // the months on each side of the leap day, and dates that are not dates
        assert_eq!(days("2000-02-29"), Some(11016));
        assert_eq!(days("2000-02-28"), Some(11015));
        assert_eq!(days("2024-03-01"), Some(19783));
        assert_eq!(days("2024-12-31"), Some(20088));
        assert_eq!(days("not a date"), None);
        let now = now_days();
        assert!(now > days("2026-01-01").unwrap() && now < days("2200-01-01").unwrap());
    }

    #[test]
    fn small_helpers() {
        assert_eq!(
            registry_url("npm:@scope/pkg").unwrap().1,
            "https://api.npmjs.org/downloads/point/last-week/@scope/pkg"
        );
        assert_eq!(
            registry_url("npm:left-pad@1").unwrap().1,
            "https://api.npmjs.org/downloads/point/last-week/left-pad"
        );
        assert_eq!(
            registry_url("crates:serde@1").unwrap(),
            ("crates", "https://crates.io/api/v1/crates/serde".into())
        );
        assert_eq!(
            registry_url("gem:rails:7").unwrap(),
            ("gem", "https://rubygems.org/api/v1/gems/rails.json".into())
        );
        assert!(valid_npm("lodash@4.17") && !valid_npm("lodash@1..2") && !valid_npm("lodash@"));
        assert_eq!(fail("why".into()).stderr, "why");
        assert_eq!(fail("why".into()).status, 2);
        let mut c = Command::new("printf");
        c.arg("  a  \n\n b\n");
        assert_eq!(lines_of(c), ["a", "b"]);
        let mut c = Command::new("sh");
        c.args([
            "-c",
            "i=0; while [ $i -lt 70 ]; do echo $i; i=$((i+1)); done",
        ]);
        assert_eq!(lines_of(c).len(), 60, "at most 60 lines");
        assert!(lines_of(Command::new("pacwiz-no-such-program")).is_empty());
        let d = std::env::temp_dir().join(format!("pacwiz-jars-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("lib")).unwrap();
        for f in ["b.jar", "a.jar", "x.txt"] {
            fs::write(d.join("lib").join(f), "").unwrap();
        }
        assert_eq!(java_jars(&d), ["a.jar", "b.jar"]);
        let _ = fs::remove_dir_all(&d);
        // nothing to look up: CRAN, Go and Maven are not asked
        assert_eq!(
            vet(&["fixest".into(), "go:github.com/a/b".into()]),
            (vec![], vec![])
        );
    }
}
