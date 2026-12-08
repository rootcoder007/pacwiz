//! Python and Node in the lab, next to R: each lab gets its own Python environment (lab/py, made
//! with uv when it is there, else python -m venv) and its own node_modules (lab/node). Code runs in
//! a new process per call, with the same time limit and record as R.

use crate::lab::{exec, Lab, Out};
use crate::prov::on_path;
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

pub const LANGS: &[&str] = &["r", "python", "node"];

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
    name_ok && ver_ok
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
    let ver_ok = ver.map_or(true, |v| {
        !v.is_empty()
            && v.bytes()
                .all(|c| c.is_ascii_alphanumeric() || b".^~<>=*+-x ".contains(&c))
            && !v.contains("..")
    });
    name_ok && ver_ok
}

fn py_dir(lab: &Lab) -> PathBuf {
    lab.dir.join("py")
}

fn py_exe(lab: &Lab) -> PathBuf {
    if cfg!(windows) {
        py_dir(lab).join("Scripts").join("python.exe")
    } else {
        py_dir(lab).join("bin").join("python")
    }
}

fn python() -> String {
    std::env::var("JARVIZ_PYTHON").unwrap_or_else(|_| {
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
        Command::new(python()).args(["-m", "venv"]).arg(&d).status()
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
        fs::write(
            &pj,
            r#"{"name":"jarviz-lab","private":true,"type":"module"}"#,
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
    let pj: Value = fs::read_to_string(node_dir(lab).join("package.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or(Value::Null);
    for name in pj["dependencies"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(k, _)| k)
    {
        let p: Value = fs::read_to_string(
            node_dir(lab)
                .join("node_modules")
                .join(name)
                .join("package.json"),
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
            if let Err(e) = ensure_py(lab) {
                return fail(e);
            }
            let n = lab.next_step();
            let f = lab.dir.join(format!("{n:03}-run.py"));
            let w = lab.dir.join(format!("{n:03}-run.wrap.py"));
            let pk = lab.dir.join(format!("{n:03}-run.pkgs"));
            if let Err(e) = fs::write(&f, code).and_then(|_| fs::write(&w, PY_WRAP)) {
                return fail(e.to_string());
            }
            let mut c = Command::new(py_exe(lab));
            c.arg("-I")
                .arg(&w)
                .arg(&f)
                .arg(&pk)
                .current_dir(&lab.dir)
                .env("PYTHONIOENCODING", "utf-8");
            let out = exec(&mut c, lab.timeout).unwrap_or_else(|e| fail(e.to_string()));
            let pkgs: Vec<String> = fs::read_to_string(&pk)
                .map(|s| s.lines().map(String::from).collect())
                .unwrap_or_default();
            lab.record(n, "run", &input, &out, pkgs);
            out
        }
        "node" => {
            if let Err(e) = ensure_node(lab) {
                return fail(e);
            }
            let n = lab.next_step();
            let f = node_dir(lab).join(format!("{n:03}-run.mjs"));
            if let Err(e) = fs::write(&f, code) {
                return fail(e.to_string());
            }
            let mut c = Command::new("node");
            c.arg(&f).current_dir(node_dir(lab));
            let out = exec(&mut c, lab.timeout).unwrap_or_else(|e| fail(e.to_string()));
            let v = node_versions(lab);
            lab.record(n, "run", &input, &out, v);
            out
        }
        other => fail(format!("unknown language {other:?}: use r, python or node")),
    }
}

/// Install a mixed list: pypi:NAME and npm:NAME here, the rest (CRAN, r-universe, GitHub) in R.
pub fn install(lab: &mut Lab, pkgs: &[String]) -> Out {
    let (mut py, mut js, mut r) = (vec![], vec![], vec![]);
    for p in pkgs {
        if let Some(x) = p.strip_prefix("pypi:") {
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
    let mut add = |o: Out| {
        all.status = if all.status != 0 {
            all.status
        } else {
            o.status
        };
        all.timed_out |= o.timed_out;
        all.secs += o.secs;
        all.stdout.push_str(&o.stdout);
        all.stderr.push_str(&o.stderr);
    };
    if !r.is_empty() {
        add(lab.install(&r));
    }
    if !py.is_empty() {
        add(match ensure_py(lab) {
            Err(e) => fail(e),
            Ok(()) => {
                let n = lab.next_step();
                let mut c = if on_path("uv") {
                    let mut c = Command::new("uv");
                    c.args(["pip", "install", "--python"]).arg(py_exe(lab));
                    c
                } else {
                    let mut c = Command::new(py_exe(lab));
                    c.args(["-m", "pip", "install", "--disable-pip-version-check"]);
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
        });
    }
    if !js.is_empty() {
        add(match ensure_node(lab) {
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
        });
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
        "node" => {
            if !valid_npm(pkg) {
                return fail(format!("not an npm package: {pkg:?}"));
            }
            let d = node_dir(lab).join("node_modules").join(pkg);
            let readme = ["README.md", "readme.md", "Readme.md", "README"]
                .iter()
                .find_map(|f| fs::read_to_string(d.join(f)).ok());
            match readme {
                Some(t) => Out { stdout: crate::lab::clip(&t, 30_000), ..Default::default() },
                None => fail(format!("{pkg} is not installed in this lab (install npm:{pkg} first), or has no README")),
            }
        }
        other => fail(format!("unknown language {other:?}")),
    }
}

/// npm registry search; PyPI has no search API, so a name is looked up exactly.
pub fn find(eco: &str, q: &str) -> Result<String, String> {
    let get = |url: &str| -> Result<Value, String> {
        ureq::get(url)
            .timeout(Duration::from_secs(20))
            .call()
            .map_err(|e| e.to_string())?
            .into_json()
            .map_err(|e| e.to_string())
    };
    match eco {
        "npm" => {
            let r: Value = ureq::get("https://registry.npmjs.org/-/v1/search")
                .query("text", q)
                .query("size", "12")
                .timeout(Duration::from_secs(20))
                .call()
                .map_err(|e| e.to_string())?
                .into_json()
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
        _ => Err(format!("unknown ecosystem {eco:?}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        std::env::temp_dir().join(format!("jarviz-test-poly-{tag}-{}", crate::lab::now_id()))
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
}
