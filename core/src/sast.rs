//! `pacwiz vulns --code [DIR]`: your own code, read for vulnerabilities (Semgrep): the registry's
//! security rules for Python, Go, JavaScript, TypeScript, Java, Ruby, C#, Rust and C, and
//! pacwiz's own rules for R, Python and Go code that wraps a C crypto library (key and buffer
//! lengths, unchecked results; the class of flaw found in rmorie). Semgrep reads the code and runs
//! none of it. It is installed once into pacwiz's own folder from a hash-locked list (the one
//! pacwiz's CI uses), never into your Python.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

const REQS: &str = include_str!("../sast/requirements.txt");
const RULES: &str = include_str!("../sast/cwrap.yml");
const PACKS: [&str; 9] = [
    "p/python",
    "p/golang",
    "p/javascript",
    "p/typescript",
    "p/java",
    "p/ruby",
    "p/csharp",
    "p/rust",
    "p/c",
];

fn out(c: &mut Command) -> Result<std::process::Output, String> {
    c.output().map_err(|e| format!("{c:?}: {e}"))
}

/// Semgrep from pacwiz's folder, installed (again) when the locked list changes.
fn semgrep(home: &Path) -> Result<PathBuf, String> {
    let d = home.join("tools").join("semgrep");
    let venv = d.join("venv");
    let (bin, py) = if cfg!(windows) {
        (
            venv.join("Scripts/semgrep.exe"),
            venv.join("Scripts/python.exe"),
        )
    } else {
        (venv.join("bin/semgrep"), venv.join("bin/python"))
    };
    let lock = d.join("requirements.txt");
    if bin.exists() && std::fs::read_to_string(&lock).is_ok_and(|t| t == REQS) {
        return Ok(bin);
    }
    std::fs::create_dir_all(&d).map_err(|e| format!("{}: {e}", d.display()))?;
    let _ = std::fs::remove_dir_all(&venv);
    let want = d.join("requirements.want.txt");
    std::fs::write(&want, REQS).map_err(|e| e.to_string())?;
    eprintln!("pacwiz: installing Semgrep (once) into {}", d.display());
    // uv brings a Python 3.11 or later if there is none; else this machine's own
    let ok = if crate::prov::on_path("uv") {
        out(Command::new("uv")
            .args(["venv", "-q", "--python", ">=3.11"])
            .arg(&venv))?
        .status
        .success()
            && out(Command::new("uv")
                .args([
                    "pip",
                    "install",
                    "-q",
                    "--require-hashes",
                    "--no-deps",
                    "--python",
                ])
                .arg(&py)
                .arg("-r")
                .arg(&want))?
            .status
            .success()
    } else {
        let sys = if cfg!(windows) { "python" } else { "python3" };
        let v =
            out(Command::new(sys).args(["-c", "import sys; print(sys.version_info >= (3, 11))"]))?;
        if String::from_utf8_lossy(&v.stdout).trim() != "True" {
            return Err("Semgrep needs Python 3.11 or later (or uv, which brings one)".into());
        }
        out(Command::new(sys).args(["-m", "venv"]).arg(&venv))?
            .status
            .success()
            && out(Command::new(&py)
                .args([
                    "-m",
                    "pip",
                    "install",
                    "-q",
                    "--disable-pip-version-check",
                    "--require-hashes",
                    "--no-deps",
                    "-r",
                ])
                .arg(&want))?
            .status
            .success()
    };
    if !ok || !bin.exists() {
        let _ = std::fs::remove_dir_all(&venv);
        return Err("Semgrep did not install (see above)".into());
    }
    std::fs::rename(&want, &lock).map_err(|e| e.to_string())?;
    Ok(bin)
}

pub struct Finding {
    pub path: String,
    pub line: u64,
    pub rule: String,
    pub severity: String,
    pub message: String,
}

/// The findings in a Semgrep JSON report, and its errors.
pub fn read(v: &Value) -> (Vec<Finding>, Vec<String>) {
    let f = v["results"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|r| Finding {
            path: r["path"].as_str().unwrap_or("?").into(),
            line: r["start"]["line"].as_u64().unwrap_or(0),
            rule: r["check_id"].as_str().unwrap_or("?").into(),
            severity: r["extra"]["severity"].as_str().unwrap_or("?").into(),
            message: r["extra"]["message"]
                .as_str()
                .unwrap_or("")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" "),
        })
        .collect();
    let e = v["errors"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|e| e["level"].as_str() != Some("warn"))
        .map(|e| {
            e["message"]
                .as_str()
                .unwrap_or("?")
                .lines()
                .next()
                .unwrap_or("")
                .to_string()
        })
        .collect();
    (f, e)
}

/// `pacwiz vulns --code [DIR] [--json]`; the bool: something found.
pub fn cli(dir: &Path, json: bool) -> Result<(String, bool), String> {
    let home = crate::lab::home();
    let bin = semgrep(&home)?;
    let rules = home.join("tools").join("semgrep").join("cwrap.yml");
    std::fs::write(&rules, RULES).map_err(|e| e.to_string())?;
    let mut c = Command::new(&bin);
    c.args([
        "scan",
        "--metrics=off",
        "--json",
        "--quiet",
        "--severity",
        "ERROR",
        "--severity",
        "WARNING",
        "--config",
    ])
    .arg(&rules);
    for p in PACKS {
        c.args(["--config", p]);
    }
    let o = out(c.arg(dir))?;
    let v: Value = serde_json::from_slice(&o.stdout).map_err(|_| {
        format!(
            "Semgrep gave no report: {}",
            crate::lab::clip(String::from_utf8_lossy(&o.stderr).trim(), 1500)
        )
    })?;
    let (mut fs, errs) = read(&v);
    // Semgrep names a local file's rules after its path: pacwiz's own get their plain names
    for f in &mut fs {
        if let Some(i) = f.rule.find("cwrap-") {
            f.rule = f.rule[i..].to_string();
        }
    }
    if json {
        let j = serde_json::json!({"findings": fs.iter().map(|f| serde_json::json!({
            "path": f.path, "line": f.line, "rule": f.rule, "severity": f.severity, "message": f.message})).collect::<Vec<_>>(),
            "errors": errs});
        return Ok((
            serde_json::to_string_pretty(&j).unwrap_or_default(),
            !fs.is_empty(),
        ));
    }
    let mut s = format!(
        "{} finding{} in {} (Semgrep: the registry's security rules and pacwiz's rules for code wrapping C crypto)\n",
        fs.len(),
        if fs.len() == 1 { "" } else { "s" },
        dir.display()
    );
    for f in &fs {
        s += &format!(
            "\n{} {}:{}  {}\n    {}\n",
            f.severity, f.path, f.line, f.rule, f.message
        );
    }
    for e in &errs {
        s += &format!("\nnot read: {e}");
    }
    if fs.is_empty() {
        s += "\nNothing found. Rules find known patterns; a flaw no rule describes is not found.\n";
    } else {
        s +=
            "\nA false positive is marked in place: `nosemgrep: RULE -- the reason` on the line.\n";
    }
    Ok((s, !fs.is_empty()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_semgrep_report_is_read() {
        let v: Value = serde_json::from_str(r#"{"results": [{"check_id": "cwrap.r.key-length", "path": "R/k.R",
            "start": {"line": 7}, "extra": {"severity": "ERROR", "message": "the key's length\n  is not checked"}}],
            "errors": [{"level": "warn", "message": "skipped"}, {"level": "error", "message": "bad.py: syntax\nmore"}]}"#).unwrap();
        let (f, e) = read(&v);
        assert_eq!(
            (f[0].path.as_str(), f[0].line, f[0].severity.as_str()),
            ("R/k.R", 7, "ERROR")
        );
        assert_eq!(f[0].message, "the key's length is not checked");
        assert_eq!(e, ["bad.py: syntax"]);
        assert!(REQS.contains("semgrep==") && RULES.contains("rules:"));
    }
}
