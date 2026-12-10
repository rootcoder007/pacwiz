//! Known vulnerabilities in a project's dependencies: every resolved package (Rust, npm, R,
//! Python, Go) checked against OSV.dev, the open database that gathers GitHub's advisories, the
//! NVD's CVEs and each ecosystem's own (RustSec, PyPA, the npm and Go databases). For each: the
//! advisory and its CVE, how severe, its CWE, whether it allows running code (RCE), and the lowest
//! version that fixes it, with the command that installs that version. `--fix` runs them.
//!
//! What goes out: package names and versions, to api.osv.dev. Nothing about the code.

use crate::licenses::{deps, Dep};
use serde_json::{json, Value};
use std::path::Path;

/// OSV's name for an ecosystem.
fn osv_eco(eco: &str) -> Option<&'static str> {
    Some(match eco {
        "crates" => "crates.io",
        "npm" => "npm",
        "PyPI" => "PyPI",
        "R" => "CRAN",
        "Go" => "Go",
        "RubyGems" => "RubyGems",
        "NuGet" => "NuGet",
        _ => return None,
    })
}

/// Weaknesses that let an attacker run code (CWE): command and code injection, deserialisation,
/// template and expression injection, file inclusion, memory corruption that is commonly exploited.
const RCE_CWES: [&str; 13] = [
    "CWE-77", "CWE-78", "CWE-94", "CWE-95", "CWE-96", "CWE-98", "CWE-502", "CWE-917", "CWE-1336",
    "CWE-787", "CWE-416", "CWE-434", "CWE-829",
];

#[derive(Debug, Clone)]
pub struct Vuln {
    pub dep: Dep,
    pub id: String,
    pub cves: Vec<String>,
    pub summary: String,
    /// CRITICAL, HIGH, MODERATE, LOW, or unknown
    pub severity: String,
    pub cwes: Vec<String>,
    pub rce: bool,
    /// the lowest version above the one installed that fixes it
    pub fixed: Option<String>,
}

/// Versions compared by their numbers, segment by segment (1.10 after 1.9; 2.0.0-rc1 before 2.0.0).
pub fn newer(a: &str, b: &str) -> bool {
    fn parts(v: &str) -> (Vec<u64>, bool) {
        let v = v.trim_start_matches('v');
        let (core, pre) = match v.find(['-', '+']) {
            Some(i) => (&v[..i], v[i..].starts_with('-')),
            None => (v, false),
        };
        (
            core.split(['.', '_'])
                .map(|x| {
                    x.chars()
                        .take_while(char::is_ascii_digit)
                        .collect::<String>()
                        .parse()
                        .unwrap_or(0)
                })
                .collect(),
            pre,
        )
    }
    let ((mut x, xp), (mut y, yp)) = (parts(a), parts(b));
    let n = x.len().max(y.len());
    x.resize(n, 0);
    y.resize(n, 0);
    match x.cmp(&y) {
        std::cmp::Ordering::Greater => true,
        std::cmp::Ordering::Less => false,
        std::cmp::Ordering::Equal => yp && !xp,
    }
}

fn sev_rank(s: &str) -> u8 {
    match s {
        "CRITICAL" => 4,
        "HIGH" => 3,
        "MODERATE" | "MEDIUM" => 2,
        "LOW" => 1,
        _ => 0,
    }
}

/// What an OSV record says about one installed package.
pub fn read(dep: &Dep, v: &Value) -> Vuln {
    let cves: Vec<String> = v["aliases"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|a| a.as_str())
        .filter(|a| a.starts_with("CVE-"))
        .map(String::from)
        .collect();
    let cwes: Vec<String> = v["database_specific"]["cwe_ids"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| c.as_str().map(String::from))
        .collect();
    let mut severity = v["database_specific"]["severity"]
        .as_str()
        .unwrap_or("")
        .to_uppercase();
    if severity.is_empty() {
        // no rating: a CVSS vector that is network-reachable with high impact counts as HIGH
        let vec = v["severity"][0]["score"].as_str().unwrap_or("");
        severity = if vec.contains("AV:N") && (vec.contains("C:H") || vec.contains("I:H")) {
            "HIGH".into()
        } else if vec.is_empty() {
            "unknown".into()
        } else {
            "MODERATE".into()
        };
    }
    let text = format!(
        "{} {}",
        v["summary"].as_str().unwrap_or(""),
        v["details"].as_str().unwrap_or("")
    )
    .to_lowercase();
    let rce = cwes.iter().any(|c| RCE_CWES.contains(&c.as_str()))
        || [
            "remote code execution",
            "arbitrary code execution",
            "code injection",
            "command injection",
            "execute arbitrary",
        ]
        .iter()
        .any(|p| text.contains(p));
    // the fixed versions for this package, lowest first above the one installed
    let eco = osv_eco(dep.eco).unwrap_or("");
    let mut fixes: Vec<String> = v["affected"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|a| {
            a["package"]["ecosystem"] == eco
                && a["package"]["name"]
                    .as_str()
                    .is_some_and(|n| n.eq_ignore_ascii_case(&dep.name))
        })
        .flat_map(|a| a["ranges"].as_array().cloned().unwrap_or_default())
        .flat_map(|r| r["events"].as_array().cloned().unwrap_or_default())
        .filter_map(|e| e["fixed"].as_str().map(String::from))
        .filter(|f| newer(f, &dep.version))
        .collect();
    fixes.sort_by(|a, b| {
        if newer(a, b) {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Less
        }
    });
    Vuln {
        dep: dep.clone(),
        id: v["id"].as_str().unwrap_or("?").into(),
        cves,
        summary: v["summary"]
            .as_str()
            .unwrap_or("")
            .chars()
            .take(160)
            .collect(),
        severity,
        cwes,
        rce,
        fixed: fixes.into_iter().next(),
    }
}

/// The command that puts the fixed version in, for the project's own package manager.
pub fn fix_command(v: &Vuln, dir: &Path) -> Option<Vec<String>> {
    let f = v.fixed.as_ref()?;
    let n = &v.dep.name;
    let s = |x: &[&str]| x.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    Some(match v.dep.eco {
        "crates" => s(&[
            "cargo",
            "update",
            "-p",
            &format!("{n}@{}", v.dep.version),
            "--precise",
            f,
        ]),
        "npm" => s(&["npm", "install", &format!("{n}@{f}")]),
        "PyPI" => {
            // into the projects own environment, not the systems Python
            let py = [
                ".venv/bin/python",
                "venv/bin/python",
                ".venv/Scripts/python.exe",
            ]
            .iter()
            .map(|p| dir.join(p))
            .find(|p| p.exists())
            .map(|p| p.display().to_string())?; // no project environment: never the system's or your user Python
            if crate::prov::on_path("uv") {
                s(&[
                    "uv",
                    "pip",
                    "install",
                    "--python",
                    &py,
                    &format!("{n}=={f}"),
                ])
            } else {
                s(&[&py, "-m", "pip", "install", &format!("{n}=={f}")])
            }
        }
        "Go" => s(&[
            "go",
            "get",
            &format!(
                "{n}@{}",
                if f.starts_with('v') {
                    f.clone()
                } else {
                    format!("v{f}")
                }
            ),
        ]),
        // CRAN keeps only the newest version, which is at least the fixed one
        "R" => s(&["pacwiz", "add", n]),
        _ => return None,
    })
}

/// Go modules, from the project's go.mod.
fn go_deps(dir: &Path) -> Vec<Dep> {
    if !dir.join("go.mod").exists() {
        return vec![];
    }
    // go reads the project's go.mod and go.work, which the model's code may have written: through
    // lab::exec it is sandboxed during a tool call (CWE-653)
    let Ok(o) = crate::lab::exec_max(
        std::process::Command::new("go")
            .args(["list", "-m", "all"])
            .current_dir(dir),
        std::time::Duration::from_secs(300),
        16 << 20,
    ) else {
        return vec![];
    };
    o.stdout
        .lines()
        .skip(1) // the module itself
        .filter_map(|l| {
            let mut w = l.split_whitespace();
            let (n, v) = (w.next()?, w.next()?);
            Some(Dep {
                eco: "Go",
                name: n.into(),
                version: v.into(),
                license: String::new(),
                file: None,
            })
        })
        .collect()
}

pub(crate) fn agent() -> ureq::Agent {
    crate::tls();
    ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(30)))
        .user_agent("pacwiz (https://github.com/rootcoder007/pacwiz)")
        .build()
        .into()
}

/// Every known vulnerability in the project's dependencies, worst first; and what could not be
/// read or asked.
/// What a scan found: the packages checked, the vulnerabilities, and what could not be checked.
pub type Found = (Vec<Dep>, Vec<Vuln>, Vec<String>);

pub fn scan(dir: &Path) -> Result<Found, String> {
    let (mut ds, mut why) = deps(dir);
    ds.extend(go_deps(dir));
    // what the lockfiles here and below pin; for an ecosystem they cover, that replaces what is
    // installed (and a lockfile in a subfolder is found as Dependabot finds it)
    let locks = lock_deps(dir);
    let covered: std::collections::BTreeSet<&str> = locks.iter().map(|d| d.eco).collect();
    ds.retain(|d| !covered.contains(d.eco));
    ds.extend(locks);
    ds.retain(|d| osv_eco(d.eco).is_some() && !d.version.is_empty());
    let a = agent();
    let mut ids: Vec<(usize, String)> = vec![];
    for (ci, chunk) in ds.chunks(500).enumerate() {
        let q: Vec<Value> = chunk
            .iter()
            .map(|d| json!({"package": {"name": d.name, "ecosystem": osv_eco(d.eco)}, "version": d.version}))
            .collect();
        let mut r = a
            .post("https://api.osv.dev/v1/querybatch")
            .send_json(json!({"queries": q}))
            .map_err(|e| format!("OSV.dev did not answer: {e}"))?;
        let v: Value = r
            .body_mut()
            .read_json()
            .map_err(|e| format!("OSV.dev: {e}"))?;
        for (i, res) in v["results"].as_array().into_iter().flatten().enumerate() {
            for x in res["vulns"].as_array().into_iter().flatten() {
                if let Some(id) = x["id"].as_str() {
                    ids.push((ci * 500 + i, id.to_string()));
                }
            }
        }
    }
    // the records, in parallel
    let out: Vec<Option<Vuln>> = std::thread::scope(|s| {
        ids.chunks(16)
            .flat_map(|c| {
                let hs: Vec<_> = c
                    .iter()
                    .map(|(i, id)| {
                        let (a, d) = (a.clone(), &ds[*i]);
                        s.spawn(move || {
                            let v: Value = a
                                .get(&format!("https://api.osv.dev/v1/vulns/{id}"))
                                .call()
                                .ok()?
                                .body_mut()
                                .read_json()
                                .ok()?;
                            Some(read(d, &v))
                        })
                    })
                    .collect();
                hs.into_iter()
                    .map(|h| h.join().ok().flatten())
                    .collect::<Vec<_>>()
            })
            .collect()
    });
    let missing = out.iter().filter(|o| o.is_none()).count();
    if missing > 0 {
        why.push(format!(
            "{missing} advisories could not be read from OSV.dev"
        ));
    }
    // one entry per flaw: GitHub's and the ecosystem's advisory for the same CVE are merged
    let mut vs: Vec<Vuln> = vec![];
    for v in out.into_iter().flatten() {
        let same = vs.iter_mut().find(|w| {
            w.dep.eco == v.dep.eco
                && w.dep.name == v.dep.name
                && (w.id == v.id || w.cves.iter().any(|c| v.cves.contains(c)))
        });
        match same {
            Some(w) => {
                if sev_rank(&v.severity) > sev_rank(&w.severity) {
                    (w.severity, w.id, w.summary) =
                        (v.severity.clone(), v.id.clone(), v.summary.clone());
                }
                for c in v.cwes {
                    if !w.cwes.contains(&c) {
                        w.cwes.push(c);
                    }
                }
                w.rce |= v.rce;
                if let Some(f) = v.fixed {
                    if w.fixed.as_ref().is_none_or(|g| newer(g, &f)) {
                        w.fixed = Some(f);
                    }
                }
            }
            None => vs.push(v),
        }
    }
    vs.sort_by(|x, y| {
        (y.rce, sev_rank(&y.severity))
            .cmp(&(x.rce, sev_rank(&x.severity)))
            .then(x.dep.name.cmp(&y.dep.name))
    });
    Ok((ds, vs, why))
}

pub fn text(ds: &[Dep], vs: &[Vuln], why: &[String], dir: &Path) -> String {
    let pk: std::collections::BTreeSet<_> = vs.iter().map(|v| (&v.dep.eco, &v.dep.name)).collect();
    let mut s = format!(
        "{} dependenc{} checked against OSV.dev: {} known vulnerabilities in {} of them",
        ds.len(),
        if ds.len() == 1 { "y" } else { "ies" },
        vs.len(),
        pk.len()
    );
    let rce = vs.iter().filter(|v| v.rce).count();
    if rce > 0 {
        s += &format!(", {rce} of which can run code (RCE)");
    }
    s.push('\n');
    for v in vs {
        s += &format!(
            "\n{}{} {} {} {}{}  {}{}\n    {}\n",
            if v.rce { "RCE " } else { "" },
            v.severity,
            v.dep.eco,
            crate::guard::term(&v.dep.name),
            crate::guard::term(&v.dep.version),
            from(v, dir),
            crate::guard::term(&v.id),
            if v.cves.is_empty() {
                String::new()
            } else {
                crate::guard::term(&format!(" ({})", v.cves.join(", ")))
            },
            // OSV's words, from the network: printable only (CWE-150)
            crate::guard::term(&v.summary)
        );
        if !v.cwes.is_empty() {
            s += &format!("    {}\n", crate::guard::term(&v.cwes.join(", ")));
        }
        let fixed = v.fixed.as_deref().map(crate::guard::term);
        s += &match (&fixed, fix_command(v, dir)) {
            (Some(f), Some(c)) => format!("    fixed in {f}: {}\n", crate::guard::term(&c.join(" "))),
            (Some(f), None) if !from(v, dir).is_empty() => format!("    fixed in {f}: raise the pin{} and regenerate the lockfile\n", from(v, dir)),
            (Some(f), None) => format!("    fixed in {f}: no project environment here (.venv) for pacwiz to install it into; update it with your own tool\n"),
            _ => "    no fixed version yet: replace the package, or keep the vulnerable code path out of reach\n".into(),
        };
    }
    for w in why {
        s += &format!("\nnot checked: {w}");
    }
    if vs.is_empty() {
        s += "\nNo known vulnerability. Known means published: OSV.dev gathers GitHub's advisories, the NVD's CVEs and the ecosystems' own databases; a flaw nobody has reported is not in them.\n";
    }
    s
}

/// " (in LOCKFILE)" for a dependency read from a lockfile.
fn from(v: &Vuln, dir: &Path) -> String {
    const LOCKS: [&str; 6] = [
        "Cargo.lock",
        "package-lock.json",
        "Gemfile.lock",
        "packages.lock.json",
        "go.sum",
        "renv.lock",
    ];
    match &v.dep.file {
        Some(f)
            if f.file_name().is_some_and(|n| {
                let n = n.to_string_lossy();
                LOCKS.contains(&n.as_ref())
                    || (n.starts_with("requirements") && n.ends_with(".txt"))
            }) =>
        {
            format!(" (in {})", f.strip_prefix(dir).unwrap_or(f).display())
        }
        _ => String::new(),
    }
}

pub fn to_json(ds: &[Dep], vs: &[Vuln], why: &[String], dir: &Path) -> Value {
    json!({"checked": ds.len(), "not_checked": why, "vulnerabilities": vs.iter().map(|v| json!({
        "ecosystem": v.dep.eco, "package": v.dep.name, "version": v.dep.version, "id": v.id, "cves": v.cves,
        "summary": v.summary, "severity": v.severity, "cwes": v.cwes, "rce": v.rce, "fixed": v.fixed,
        "fix": fix_command(v, dir).map(|c| c.join(" "))})).collect::<Vec<_>>()})
}

/// `pacwiz vulns [DIR] [--fix] [--json]`: exits 1 when a known vulnerability is found (after
/// --fix: when one is left), so CI can gate on it.
pub fn cli(args: &[String]) -> Result<(String, bool), String> {
    let json_out = args.iter().any(|a| a == "--json");
    let fix = args.iter().any(|a| a == "--fix");
    let dir = args
        .iter()
        .find(|a| !a.starts_with("--"))
        .map(Path::new)
        .unwrap_or(Path::new("."));
    if args.iter().any(|a| a == "--code") {
        return crate::sast::cli(dir, json_out);
    }
    let (ds, vs, why) = scan(dir)?;
    if fix && !vs.is_empty() {
        // a fixed version can have advisories of its own: fix, look again, up to four rounds
        let mut log = String::new();
        let mut now = (ds, vs, why);
        for round in 1..=4 {
            let mut done = std::collections::BTreeSet::new();
            let mut ran = 0;
            for v in &now.1 {
                if !done.insert((v.dep.eco, v.dep.name.clone())) {
                    continue;
                }
                // the highest fixed version among this package's advisories
                let best = now
                    .1
                    .iter()
                    .filter(|w| w.dep.eco == v.dep.eco && w.dep.name == v.dep.name)
                    .filter_map(|w| w.fixed.clone())
                    .reduce(|a, b| if newer(&a, &b) { a } else { b });
                let Some(c) = best.and_then(|b| {
                    fix_command(
                        &Vuln {
                            fixed: Some(b),
                            ..v.clone()
                        },
                        dir,
                    )
                }) else {
                    continue;
                };
                let ok = std::process::Command::new(&c[0])
                    .args(&c[1..])
                    .current_dir(dir)
                    .status()
                    .is_ok_and(|s| s.success());
                log += &format!(
                    "round {round}: {} {}\n",
                    if ok { "✓" } else { "✗" },
                    c.join(" ")
                );
                ran += 1;
            }
            now = scan(dir)?;
            if now.1.is_empty() || ran == 0 {
                break;
            }
        }
        let (ds2, vs2, why2) = now;
        let t = format!(
            "{log}\nafter the fixes:\n{}",
            if json_out {
                to_json(&ds2, &vs2, &why2, dir).to_string()
            } else {
                text(&ds2, &vs2, &why2, dir)
            }
        );
        return Ok((t, !vs2.is_empty()));
    }
    let bad = !vs.is_empty();
    Ok((
        if json_out {
            serde_json::to_string_pretty(&to_json(&ds, &vs, &why, dir)).unwrap_or_default()
        } else {
            text(&ds, &vs, &why, dir)
        },
        bad,
    ))
}

/// Folders a lockfile search skips: build output, installed copies, version control.
const SKIP: [&str; 8] = [
    ".git",
    "target",
    "node_modules",
    ".venv",
    "venv",
    "vendor",
    "renv",
    "__pycache__",
];

/// Every dependency pinned in the lockfiles under `root` (and its folders, as Dependabot reads
/// them): Cargo.lock, package-lock.json, requirements*.txt, Gemfile.lock, packages.lock.json,
/// go.sum and renv.lock. What a project pins, not what this machine happens to have installed.
/// `file` carries the lockfile a dependency came from (vulns has no use for the
/// licence file it holds elsewhere).
pub fn lock_deps(root: &Path) -> Vec<Dep> {
    let mut out = vec![];
    let mut stack = vec![(root.to_path_buf(), 0)];
    while let Some((d, depth)) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else {
            continue;
        };
        for e in rd.flatten() {
            let p = e.path();
            let n = e.file_name().to_string_lossy().into_owned();
            if p.is_dir() {
                if depth < 8
                    && !SKIP.contains(&n.as_str())
                    && !e.file_type().is_ok_and(|t| t.is_symlink())
                {
                    stack.push((p, depth + 1));
                }
                continue;
            }
            let Ok(t) = std::fs::read_to_string(&p) else {
                continue;
            };
            let mut add = |eco: &'static str, name: &str, version: &str| {
                if !name.is_empty() && !version.is_empty() {
                    out.push(Dep {
                        eco,
                        name: name.into(),
                        version: version.into(),
                        license: String::new(),
                        file: Some(p.clone()),
                    });
                }
            };
            match n.as_str() {
                "Cargo.lock" => {
                    for b in t.split("[[package]]") {
                        let f = |k: &str| {
                            b.lines()
                                .find_map(|l| l.strip_prefix(k))
                                .map(|v| v.trim().trim_matches('"').to_string())
                                .unwrap_or_default()
                        };
                        // registry crates only: the project's own have no source
                        if f("source = ").starts_with("registry+") {
                            add("crates", &f("name = "), &f("version = "));
                        }
                    }
                }
                "package-lock.json" => {
                    let v: Value = serde_json::from_str(&t).unwrap_or_default();
                    for (k, x) in v["packages"].as_object().into_iter().flatten() {
                        if let Some(name) = k
                            .rsplit("node_modules/")
                            .next()
                            .filter(|_| k.contains("node_modules/"))
                        {
                            if x["link"].as_bool() != Some(true) {
                                add("npm", name, x["version"].as_str().unwrap_or(""));
                            }
                        }
                    }
                }
                "Gemfile.lock" => {
                    let mut on = false;
                    for l in t.lines() {
                        if l.trim_end() == "  specs:" {
                            on = true;
                        } else if !l.starts_with("  ") {
                            on = false;
                        } else if on && l.starts_with("    ") && !l.starts_with("     ") {
                            if let Some((name, rest)) = l.trim().split_once(" (") {
                                // "nokogiri (1.16.0-x86_64-linux)": the version without its platform
                                let ver = rest.trim_end_matches(')');
                                let ver = ver.split('-').next().unwrap_or(ver);
                                add("RubyGems", name, ver);
                            }
                        }
                    }
                }
                "packages.lock.json" => {
                    let v: Value = serde_json::from_str(&t).unwrap_or_default();
                    for (_, fw) in v["dependencies"].as_object().into_iter().flatten() {
                        for (name, x) in fw.as_object().into_iter().flatten() {
                            if x["type"].as_str() != Some("Project") {
                                add("NuGet", name, x["resolved"].as_str().unwrap_or(""));
                            }
                        }
                    }
                }
                "go.sum" => {
                    for l in t.lines() {
                        let mut w = l.split_whitespace();
                        if let (Some(m), Some(v)) = (w.next(), w.next()) {
                            if !v.ends_with("/go.mod") {
                                add("Go", m, v);
                            }
                        }
                    }
                }
                "renv.lock" => {
                    let v: Value = serde_json::from_str(&t).unwrap_or_default();
                    for (name, x) in v["Packages"].as_object().into_iter().flatten() {
                        add("R", name, x["Version"].as_str().unwrap_or(""));
                    }
                }
                _ if n.starts_with("requirements") && n.ends_with(".txt") => {
                    for l in t.lines() {
                        let l = l
                            .split(['#', ';'])
                            .next()
                            .unwrap_or("")
                            .trim()
                            .trim_end_matches('\\')
                            .trim();
                        if let Some((name, ver)) = l.split_once("==") {
                            let name = name.split('[').next().unwrap_or(name).trim();
                            add("PyPI", name, ver.trim());
                        }
                    }
                }
                _ => {}
            }
        }
    }
    out.sort_by(|a, b| (a.eco, &a.name, &a.version).cmp(&(b.eco, &b.name, &b.version)));
    out.dedup_by(|a, b| a.eco == b.eco && a.name == b.name && a.version == b.version);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dep(eco: &'static str, n: &str, v: &str) -> Dep {
        Dep {
            eco,
            name: n.into(),
            version: v.into(),
            license: String::new(),
            file: None,
        }
    }

    #[test]
    fn versions_are_compared_by_their_numbers() {
        assert!(newer("4.17.21", "4.17.15"));
        assert!(newer("1.10.0", "1.9.9"));
        assert!(!newer("1.9", "1.10"));
        assert!(newer("2.0.0", "2.0.0-rc1"));
        assert!(!newer("2.0.0-rc1", "2.0.0"));
        assert!(newer("v1.2.4", "1.2.3"));
        assert!(!newer("1.0", "1.0.0"));
    }

    #[test]
    fn an_osv_record_gives_severity_cwe_rce_and_the_lowest_fix() {
        let v = json!({"id": "GHSA-x", "aliases": ["CVE-2026-1", "PYSEC-9"], "summary": "Remote code execution through pickle",
            "database_specific": {"severity": "CRITICAL", "cwe_ids": ["CWE-502"]},
            "affected": [{"package": {"ecosystem": "PyPI", "name": "Lib"}, "ranges": [{"events": [
                {"introduced": "0"}, {"fixed": "1.4.2"}, {"introduced": "2.0"}, {"fixed": "2.1.0"}]}]},
                {"package": {"ecosystem": "npm", "name": "lib"}, "ranges": [{"events": [{"fixed": "1.0.1"}]}]}]});
        let r = read(&dep("PyPI", "lib", "2.0.3"), &v);
        assert_eq!(r.cves, vec!["CVE-2026-1"]);
        assert_eq!(r.severity, "CRITICAL");
        assert!(r.rce);
        assert_eq!(
            r.fixed.as_deref(),
            Some("2.1.0"),
            "the fix above 2.0.3, from this ecosystem only"
        );
        // no project environment: nothing to run (never the system's or the user's Python)
        assert!(fix_command(&r, Path::new("/nonexistent")).is_none());
        let t = std::env::temp_dir().join(format!("pacwiz-venv-{}", std::process::id()));
        std::fs::create_dir_all(t.join(".venv/bin")).unwrap();
        std::fs::write(t.join(".venv/bin/python"), "").unwrap();
        let c = fix_command(&r, &t).unwrap().join(" ");
        assert!(
            c.contains(".venv/bin/python") && c.contains("install") && c.ends_with(" lib==2.1.0"),
            "{c}"
        );
        std::fs::remove_dir_all(&t).unwrap();
        let r = read(&dep("PyPI", "lib", "1.0"), &v);
        assert_eq!(r.fixed.as_deref(), Some("1.4.2"));
        // no rating: from the CVSS vector
        let v2 = json!({"id": "RUSTSEC-1", "severity": [{"type": "CVSS_V3", "score": "CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:H/I:N/A:N"}], "affected": []});
        let r2 = read(&dep("crates", "x", "1.0.0"), &v2);
        assert_eq!(r2.severity, "HIGH");
        assert!(
            !r2.rce && r2.fixed.is_none() && fix_command(&r2, Path::new("/nonexistent")).is_none()
        );
    }

    #[test]
    fn lockfiles_anywhere_below_are_read_and_build_folders_skipped() {
        let t = std::env::temp_dir().join(format!("pacwiz-locks-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        for d in ["core", "tools/py", "clients/rb", "clients/ts", "target/x"] {
            std::fs::create_dir_all(t.join(d)).unwrap();
        }
        std::fs::write(t.join("core/Cargo.lock"), "[[package]]\nname = \"own\"\nversion = \"0.1.0\"\n\n[[package]]\nname = \"ring\"\nversion = \"0.17.8\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n").unwrap();
        std::fs::write(t.join("tools/py/requirements.txt"), "# comment\nmcp[cli]==1.29.0 \\\n    --hash=sha256:00\nwcmatch==8.5.2 ; python_version >= \"3.9\"\n").unwrap();
        std::fs::write(t.join("clients/rb/Gemfile.lock"), "GEM\n  remote: https://rubygems.org/\n  specs:\n    minitest (5.25.1)\n    nokogiri (1.16.0-x86_64-linux)\n      racc (~> 1.4)\n\nPLATFORMS\n  ruby\n").unwrap();
        std::fs::write(t.join("clients/ts/package-lock.json"), r#"{"packages": {"": {"name": "me"}, "node_modules/@types/node": {"version": "22.1.0"}, "node_modules/a/node_modules/b": {"version": "2.0.0"}}}"#).unwrap();
        std::fs::write(
            t.join("target/x/Cargo.lock"),
            "[[package]]\nname = \"built\"\nversion = \"1.0.0\"\nsource = \"registry+x\"\n",
        )
        .unwrap();
        let got: Vec<String> = lock_deps(&t)
            .iter()
            .map(|d| format!("{} {} {}", d.eco, d.name, d.version))
            .collect();
        assert_eq!(
            got,
            [
                "PyPI mcp 1.29.0",
                "PyPI wcmatch 8.5.2",
                "RubyGems minitest 5.25.1",
                "RubyGems nokogiri 1.16.0",
                "crates ring 0.17.8",
                "npm @types/node 22.1.0",
                "npm b 2.0.0"
            ]
        );
        let _ = std::fs::remove_dir_all(&t);
    }
}
