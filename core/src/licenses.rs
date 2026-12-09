//! Licences: what a project's dependencies are under, whether each goes with the project's own
//! licence, and which licences the project could take given them. Works from the licence
//! identifiers the package managers record (SPDX, R's License field, Python's metadata), not from
//! the licences' text: it finds the questions, it does not settle them in law.

use serde_json::{json, Value};
use std::path::Path;
use std::process::Command;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// MIT, BSD, Apache-2.0, ISC, Zlib, ...: keep the notice
    Permissive,
    /// LGPL, MPL-2.0, EPL-2.0: changes to its own files stay under it
    Weak,
    /// GPL: a program distributed with it is under the GPL as a whole
    Strong,
    /// AGPL: the GPL, and users over a network get the source too
    Network,
    /// non-commercial, source-available, proprietary
    NonFree,
    Unknown,
}

pub fn kind(id: &str) -> Kind {
    let b = id.split(" WITH ").next().unwrap_or(id).trim();
    match b {
        "MIT"
        | "MIT-0"
        | "X11"
        | "ISC"
        | "0BSD"
        | "BSD-2-Clause"
        | "BSD-3-Clause"
        | "BSD-3-Clause-Clear"
        | "Apache-2.0"
        | "Zlib"
        | "Unlicense"
        | "CC0-1.0"
        | "BSL-1.0"
        | "PSF-2.0"
        | "Python-2.0"
        | "Unicode-3.0"
        | "Unicode-DFS-2016"
        | "Artistic-2.0"
        | "PostgreSQL"
        | "NCSA"
        | "WTFPL"
        | "BlueOak-1.0.0"
        | "CDLA-Permissive-2.0"
        | "BSD-1-Clause"
        | "MIT-CMU"
        | "UPL-1.0"
        | "curl"
        | "HPND"
        | "CC-BY-4.0"
        | "LicenseRef-Unlimited" => Kind::Permissive,
        "MPL-2.0" | "EPL-2.0" | "EPL-1.0" | "CDDL-1.0" | "CDDL-1.1" | "EUPL-1.2"
        | "LGPL-2.0-only" | "LGPL-2.0-or-later" | "LGPL-2.1-only" | "LGPL-2.1-or-later"
        | "LGPL-3.0-only" | "LGPL-3.0-or-later" | "CC-BY-SA-4.0" | "OFL-1.1" => Kind::Weak,
        "GPL-2.0-only" | "GPL-2.0-or-later" | "GPL-3.0-only" | "GPL-3.0-or-later" => Kind::Strong,
        "AGPL-3.0-only" | "AGPL-3.0-or-later" => Kind::Network,
        "SSPL-1.0"
        | "BUSL-1.1"
        | "Elastic-2.0"
        | "CC-BY-NC-4.0"
        | "CC-BY-NC-SA-4.0"
        | "CC-BY-NC-ND-4.0"
        | "LicenseRef-Proprietary"
        | "UNLICENSED"
        | "Commons-Clause" => Kind::NonFree,
        _ => Kind::Unknown,
    }
}

/// (MIT) as MIT; GPL (>= 2) stays whole.
fn unwrap(s: &str) -> &str {
    match s.strip_prefix('(').and_then(|x| x.strip_suffix(')')) {
        Some(x) if !x.contains('(') => x.trim(),
        _ => s,
    }
}

/// One licence name, as people and package managers write it, as an SPDX identifier.
fn one(s: &str) -> String {
    let t = s.trim().trim_matches('"').trim();
    if let Some((b, x)) = t.split_once(" WITH ") {
        return format!("{} WITH {}", one(b), x.trim());
    }
    let t = t
        .trim_end_matches("+ file LICENSE")
        .trim_end_matches("+ file LICENCE")
        .trim();
    let l = t.to_lowercase().replace(['_', ','], " ");
    let l = l.split_whitespace().collect::<Vec<_>>().join(" ");
    let m = |s: &str| l == s;
    let v = if m("mit") || m("mit license") || m("expat") || m("mit license (mit)") {
        "MIT"
    } else if l.starts_with("apache")
        && (l.contains('2') || m("apache") || m("apache software license"))
    {
        "Apache-2.0"
    } else if m("bsd 3 clause")
        || m("bsd-3-clause")
        || l.contains("bsd 3")
        || l.contains("new bsd")
        || l.contains("revised bsd")
        || m("bsd license")
        || m("bsd")
    {
        "BSD-3-Clause"
    } else if m("bsd 2 clause")
        || m("bsd-2-clause")
        || l.contains("bsd 2")
        || l.contains("simplified bsd")
        || l.contains("freebsd")
    {
        "BSD-2-Clause"
    } else if m("isc") || m("isc license") || m("isc license (iscl)") {
        "ISC"
    } else if m("gpl-2")
        || m("gpl-2.0")
        || m("gpl-2.0-only")
        || m("gnu general public license v2 (gplv2)")
        || m("gplv2")
    {
        "GPL-2.0-only"
    } else if m("gpl (>= 2)")
        || m("gpl (>= 2.0)")
        || m("gpl")
        || m("gpl-2.0+")
        || m("gpl-2.0-or-later")
        || m("gnu general public license v2 or later (gplv2+)")
        || m("gplv2+")
    {
        "GPL-2.0-or-later"
    } else if m("gpl-3")
        || m("gpl-3.0")
        || m("gpl-3.0-only")
        || m("gnu general public license v3 (gplv3)")
        || m("gplv3")
    {
        "GPL-3.0-only"
    } else if m("gpl (>= 3)")
        || m("gpl (>= 3.0)")
        || m("gpl-3.0+")
        || m("gpl-3.0-or-later")
        || m("gnu general public license v3 or later (gplv3+)")
        || m("gplv3+")
    {
        "GPL-3.0-or-later"
    } else if m("lgpl-2.1")
        || m("lgpl-2.1-only")
        || m("gnu lesser general public license v2 (lgplv2)")
    {
        "LGPL-2.1-only"
    } else if m("lgpl (>= 2.1)")
        || m("lgpl-2.1+")
        || m("lgpl-2.1-or-later")
        || m("lgpl (>= 2)")
        || m("lgpl")
        || m("lgpl-2")
        || m("gnu lesser general public license v2 or later (lgplv2+)")
    {
        "LGPL-2.1-or-later"
    } else if m("lgpl-3")
        || m("lgpl-3.0")
        || m("lgpl-3.0-only")
        || m("gnu lesser general public license v3 (lgplv3)")
    {
        "LGPL-3.0-only"
    } else if m("lgpl (>= 3)")
        || m("lgpl-3.0+")
        || m("lgpl-3.0-or-later")
        || m("gnu lesser general public license v3 or later (lgplv3+)")
    {
        "LGPL-3.0-or-later"
    } else if m("agpl-3")
        || m("agpl-3.0")
        || m("agpl-3.0-only")
        || m("gnu affero general public license v3")
    {
        "AGPL-3.0-only"
    } else if m("agpl (>= 3)")
        || m("agpl-3.0+")
        || m("agpl-3.0-or-later")
        || m("gnu affero general public license v3 or later (agplv3+)")
    {
        "AGPL-3.0-or-later"
    } else if l.contains("mozilla") || m("mpl-2.0") || m("mpl 2.0") {
        "MPL-2.0"
    } else if m("cc0")
        || m("cc0-1.0")
        || l.contains("public domain")
        || m("unlicense")
        || m("the unlicense (unlicense)")
    {
        if l.contains("unlicense") {
            "Unlicense"
        } else {
            "CC0-1.0"
        }
    } else if l.contains("lesser general public") || l.contains("library general public") {
        "LGPL-2.0-or-later"
    } else if l.contains("affero general public") {
        "AGPL-3.0-or-later"
    } else if l.contains("gnu general public") {
        "GPL-2.0-or-later"
    } else if m("unlimited") {
        "LicenseRef-Unlimited"
    } else if m("psf") || m("psf-2.0") || l.contains("python software foundation") {
        "PSF-2.0"
    } else if m("zlib") || m("zlib/libpng") {
        "Zlib"
    } else if m("boost") || m("bsl-1.0") || l.contains("boost software") {
        "BSL-1.0"
    } else if m("artistic-2.0") || m("artistic license 2.0") {
        "Artistic-2.0"
    } else if l.contains("business source") || m("busl-1.1") || m("bsl-1.1") {
        "BUSL-1.1"
    } else if m("unlicensed") || m("proprietary") || l.contains("other/proprietary") {
        "LicenseRef-Proprietary"
    } else {
        return kind_or_raw(t);
    };
    v.to_string()
}

fn kind_or_raw(t: &str) -> String {
    // already an SPDX identifier (MPL-2.0, EPL-2.0, Apache-2.0 WITH LLVM-exception, ...)
    let base = t.split(" WITH ").next().unwrap_or(t);
    if kind(base) != Kind::Unknown {
        t.to_string()
    } else if t.is_empty() {
        "unknown".into()
    } else {
        t.to_string()
    }
}

/// An expression as alternatives (OR, R's |, Cargo's old /) of requirements (AND): any one
/// alternative may be chosen, and all of its parts apply.
pub fn parse(e: &str) -> Vec<Vec<String>> {
    let e = e.trim();
    if e.is_empty() {
        return vec![vec!["unknown".into()]];
    }
    // ponytail: no nested parentheses; real-world dependency licences are flat
    let alts: Vec<&str> = e
        .split(" OR ")
        .flat_map(|a| a.split('|'))
        .flat_map(|a| a.split('/'))
        .collect();
    alts.iter()
        .map(|a| {
            let a = unwrap(a.trim());
            a.split(" AND ").map(one).collect()
        })
        .collect()
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Verdict {
    Fine,
    /// fine, with something to know
    Note(String),
    /// allowed, but the program as a whole must then be distributed under the dependency's terms
    Copyleft(String),
    /// cannot be combined as the licences stand
    Conflict(String),
    Unknown(String),
}

fn gpl2only(p: &str) -> bool {
    matches!(p, "GPL-2.0-only" | "LGPL-2.1-only" | "LGPL-2.0-only")
}

/// One dependency licence (a single identifier) under a project licence (a single identifier).
pub fn pair(dep: &str, proj: &str) -> Verdict {
    let d = dep.split(" WITH ").next().unwrap_or(dep);
    let p = proj.split(" WITH ").next().unwrap_or(proj);
    let pk = kind(p);
    match kind(d) {
        Kind::Permissive if d == "Apache-2.0" && gpl2only(p) => Verdict::Conflict(
            "Apache-2.0 code cannot go into a GPL-2.0-only program (the FSF and Apache both say so)".into(),
        ),
        Kind::Permissive if d == "CC-BY-4.0" => Verdict::Note("a licence for content, not code".into()),
        Kind::Permissive => Verdict::Fine,
        Kind::Weak if d.starts_with("EPL") && matches!(pk, Kind::Strong | Kind::Network) => Verdict::Conflict(
            format!("{d} goes with the GPL only when the code names the GPL as a secondary licence"),
        ),
        Kind::Weak if d == "CC-BY-SA-4.0" => {
            if p.starts_with("GPL-3") || p.starts_with("AGPL-3") {
                Verdict::Note("CC-BY-SA-4.0 material may be used under GPL-3.0 (one way only)".into())
            } else {
                Verdict::Copyleft("CC-BY-SA-4.0: what is built from it is shared under it too".into())
            }
        }
        Kind::Weak if d.starts_with("LGPL-3") && p == "GPL-2.0-only" => Verdict::Conflict(
            "LGPL-3.0 code can be used only under GPL-3.0 or later, not GPL-2.0-only".into(),
        ),
        Kind::Weak if d == "MPL-2.0" && gpl2only(p) => {
            Verdict::Note("MPL-2.0 meets GPL-2.0 only through its secondary-licence clause; check the files do not opt out".into())
        }
        Kind::Weak => Verdict::Note(format!("{d}: changes to its own files stay under {d}; using it is fine")),
        Kind::Strong | Kind::Network => {
            let dv3 = d.starts_with("GPL-3") || d.starts_with("AGPL-3");
            let net = kind(d) == Kind::Network;
            match pk {
                _ if p.starts_with("GPL") || p.starts_with("AGPL") => {
                    if (d == "GPL-2.0-only" && (p.starts_with("GPL-3") || p.starts_with("AGPL")))
                        || (dv3 && p == "GPL-2.0-only")
                    {
                        Verdict::Conflict(format!("{d} and {p} cannot be combined: neither allows the other's version"))
                    } else if net && kind(p) != Kind::Network {
                        Verdict::Note(format!("{d}: users over a network get the source of the combined program"))
                    } else {
                        Verdict::Fine
                    }
                }
                Kind::NonFree => Verdict::Conflict(format!("{d} does not allow a closed program")),
                _ => Verdict::Copyleft(format!(
                    "a program distributed with {d} is under {d} as a whole{}; your own files can keep {p}",
                    if net { ", and users over a network get its source" } else { "" }
                )),
            }
        }
        Kind::NonFree if d == "BUSL-1.1" => Verdict::Note(
            "BUSL-1.1: source-available; each version becomes its Change License (often Apache-2.0) at its Change Date, and its Additional Use Grant says what is allowed before".into(),
        ),
        Kind::NonFree => Verdict::Conflict(format!("{d} is not an open-source licence: read its terms")),
        Kind::Unknown => Verdict::Unknown(if d == "unknown" { "no licence recorded".into() } else { format!("'{d}' is not a licence pacwiz knows: read it") }),
    }
}

fn rank(v: &Verdict) -> u8 {
    match v {
        Verdict::Fine => 0,
        Verdict::Note(_) => 1,
        Verdict::Unknown(_) => 2,
        Verdict::Copyleft(_) => 3,
        Verdict::Conflict(_) => 4,
    }
}

/// A dependency expression under a project expression: the best choice among both sides'
/// alternatives (each AND part must hold).
pub fn check(dep: &str, proj: &str) -> Verdict {
    let mut best: Option<Verdict> = None;
    for pa in parse(proj) {
        for da in parse(dep) {
            // the worst part of this alternative, against the project's first part (its main licence)
            let pmain = pa.first().cloned().unwrap_or_default();
            let v = da
                .iter()
                .map(|d| pair(d, &pmain))
                .max_by_key(rank)
                .unwrap_or(Verdict::Fine);
            if best.as_ref().map(|b| rank(&v) < rank(b)).unwrap_or(true) {
                best = Some(v);
            }
        }
    }
    best.unwrap_or(Verdict::Unknown("no licence".into()))
}

#[derive(Clone, Debug)]
pub struct Dep {
    pub eco: &'static str,
    pub name: String,
    pub version: String,
    pub license: String,
}

fn out(cmd: &mut Command) -> Option<String> {
    let o = cmd.output().ok()?;
    o.status
        .success()
        .then(|| String::from_utf8_lossy(&o.stdout).into_owned())
}

/// The project's own licence, from its manifest or LICENSE file.
pub fn own(dir: &Path) -> Option<String> {
    let rd = |f: &str| std::fs::read_to_string(dir.join(f)).ok();
    if let Some(s) = rd("Cargo.toml") {
        if let Some(l) = s.lines().find(|l| l.trim_start().starts_with("license =")) {
            return Some(l.split_once('=')?.1.trim().trim_matches('"').to_string());
        }
    }
    if let Some(s) = rd("package.json") {
        if let Some(l) = serde_json::from_str::<Value>(&s)
            .ok()
            .and_then(|v| v["license"].as_str().map(String::from))
        {
            return Some(l);
        }
    }
    if let Some(s) = rd("DESCRIPTION") {
        if let Some(l) = s.lines().find(|l| l.starts_with("License:")) {
            return Some(l["License:".len()..].trim().to_string());
        }
    }
    if let Some(s) = rd("pyproject.toml") {
        for key in ["license-expression =", "license ="] {
            if let Some(l) = s.lines().find(|l| l.trim_start().starts_with(key)) {
                let v = l.split_once('=')?.1.trim();
                let v = v
                    .trim_start_matches("{ text =")
                    .trim_start_matches("{text=")
                    .trim_end_matches('}')
                    .trim()
                    .trim_matches('"');
                if !v.is_empty() && !v.starts_with("{") {
                    return Some(v.to_string());
                }
            }
        }
    }
    for f in ["LICENSE", "LICENSE.md", "LICENSE.txt", "LICENCE", "COPYING"] {
        if let Some(s) = rd(f) {
            let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
            let g = |k: &str| s.contains(k);
            return Some(String::from(if g("GNU AFFERO GENERAL PUBLIC LICENSE") {
                "AGPL-3.0-only"
            } else if g("GNU LESSER GENERAL PUBLIC LICENSE") {
                if g("Version 3") {
                    "LGPL-3.0-only"
                } else {
                    "LGPL-2.1-only"
                }
            } else if g("GNU GENERAL PUBLIC LICENSE") {
                if g("Version 3") {
                    "GPL-3.0-only"
                } else {
                    "GPL-2.0-only"
                }
            } else if g("Apache License") && g("Version 2.0") {
                "Apache-2.0"
            } else if g("Mozilla Public License Version 2.0") {
                "MPL-2.0"
            } else if g("Permission is hereby granted, free of charge") {
                "MIT"
            } else if g("Neither the name") {
                "BSD-3-Clause"
            } else if g("Redistribution and use in source and binary forms") {
                "BSD-2-Clause"
            } else if g("Permission to use, copy, modify, and/or distribute") {
                "ISC"
            } else if g("This is free and unencumbered software") {
                "Unlicense"
            } else {
                continue;
            }));
        }
    }
    None
}

/// Every dependency the project's own package manager has resolved, with the licence it records.
/// Returns the dependencies and, per ecosystem that could not be read, why.
pub fn deps(dir: &Path) -> (Vec<Dep>, Vec<String>) {
    let mut v = vec![];
    let mut why = vec![];
    if dir.join("Cargo.toml").exists() {
        match out(Command::new("cargo")
            .args(["metadata", "--format-version", "1"])
            .current_dir(dir))
        {
            Some(s) => {
                let m: Value = serde_json::from_str(&s).unwrap_or_default();
                for p in m["packages"].as_array().into_iter().flatten() {
                    if p["source"].is_null() {
                        continue; // the project's own crates
                    }
                    v.push(Dep {
                        eco: "crates",
                        name: p["name"].as_str().unwrap_or("?").into(),
                        version: p["version"].as_str().unwrap_or("").into(),
                        license: p["license"].as_str().unwrap_or("").into(),
                    });
                }
            }
            None => why.push("Rust: cargo metadata failed (is cargo installed?)".into()),
        }
    }
    if dir.join("package.json").exists() {
        let nm = dir.join("node_modules");
        if nm.is_dir() {
            let mut stack = vec![nm];
            while let Some(d) = stack.pop() {
                for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
                    let p = e.path();
                    let n = e.file_name().to_string_lossy().into_owned();
                    if n.starts_with('@') {
                        stack.push(p);
                    } else if let Ok(s) = std::fs::read_to_string(p.join("package.json")) {
                        let j: Value = serde_json::from_str(&s).unwrap_or_default();
                        let l = match &j["license"] {
                            Value::String(s) => s.clone(),
                            Value::Object(o) => {
                                o.get("type").and_then(|t| t.as_str()).unwrap_or("").into()
                            }
                            _ => j["licenses"]
                                .as_array()
                                .map(|a| {
                                    a.iter()
                                        .filter_map(|x| x["type"].as_str())
                                        .collect::<Vec<_>>()
                                        .join(" OR ")
                                })
                                .unwrap_or_default(),
                        };
                        v.push(Dep {
                            eco: "npm",
                            name: j["name"].as_str().unwrap_or(&n).into(),
                            version: j["version"].as_str().unwrap_or("").into(),
                            license: l,
                        });
                        if p.join("node_modules").is_dir() {
                            stack.push(p.join("node_modules"));
                        }
                    }
                }
            }
        } else {
            why.push("npm: no node_modules here; run npm install first".into());
        }
    }
    if dir.join("DESCRIPTION").exists() {
        let r = r#"d <- read.dcf("DESCRIPTION"); f <- intersect(c("Depends","Imports","LinkingTo"), colnames(d))
want <- unique(trimws(sub("\\(.*", "", unlist(strsplit(d[1, f], ",")))))
ip <- installed.packages(); want <- setdiff(want, c("R", rownames(ip)[!is.na(ip[, "Priority"]) & ip[, "Priority"] == "base"]))
all <- unique(c(want, unlist(tools::package_dependencies(want, db = ip, recursive = TRUE))))
all <- setdiff(all, rownames(ip)[!is.na(ip[, "Priority"]) & ip[, "Priority"] == "base"])
for (p in all) { x <- if (p %in% rownames(ip)) ip[p, c("Version","License")] else c("", "not installed"); cat(p, x[1], x[2], sep = "\t"); cat("\n") }"#;
        match out(Command::new("Rscript")
            .args(["--vanilla", "-e", r])
            .current_dir(dir))
        {
            Some(s) => {
                for l in s.lines() {
                    let f: Vec<&str> = l.split('\t').collect();
                    if f.len() == 3 {
                        v.push(Dep {
                            eco: "R",
                            name: f[0].into(),
                            version: f[1].into(),
                            license: if f[2] == "not installed" {
                                String::new()
                            } else {
                                f[2].into()
                            },
                        });
                    }
                }
            }
            None => why.push("R: Rscript failed (is R installed?)".into()),
        }
    }
    if dir.join("pyproject.toml").exists() || dir.join("requirements.txt").exists() {
        let py = [
            ".venv/bin/python",
            "venv/bin/python",
            ".venv/Scripts/python.exe",
        ]
        .iter()
        .map(|p| dir.join(p))
        .find(|p| p.exists())
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| "python3".into());
        let code = r#"import importlib.metadata as m
for d in m.distributions():
    md = d.metadata
    cs = [c.split("::")[-1].strip() for c in md.get_all("Classifier") or [] if c.startswith("License ::")]
    free = (md.get("License") or "").strip().splitlines()
    lic = md.get("License-Expression") or " OR ".join(cs) or (free[0][:80] if free else "")
    print(md["Name"], d.version, lic, sep="\t")"#;
        match out(Command::new(&py).args(["-I", "-c", code]).current_dir(dir)) {
            Some(s) => {
                for l in s.lines() {
                    let f: Vec<&str> = l.splitn(3, '\t').collect();
                    if f.len() == 3 && !matches!(f[0], "pip" | "setuptools" | "wheel") {
                        v.push(Dep {
                            eco: "PyPI",
                            name: f[0].into(),
                            version: f[1].into(),
                            license: f[2].into(),
                        });
                    }
                }
            }
            None => why.push(format!("Python: {py} failed")),
        }
    }
    v.sort_by(|a, b| (a.eco, &a.name).cmp(&(b.eco, &b.name)));
    v.dedup_by(|a, b| a.eco == b.eco && a.name == b.name && a.version == b.version);
    (v, why)
}

const CANDIDATES: [&str; 9] = [
    "MIT",
    "Apache-2.0",
    "MIT OR Apache-2.0",
    "BSD-3-Clause",
    "MPL-2.0",
    "LGPL-3.0-or-later",
    "GPL-2.0-or-later",
    "GPL-3.0-or-later",
    "AGPL-3.0-or-later",
];

/// Licences the project could take with these dependencies and no conflict and no copyleft pull.
pub fn could_use(deps: &[Dep]) -> Vec<&'static str> {
    CANDIDATES
        .iter()
        .copied()
        .filter(|c| deps.iter().all(|d| rank(&check(&d.license, c)) <= 2))
        .collect()
}

pub struct Report {
    pub own: String,
    pub rows: Vec<(Dep, Verdict)>,
    pub why: Vec<String>,
    pub could: Vec<&'static str>,
}

pub fn run(dir: &Path, as_: Option<&str>) -> Report {
    let own = as_
        .map(String::from)
        .or_else(|| own(dir))
        .unwrap_or_else(|| "unknown".into());
    let (ds, why) = deps(dir);
    let rows = ds
        .iter()
        .map(|d| (d.clone(), check(&d.license, &own)))
        .collect();
    Report {
        could: could_use(&ds),
        own,
        rows,
        why,
    }
}

pub const NOT_ADVICE: &str = "pacwiz reads the licence names the package managers record and applies the usual compatibility rules (FSF, OSI, SPDX). It does not read the licence texts or know how you distribute: this finds the questions, it is not legal advice.";

pub fn text(r: &Report) -> String {
    let n1 = r.rows.len();
    let mut s = format!(
        "project licence: {}\n{n1} dependenc{}",
        r.own,
        if n1 == 1 { "y" } else { "ies" }
    );
    let n = |k: u8| r.rows.iter().filter(|(_, v)| rank(v) == k).count();
    s += &format!(
        ": {} fine, {} with a note, {} unknown, {} copyleft, {} conflicts\n",
        n(0),
        n(1),
        n(2),
        n(3),
        n(4)
    );
    for (title, k) in [
        ("conflicts", 4u8),
        ("copyleft: the whole program would be under their terms", 3),
        ("unknown licence", 2),
        ("notes", 1),
    ] {
        let rs: Vec<_> = r.rows.iter().filter(|(_, v)| rank(v) == k).collect();
        if rs.is_empty() {
            continue;
        }
        s += &format!("\n{title}:\n");
        for (d, v) in rs {
            let why = match v {
                Verdict::Note(w)
                | Verdict::Copyleft(w)
                | Verdict::Conflict(w)
                | Verdict::Unknown(w) => w.as_str(),
                Verdict::Fine => "",
            };
            s += &format!(
                "  {} {} {}  [{}]  {}\n",
                d.eco,
                d.name,
                d.version,
                if d.license.is_empty() {
                    "none"
                } else {
                    &d.license
                },
                why
            );
        }
    }
    for w in &r.why {
        s += &format!("\nnot read: {w}");
    }
    if !r.rows.is_empty() {
        s = s.trim_end().to_string();
        s += &format!(
            "\n\nlicences this project could take with these dependencies: {}\n",
            if r.could.is_empty() {
                "none of the common ones without a conflict or copyleft".to_string()
            } else {
                r.could.join(", ")
            }
        );
    }
    s + "\n" + NOT_ADVICE
}

pub fn to_json(r: &Report) -> Value {
    json!({"project": r.own, "could_use": r.could, "not_read": r.why, "note": NOT_ADVICE,
        "dependencies": r.rows.iter().map(|(d, v)| {
            let (k, w) = match v { Verdict::Fine => ("fine", ""), Verdict::Note(w) => ("note", w.as_str()),
                Verdict::Copyleft(w) => ("copyleft", w.as_str()), Verdict::Conflict(w) => ("conflict", w.as_str()),
                Verdict::Unknown(w) => ("unknown", w.as_str()) };
            json!({"ecosystem": d.eco, "name": d.name, "version": d.version, "license": d.license, "verdict": k, "why": w})
        }).collect::<Vec<_>>()})
}

/// `pacwiz license [DIR] [--as EXPR] [--json]`; with two expressions, `pacwiz license DEP in PROJECT`.
pub fn cli(args: &[String]) -> Result<(String, bool), String> {
    let json_out = args.iter().any(|a| a == "--json");
    let mut as_ = None;
    let mut rest = vec![];
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--json" => {}
            "--as" => {
                as_ = Some(
                    it.next()
                        .ok_or("--as needs a licence, as in --as \"MIT OR Apache-2.0\"")?
                        .clone(),
                )
            }
            _ => rest.push(a.clone()),
        }
    }
    if let Some(i) = rest.iter().position(|a| a == "in") {
        let (d, p) = (rest[..i].join(" "), rest[i + 1..].join(" "));
        let v = check(&d, &p);
        let t = match &v {
            Verdict::Fine => "fine".to_string(),
            Verdict::Note(w) => format!("fine: {w}"),
            Verdict::Copyleft(w) => format!("copyleft: {w}"),
            Verdict::Conflict(w) => format!("conflict: {w}"),
            Verdict::Unknown(w) => format!("unknown: {w}"),
        };
        return Ok((
            format!("{d} in a project under {p}: {t}\n{NOT_ADVICE}"),
            rank(&v) == 4,
        ));
    }
    let dir = rest.first().map(Path::new).unwrap_or(Path::new("."));
    let r = run(dir, as_.as_deref());
    let bad = r.rows.iter().any(|(_, v)| rank(v) == 4);
    Ok((
        if json_out {
            serde_json::to_string_pretty(&to_json(&r)).unwrap_or_default()
        } else {
            text(&r)
        },
        bad,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r_and_python_names_become_spdx() {
        assert_eq!(
            parse("MIT + file LICENSE | Apache License (== 2.0)"),
            vec![vec!["MIT".to_string()], vec!["Apache-2.0".to_string()]]
        );
        assert_eq!(parse("GPL (>= 2)")[0][0], "GPL-2.0-or-later");
        assert_eq!(parse("GPL-2 | GPL-3")[1][0], "GPL-3.0-only");
        assert_eq!(parse("BSD_3_clause + file LICENSE")[0][0], "BSD-3-Clause");
        assert_eq!(parse("MIT/Apache-2.0").len(), 2);
        assert_eq!(
            parse("Apache-2.0 WITH LLVM-exception")[0][0],
            "Apache-2.0 WITH LLVM-exception"
        );
        assert_eq!(parse("BSD License")[0][0], "BSD-3-Clause");
        assert_eq!(
            parse("GNU Library or Lesser General Public License (LGPL)")[0][0],
            "LGPL-2.0-or-later"
        );
        assert_eq!(
            parse("GNU General Public License (GPL)")[0][0],
            "GPL-2.0-or-later"
        );
        assert_eq!(parse("")[0][0], "unknown");
    }

    #[test]
    fn the_known_rules_hold() {
        assert_eq!(check("MIT", "GPL-3.0-only"), Verdict::Fine);
        assert!(matches!(
            check("Apache-2.0", "GPL-2.0-only"),
            Verdict::Conflict(_)
        ));
        assert_eq!(check("Apache-2.0", "GPL-3.0-or-later"), Verdict::Fine);
        assert!(matches!(
            check("GPL-2.0-only", "GPL-3.0-only"),
            Verdict::Conflict(_)
        ));
        assert_eq!(check("GPL-2.0-or-later", "GPL-3.0-only"), Verdict::Fine);
        assert!(matches!(check("GPL-3.0-only", "MIT"), Verdict::Copyleft(_)));
        assert!(matches!(
            check("AGPL-3.0-only", "GPL-3.0-only"),
            Verdict::Note(_)
        ));
        assert!(matches!(
            check("LGPL-2.1-or-later", "MIT"),
            Verdict::Note(_)
        ));
        assert!(matches!(check("SSPL-1.0", "MIT"), Verdict::Conflict(_)));
        // ArcticDB's: source-available until each version's change date, then Apache-2.0
        assert!(matches!(
            check("Business Source License 1.1", "MIT"),
            Verdict::Note(_)
        ));
        assert!(matches!(
            check("LGPL-3.0-only", "GPL-2.0-only"),
            Verdict::Conflict(_)
        ));
        assert!(matches!(check("", "MIT"), Verdict::Unknown(_)));
        // a dual-licensed dependency: the alternative that fits is chosen
        assert_eq!(check("GPL-3.0-only OR MIT", "Apache-2.0"), Verdict::Fine);
        assert_eq!(check("MIT OR Apache-2.0", "GPL-2.0-only"), Verdict::Fine);
        // a dual-licensed project: either side may be the one that fits
        assert_eq!(check("Apache-2.0", "GPL-2.0-only OR MIT"), Verdict::Fine);
        // AND: every part must fit
        assert!(matches!(
            check("MIT AND GPL-3.0-only", "MIT"),
            Verdict::Copyleft(_)
        ));
    }

    #[test]
    fn candidates_drop_what_a_dependency_rules_out() {
        let d = |l: &str| Dep {
            eco: "R",
            name: "x".into(),
            version: "1".into(),
            license: l.into(),
        };
        // a GPL-3.0 dependency leaves the GPL family, which can be relicensed to version 3
        let c = could_use(&[d("GPL-3.0-only")]);
        assert_eq!(
            c,
            vec!["GPL-2.0-or-later", "GPL-3.0-or-later", "AGPL-3.0-or-later"]
        );
        // an Apache-2.0 dependency rules out nothing on the list
        assert_eq!(
            could_use(&[d("MIT"), d("Apache-2.0")]).len(),
            CANDIDATES.len()
        );
        // a GPL-2.0-only one: only GPL-2.0-or-later, and only because it can be used as version 2
        assert!(could_use(&[d("GPL-2.0-only")]).contains(&"GPL-2.0-or-later"));
    }

    #[test]
    fn a_project_licence_is_read_from_its_manifest_or_licence_file() {
        let t = std::env::temp_dir().join(format!("pwlic{}", std::process::id()));
        std::fs::create_dir_all(&t).unwrap();
        std::fs::write(t.join("DESCRIPTION"), "Package: x\nLicense: GPL (>= 3)\n").unwrap();
        assert_eq!(own(&t).as_deref(), Some("GPL (>= 3)"));
        std::fs::remove_file(t.join("DESCRIPTION")).unwrap();
        std::fs::write(
            t.join("LICENSE"),
            "MIT License\n\nPermission is hereby granted, free of charge, to any person",
        )
        .unwrap();
        assert_eq!(own(&t).as_deref(), Some("MIT"));
        std::fs::remove_dir_all(&t).unwrap();
    }
}
