//! A lab as an environment anyone can rebuild: `pacwiz export LAB [DIR]` writes the versions every
//! step loaded (renv.lock for R, requirements.txt for Python, package.json for Node), each step's
//! code in order, run.sh to run them, a Dockerfile with the same R and the same packages, and a
//! README. A reviewer gets the answer's code and the exact environment it ran in, without pacwiz.

use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// R's own packages: they come with R itself, at R's version, so they are not pinned.
const R_BASE: &[&str] = &[
    "base",
    "compiler",
    "datasets",
    "graphics",
    "grDevices",
    "grid",
    "methods",
    "parallel",
    "splines",
    "stats",
    "stats4",
    "tcltk",
    "tools",
    "utils",
];

#[derive(Default, Debug)]
pub struct Env {
    pub r: Option<String>,
    pub python: Option<String>,
    pub node: Option<String>,
    pub r_pkgs: BTreeMap<String, String>,
    pub py_pkgs: BTreeMap<String, String>,
    pub node_pkgs: BTreeMap<String, String>,
    /// (step, language, code)
    pub steps: Vec<(u64, String, String)>,
}

/// What the lab's steps loaded, from its log.
pub fn read(log: &str) -> Env {
    let mut e = Env::default();
    for v in log
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
    {
        if v["tool"] != "run" {
            continue;
        }
        let lang = v["input"]["lang"].as_str().unwrap_or("r").to_string();
        if let Some(code) = v["input"]["code"].as_str() {
            e.steps.push((
                v["step"].as_u64().unwrap_or(0),
                lang.clone(),
                code.to_string(),
            ));
        }
        if v["status"] != 0 {
            continue; // a step that failed proves nothing about the environment
        }
        for p in v["pkgs"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            let Some((name, ver)) = p.rsplit_once(' ') else {
                continue;
            };
            let (name, ver) = (name.trim().to_string(), ver.trim().to_string());
            match (lang.as_str(), name.as_str()) {
                ("r", "R") => e.r = Some(ver),
                ("r", n) if R_BASE.contains(&n) => {}
                ("r", _) => {
                    e.r_pkgs.insert(name, ver);
                }
                ("python", "Python") => e.python = Some(ver),
                ("python", _) => {
                    e.py_pkgs.insert(name, ver);
                }
                ("node" | "typescript", "node") => {
                    e.node = Some(ver.trim_start_matches('v').to_string())
                }
                ("node" | "typescript", _) => {
                    e.node_pkgs.insert(name, ver);
                }
                _ => {}
            }
        }
    }
    e.steps.sort_by_key(|s| s.0);
    e
}

fn ext(lang: &str) -> &'static str {
    match lang {
        "python" => "py",
        "node" => "mjs",
        "typescript" => "mts",
        "rust" => "rs",
        "go" => "go",
        "ruby" => "rb",
        "java" => "java",
        _ => "R",
    }
}

/// The files, by name, for an environment.
pub fn files(e: &Env, lab: &str) -> Vec<(String, String)> {
    let mut out = vec![];
    if e.r.is_some() || !e.r_pkgs.is_empty() {
        let pk: Map<String, Value> = e
            .r_pkgs
            .iter()
            .map(|(n, v)| (n.clone(), json!({"Package": n, "Version": v, "Source": "Repository", "Repository": "CRAN"})))
            .collect();
        let lock = json!({
            "R": {"Version": e.r.clone().unwrap_or_default(),
                  "Repositories": [{"Name": "CRAN", "URL": "https://cloud.r-project.org"}]},
            "Packages": pk,
        });
        out.push((
            "renv.lock".into(),
            serde_json::to_string_pretty(&lock).unwrap_or_default() + "\n",
        ));
    }
    if !e.py_pkgs.is_empty() {
        let r: String = e
            .py_pkgs
            .iter()
            .map(|(n, v)| format!("{n}=={v}\n"))
            .collect();
        out.push(("requirements.txt".into(), r));
    }
    if !e.node_pkgs.is_empty() {
        let deps: Map<String, Value> = e
            .node_pkgs
            .iter()
            .map(|(n, v)| (n.clone(), json!(v)))
            .collect();
        let pj = json!({"name": format!("pacwiz-lab-{lab}"), "private": true, "type": "module", "dependencies": deps});
        out.push((
            "package.json".into(),
            serde_json::to_string_pretty(&pj).unwrap_or_default() + "\n",
        ));
    }
    let mut run = String::from(
        "#!/bin/sh\n# The lab's steps, in the order they ran.\nset -e\ncd \"$(dirname \"$0\")\"\n",
    );
    for (n, lang, _) in &e.steps {
        let f = format!("steps/{n:03}.{}", ext(lang));
        let cmd = match lang.as_str() {
            "python" => format!("python3 {f}"),
            "node" => format!("node {f}"),
            "typescript" => format!("node --experimental-strip-types {f}"),
            "r" => format!("Rscript {f}"),
            other => format!("echo \"step {n} ({other}): run {f} with its own toolchain\""),
        };
        run.push_str(&format!("echo \"== step {n}\"\n{cmd} || echo \"(step {n} failed when it ran too, or fails here)\"\necho\n"));
    }
    out.push(("run.sh".into(), run));
    for (n, lang, code) in &e.steps {
        out.push((format!("steps/{n:03}.{}", ext(lang)), code.clone()));
    }
    let mut d = format!(
        "# The environment of pacwiz lab {lab}: the same R and the same package versions.\n#   docker build -t lab . && docker run --rm lab\nFROM rocker/r-ver:{}\nWORKDIR /lab\n",
        e.r.clone().unwrap_or_else(|| "latest".into())
    );
    let mut apt = vec![];
    if e.python.is_some() || !e.py_pkgs.is_empty() {
        apt.extend(["python3", "python3-venv"]);
    }
    if e.node.is_some() || !e.node_pkgs.is_empty() {
        apt.extend(["nodejs", "npm"]);
    }
    if !apt.is_empty() {
        d.push_str(&format!("RUN apt-get update && apt-get install -y --no-install-recommends {} && rm -rf /var/lib/apt/lists/*\n", apt.join(" ")));
    }
    d.push_str("COPY . .\n");
    if !e.r_pkgs.is_empty() {
        d.push_str("RUN Rscript -e 'install.packages(\"renv\"); renv::restore(lockfile = \"renv.lock\", prompt = FALSE)'\n");
    }
    if !e.py_pkgs.is_empty() {
        d.push_str("RUN python3 -m venv /venv && /venv/bin/pip install --no-cache-dir -r requirements.txt\nENV PATH=/venv/bin:$PATH\n");
    }
    if !e.node_pkgs.is_empty() {
        d.push_str("RUN npm install --no-audit --no-fund\n");
    }
    d.push_str("CMD [\"sh\", \"run.sh\"]\n");
    out.push(("Dockerfile".into(), d));
    let mut readme = format!(
        "# pacwiz lab {lab}\n\nThe code of every step this lab ran, in order, and the exact versions it loaded, to rebuild\nits environment without pacwiz.\n\n- With Docker: `docker build -t lab . && docker run --rm lab`\n- Without: R {}{}{}, the packages below, then `sh run.sh`.\n\n",
        e.r.clone().unwrap_or_else(|| "(not used)".into()),
        e.python.as_ref().map(|v| format!(", Python {v}")).unwrap_or_default(),
        e.node.as_ref().map(|v| format!(", Node {v}")).unwrap_or_default(),
    );
    for (title, m) in [
        ("R packages (renv.lock; renv::restore())", &e.r_pkgs),
        ("Python packages (requirements.txt)", &e.py_pkgs),
        ("Node packages (package.json)", &e.node_pkgs),
    ] {
        if !m.is_empty() {
            readme.push_str(&format!("## {title}\n\n"));
            for (n, v) in m {
                readme.push_str(&format!("- {n} {v}\n"));
            }
            readme.push('\n');
        }
    }
    readme.push_str("## Steps\n\n");
    for (n, lang, _) in &e.steps {
        readme.push_str(&format!(
            "- step {n}: `steps/{n:03}.{}` ({lang})\n",
            ext(lang)
        ));
    }
    if e.steps
        .iter()
        .any(|s| !matches!(s.1.as_str(), "r" | "python" | "node" | "typescript"))
    {
        readme.push_str("\nSteps in Rust, Go, Ruby or Java are copied, but their dependencies are not pinned here.\n");
    }
    out.push(("README.md".into(), readme));
    out
}

/// `pacwiz export LAB [DIR]`: LAB is a lab id or folder; DIR defaults to LAB/export.
pub fn cli(home: &Path, args: &[String]) -> Result<String, String> {
    let lab = args
        .first()
        .ok_or("pacwiz export LAB [DIR]: a lab id from `pacwiz labs`, or its folder")?;
    let dir: PathBuf = if Path::new(lab).join("log.jsonl").exists() {
        PathBuf::from(lab)
    } else {
        home.join("labs").join(lab)
    };
    let log =
        fs::read_to_string(dir.join("log.jsonl")).map_err(|e| format!("{}: {e}", dir.display()))?;
    let id = dir
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let out = args
        .get(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| dir.join("export"));
    let e = read(&log);
    if e.steps.is_empty() {
        return Err(format!("lab {id} ran no code: nothing to export"));
    }
    let fs_ = files(&e, &id);
    for (name, text) in &fs_ {
        let p = out.join(name);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::write(&p, text).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    Ok(format!(
        "{}: {} steps, {} R, {} Python and {} Node packages pinned\n  docker build -t lab {} && docker run --rm lab",
        out.display(),
        e.steps.len(),
        e.r_pkgs.len(),
        e.py_pkgs.len(),
        e.node_pkgs.len(),
        out.display()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lab_becomes_an_environment() {
        // log lines as pacwiz writes them (from real labs)
        let log = r#"{"input":{"code":"library(MASS); cat(6 * 7)"},"pkgs":["R 4.6.2","base 4.6.2","MASS 7.3-65","stats 4.6.2"],"status":0,"step":1,"tool":"run"}
{"input":{"code":"stop('x')"},"pkgs":["R 4.6.2","fake 9.9"],"status":1,"step":2,"tool":"run"}
{"input":{"code":"import numpy; print(1)","lang":"python"},"pkgs":["Python 3.13.14","numpy 2.3.1"],"status":0,"step":3,"tool":"run"}
{"input":{"code":"import lp from \"left-pad\"","lang":"node"},"pkgs":["node v26.13.1","left-pad 1.3.0"],"status":0,"step":4,"tool":"run"}
{"input":{"pkgs":["MASS"]},"pkgs":[],"status":0,"step":5,"tool":"install"}"#;
        let e = read(log);
        assert_eq!(e.r.as_deref(), Some("4.6.2"));
        assert_eq!(e.r_pkgs.get("MASS").map(String::as_str), Some("7.3-65"));
        assert!(!e.r_pkgs.contains_key("base") && !e.r_pkgs.contains_key("stats"));
        assert!(!e.r_pkgs.contains_key("fake"), "a failed step pins nothing");
        assert_eq!(e.py_pkgs.get("numpy").map(String::as_str), Some("2.3.1"));
        assert_eq!(e.node.as_deref(), Some("26.13.1"));
        assert_eq!(e.steps.len(), 4);
        let f: BTreeMap<String, String> = files(&e, "L").into_iter().collect();
        let lock: Value = serde_json::from_str(&f["renv.lock"]).unwrap();
        assert_eq!(lock["Packages"]["MASS"]["Version"], "7.3-65");
        assert_eq!(f["requirements.txt"], "numpy==2.3.1\n");
        assert!(f["package.json"].contains("\"left-pad\": \"1.3.0\""));
        assert!(
            f["Dockerfile"].contains("FROM rocker/r-ver:4.6.2")
                && f["Dockerfile"].contains("nodejs")
        );
        assert!(
            f["run.sh"].contains("Rscript steps/001.R")
                && f["run.sh"].contains("python3 steps/003.py")
        );
        assert_eq!(f["steps/004.mjs"], "import lp from \"left-pad\"");
    }
}
