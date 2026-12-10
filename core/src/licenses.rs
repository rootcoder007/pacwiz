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
    // no nested parentheses; real-world dependency licences are flat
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
    /// the package's own licence file, where the package manager keeps it
    pub file: Option<std::path::PathBuf>,
}

/// LICENSE, LICENCE, COPYING (any case, any extension) in a package's folder.
pub fn licence_file(dir: &Path) -> Option<std::path::PathBuf> {
    let mut v: Vec<_> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let n = p
                .file_name()
                .map(|n| n.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            p.is_file() && (n.starts_with("licen") || n.starts_with("copying"))
        })
        .collect();
    v.sort();
    v.into_iter().next()
}

/// The project's tools (cargo, its venv's python) read its config and may be replaced by whoever
/// can write the folder, which can be the model's code: through lab::exec they run sandboxed
/// during a tool call, as the model's own code does (CWE-653). From the command line they run as
/// you, on the project you named.
fn out(cmd: &mut Command) -> Option<String> {
    let o = crate::lab::exec_max(cmd, std::time::Duration::from_secs(300), 64 << 20).ok()?;
    o.ok().then_some(o.stdout)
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

/// Whether the project's rust-toolchain(.toml) names a toolchain by folder: rustup would run
/// that folder's cargo, which whoever writes the project wrote.
fn toolchain_path(dir: &Path) -> bool {
    ["rust-toolchain.toml", "rust-toolchain"].iter().any(|f| {
        std::fs::read_to_string(dir.join(f)).is_ok_and(|s| {
            s.lines().any(|l| {
                l.trim_start()
                    .strip_prefix("path")
                    .is_some_and(|r| r.trim_start().starts_with('='))
            })
        })
    })
}
/// The toolchain rustup runs for you outside any project, else stable.
fn own_toolchain() -> String {
    Command::new("rustup")
        .arg("default")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| {
            String::from_utf8_lossy(&o.stdout)
                .split_whitespace()
                .next()
                .map(String::from)
        })
        .unwrap_or_else(|| "stable".into())
}
/// Every dependency the project's own package manager has resolved, with the licence it records.
/// Returns the dependencies and, per ecosystem that could not be read, why.
pub fn deps(dir: &Path) -> (Vec<Dep>, Vec<String>) {
    let mut v = vec![];
    let mut why = vec![];
    if dir.join("Cargo.toml").exists() && toolchain_path(dir) {
        why.push(
            "Rust: rust-toolchain.toml names a folder (path = ...) whose cargo would run as you; \
             not read"
                .into(),
        );
    } else if dir.join("Cargo.toml").exists() {
        // a project's .cargo/config.toml may name a rustc or a wrapper for cargo to run: the
        // environment wins over it, so cargo runs the real rustc (to learn its version) only;
        // RUSTUP_TOOLCHAIN wins over its rust-toolchain.toml the same way
        match out(Command::new("cargo")
            .args(["metadata", "--format-version", "1"])
            .env("RUSTUP_TOOLCHAIN", own_toolchain())
            .env("RUSTC", "rustc")
            .env("CARGO_BUILD_RUSTC", "rustc")
            .env("RUSTC_WRAPPER", "")
            .env("CARGO_BUILD_RUSTC_WRAPPER", "")
            .env("RUSTC_WORKSPACE_WRAPPER", "")
            .env("CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER", "")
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
                        file: p["manifest_path"]
                            .as_str()
                            .and_then(|m| Path::new(m).parent().and_then(licence_file)),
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
                            file: licence_file(&p),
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
for (p in all) { x <- if (p %in% rownames(ip)) ip[p, c("Version","License")] else c("", "not installed"); cat(p, x[1], x[2], find.package(p, quiet = TRUE)[1], sep = "\t"); cat("\n") }"#;
        match out(Command::new("Rscript")
            .args(["--vanilla", "-e", r])
            .current_dir(dir))
        {
            Some(s) => {
                for l in s.lines() {
                    let f: Vec<&str> = l.split('\t').collect();
                    if f.len() >= 3 {
                        v.push(Dep {
                            eco: "R",
                            file: f
                                .get(3)
                                .filter(|d| !d.is_empty())
                                .and_then(|d| licence_file(Path::new(d))),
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
        .map(|p| p.to_string_lossy().into_owned());
        // never this machine's own Python: what it has installed says nothing of the project
        let Some(py) = py else {
            why.push("Python: no .venv or venv here to read installed packages from (pacwiz vulns reads the pins in requirements files)".into());
            v.sort_by(|a, b| (a.eco, &a.name).cmp(&(b.eco, &b.name)));
            v.dedup_by(|a, b| a.eco == b.eco && a.name == b.name && a.version == b.version);
            return (v, why);
        };
        let code = r#"import importlib.metadata as m
for d in m.distributions():
    md = d.metadata
    cs = [c.split("::")[-1].strip() for c in md.get_all("Classifier") or [] if c.startswith("License ::")]
    free = (md.get("License") or "").strip().splitlines()
    lic = md.get("License-Expression") or " OR ".join(cs) or (free[0][:80] if free else "")
    lf = next((str(d.locate_file(f)) for f in (d.files or []) if f.name.lower().startswith(("licen", "copying"))), "")
    print(md["Name"], d.version, lic, lf, sep="\t")"#;
        match out(Command::new(&py).args(["-I", "-c", code]).current_dir(dir)) {
            Some(s) => {
                for l in s.lines() {
                    let f: Vec<&str> = l.splitn(4, '\t').collect();
                    if f.len() >= 3 && !matches!(f[0], "pip" | "setuptools" | "wheel") {
                        v.push(Dep {
                            eco: "PyPI",
                            name: f[0].into(),
                            version: f[1].into(),
                            license: f[2].into(),
                            file: f
                                .get(3)
                                .map(|p| p.trim())
                                .filter(|p| !p.is_empty())
                                .map(std::path::PathBuf::from),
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

/// A licence that changes on a date (BUSL-1.1 and the like): its terms, from the package's own
/// licence file.
#[derive(Debug, PartialEq, Eq)]
pub struct Dated {
    /// a fixed date (y, m, d), or years after the version's release
    pub when: When,
    pub to: String,
    pub grant: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum When {
    On((i32, u32, u32)),
    YearsAfterRelease(i32),
}

/// A field of a BUSL header: "Name:" and the lines under it, up to the next field.
fn field(text: &str, name: &str) -> Option<String> {
    let mut out = String::new();
    let mut on = false;
    for l in text.lines() {
        let t = l.trim();
        if let Some(rest) = t.strip_prefix(name) {
            on = true;
            out.push_str(rest.trim_start_matches(':').trim());
            continue;
        }
        if on {
            let is_field = t.split_once(':').is_some_and(|(k, _)| {
                !k.is_empty() && k.len() < 30 && k.chars().all(|c| c.is_alphabetic() || c == ' ')
            });
            if t.is_empty() || is_field || t.starts_with("**") || t.starts_with("Notice") {
                break;
            }
            out.push(' ');
            out.push_str(t);
        }
    }
    on.then(|| out.split_whitespace().collect::<Vec<_>>().join(" "))
}

fn ymd(s: &str) -> Option<(i32, u32, u32)> {
    // on bytes: licence text is not always ASCII, and a str cut mid-character panics
    let b = s.as_bytes();
    let num = |w: &[u8]| std::str::from_utf8(w).ok()?.parse::<u32>().ok();
    for w in b.windows(10) {
        if w[4] == b'-'
            && w[7] == b'-'
            && w.iter()
                .enumerate()
                .all(|(j, c)| j == 4 || j == 7 || c.is_ascii_digit())
        {
            let (y, m, d) = (num(&w[..4])?, num(&w[5..7])?, num(&w[8..])?);
            if (1..=12).contains(&m) && (1..=31).contains(&d) {
                return Some((y as i32, m, d));
            }
        }
    }
    None
}

/// The dated terms in a licence text, if it has them.
pub fn dated(text: &str) -> Option<Dated> {
    let date = field(text, "Change Date")?;
    let to = field(text, "Change License").unwrap_or_default();
    let grant = field(text, "Additional Use Grant").unwrap_or_default();
    let when = if let Some(d) = ymd(&date) {
        When::On(d)
    } else {
        let l = date.to_lowercase();
        let words = [
            ("one", 1),
            ("two", 2),
            ("three", 3),
            ("four", 4),
            ("five", 5),
            ("six", 6),
        ];
        // the number right before "year(s)": "version 1.0 ... two years" is two years
        let w: Vec<&str> = l
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .collect();
        let n = w
            .iter()
            .position(|x| x.starts_with("year"))
            .filter(|i| *i > 0)
            .and_then(|i| {
                let x = w[i - 1];
                x.parse::<i32>()
                    .ok()
                    .or_else(|| words.iter().find(|y| y.0 == x).map(|y| y.1))
            })
            // "999999999 years" is no date: it would overflow the year (CWE-190)
            .filter(|n| (0..=100).contains(n))?;
        if !l.contains("year") || !l.contains("release") {
            return None;
        }
        When::YearsAfterRelease(n)
    };
    Some(Dated {
        when,
        to: one(&to),
        grant,
    })
}

/// Today (UTC) as (y, m, d).
pub fn today() -> (i32, u32, u32) {
    civil(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs() / 86_400) as i64,
    )
}

/// Days since 1970-01-01 as (y, m, d): civil from days (Howard Hinnant's algorithm).
fn civil(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = (yoe + era * 400) as i32 + i32::from(m <= 2);
    (y, m, d)
}

/// Where a registry tells when a version was released.
fn release_url(eco: &str, name: &str, version: &str) -> Option<String> {
    Some(match eco {
        "PyPI" => format!("https://pypi.org/pypi/{name}/{version}/json"),
        "npm" => format!("https://registry.npmjs.org/{name}"),
        "crates" => format!("https://crates.io/api/v1/crates/{name}/{version}"),
        "R" => format!("https://crandb.r-pkg.org/{name}/{version}"),
        _ => return None,
    })
}

/// The release time in a registry's answer.
fn release_date(eco: &str, v: &Value, version: &str) -> Option<String> {
    let s = match eco {
        "PyPI" => &v["urls"][0]["upload_time_iso_8601"],
        "npm" => &v["time"][version],
        "crates" => &v["version"]["created_at"],
        "R" => &v["Date/Publication"],
        _ => return None,
    };
    s.as_str().map(String::from)
}

/// When this version of a package was released, from its registry.
pub fn released(eco: &str, name: &str, version: &str) -> Option<(i32, u32, u32)> {
    let url = release_url(eco, name, version)?;
    crate::tls();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(15)))
        .user_agent("pacwiz (https://github.com/rootcoder007/pacwiz)")
        .build()
        .into();
    let v: Value = agent.get(&url).call().ok()?.body_mut().read_json().ok()?;
    ymd(&release_date(eco, &v, version)?)
}

/// A dated licence, worked out for this version on `now`: which licence holds, and why.
pub fn resolve(
    d: &Dated,
    release: Option<(i32, u32, u32)>,
    now: (i32, u32, u32),
) -> (Option<String>, String) {
    let change = match d.when {
        When::On(x) => Some(x),
        When::YearsAfterRelease(n) => release.and_then(|(y, m, dd)| {
            Some((
                y.checked_add(n)?,
                m,
                if m == 2 && dd == 29 { 28 } else { dd },
            ))
        }),
    };
    let to = if d.to.is_empty() {
        "its Change License".to_string()
    } else {
        d.to.clone()
    };
    match change {
        Some(c) if c <= now => (
            Some(d.to.clone()),
            format!("BUSL-1.1 until {}-{:02}-{:02}; this version is past that, so it is under {to} now", c.0, c.1, c.2),
        ),
        Some(c) => (
            None,
            format!(
                "BUSL-1.1 until {}-{:02}-{:02}, then {to}; until then its Additional Use Grant: {}",
                c.0,
                c.1,
                c.2,
                if d.grant.is_empty() { "none written".into() } else { d.grant.chars().take(200).collect::<String>() }
            ),
        ),
        None => (None, format!("BUSL-1.1, becoming {to} some years after each release; this version's release date could not be found")),
    }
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
        .map(|d| {
            let v = check(&d.license, &own);
            // a licence that changes on a date: work out which one holds for this version today
            if parse(&d.license).iter().flatten().any(|l| l == "BUSL-1.1") {
                if let Some(t) = d
                    .file
                    .as_ref()
                    .and_then(|f| std::fs::read_to_string(f).ok())
                    .and_then(|t| dated(&t))
                {
                    let rel = matches!(t.when, When::YearsAfterRelease(_))
                        .then(|| released(d.eco, &d.name, &d.version))
                        .flatten();
                    let (now_under, why) = resolve(&t, rel, today());
                    return match now_under {
                        Some(l) if !l.is_empty() => {
                            let v2 = check(&l, &own);
                            let detail = match &v2 {
                                Verdict::Fine => String::new(),
                                Verdict::Note(w)
                                | Verdict::Copyleft(w)
                                | Verdict::Conflict(w)
                                | Verdict::Unknown(w) => format!("; {w}"),
                            };
                            (
                                d.clone(),
                                match v2 {
                                    Verdict::Fine | Verdict::Note(_) => {
                                        Verdict::Note(format!("{why}{detail}"))
                                    }
                                    other => other,
                                },
                            )
                        }
                        _ => (d.clone(), Verdict::Note(why)),
                    };
                }
            }
            (d.clone(), v)
        })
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
            // names, versions and licences come from registries and project files: printable only
            let t = crate::guard::term;
            s += &format!(
                "  {} {} {}  [{}]  {}\n",
                d.eco,
                t(&d.name),
                t(&d.version),
                if d.license.is_empty() {
                    "none".into()
                } else {
                    t(&d.license)
                },
                t(why)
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

    const ARCTIC: &str = "Licensor:             Man Group Operations Limited\n\nLicensed Work:        ArcticDB\n\nAdditional Use Grant: You may make use of the Licensed Work under the\n                      terms of this License, provided that you may not\n                      use the Licensed Work for a Database Service.\n\nChange Date:          For ArcticDB version 1.0 and all later version\n                      releases the change date is two years as of the\n                      release date of the respective version.\n\nChange License:       Apache License, version 2.0\n\nFor information about alternative licensing arrangements\n";

    #[test]
    fn a_dated_licence_is_read_and_worked_out() {
        let d = dated(ARCTIC).unwrap();
        assert_eq!(d.when, When::YearsAfterRelease(2));
        assert_eq!(d.to, "Apache-2.0");
        assert!(
            d.grant.starts_with("You may make use") && d.grant.ends_with("Database Service."),
            "{}",
            d.grant
        );
        // released 2023-03-01: Apache-2.0 since 2025-03-01
        let (l, why) = resolve(&d, Some((2023, 3, 1)), (2026, 12, 9));
        assert_eq!(l.as_deref(), Some("Apache-2.0"));
        assert!(why.contains("2025-03-01") && why.contains("past"), "{why}");
        // released 2026-11-20: BUSL until 2028-11-20, with its grant
        let (l, why) = resolve(&d, Some((2026, 11, 20)), (2026, 12, 9));
        assert_eq!(l, None);
        assert!(
            why.contains("2028-11-20") && why.contains("Database Service"),
            "{why}"
        );
        // a fixed date
        let fixed = dated("Change Date: 2024-01-01\nChange License: GPL-2.0-or-later\n").unwrap();
        assert_eq!(fixed.when, When::On((2024, 1, 1)));
        assert_eq!(
            resolve(&fixed, None, (2026, 12, 9)).0.as_deref(),
            Some("GPL-2.0-or-later")
        );
        // no release date found: said, not guessed
        assert!(resolve(&d, None, (2026, 12, 9))
            .1
            .contains("could not be found"));
        assert!(dated("MIT License").is_none());
        assert_eq!(ymd("é 2024-02-29T10:00"), Some((2024, 2, 29)));
        assert_eq!(ymd("9999-99-99"), None);
        let t = today();
        assert!(t.0 >= 2026 && (1..=12).contains(&t.1) && (1..=31).contains(&t.2));
    }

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
            file: None,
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

    /// Every alias in one(), as the package managers write them, and its SPDX identifier.
    const ALIASES: &[(&str, &str)] = &[
        ("mit", "MIT"),
        ("mit license", "MIT"),
        ("expat", "MIT"),
        ("mit license (mit)", "MIT"),
        ("apache", "Apache-2.0"),
        ("apache software license", "Apache-2.0"),
        ("bsd 3 clause", "BSD-3-Clause"),
        ("bsd-3-clause", "BSD-3-Clause"),
        ("bsd license", "BSD-3-Clause"),
        ("bsd", "BSD-3-Clause"),
        ("bsd 2 clause", "BSD-2-Clause"),
        ("bsd-2-clause", "BSD-2-Clause"),
        ("isc", "ISC"),
        ("isc license", "ISC"),
        ("isc license (iscl)", "ISC"),
        ("gpl-2", "GPL-2.0-only"),
        ("gpl-2.0", "GPL-2.0-only"),
        ("gpl-2.0-only", "GPL-2.0-only"),
        ("gnu general public license v2 (gplv2)", "GPL-2.0-only"),
        ("gplv2", "GPL-2.0-only"),
        ("gpl (>= 2)", "GPL-2.0-or-later"),
        ("gpl (>= 2.0)", "GPL-2.0-or-later"),
        ("gpl", "GPL-2.0-or-later"),
        ("gpl-2.0+", "GPL-2.0-or-later"),
        ("gpl-2.0-or-later", "GPL-2.0-or-later"),
        (
            "gnu general public license v2 or later (gplv2+)",
            "GPL-2.0-or-later",
        ),
        ("gplv2+", "GPL-2.0-or-later"),
        ("gpl-3", "GPL-3.0-only"),
        ("gpl-3.0", "GPL-3.0-only"),
        ("gpl-3.0-only", "GPL-3.0-only"),
        ("gnu general public license v3 (gplv3)", "GPL-3.0-only"),
        ("gplv3", "GPL-3.0-only"),
        ("gpl (>= 3)", "GPL-3.0-or-later"),
        ("gpl (>= 3.0)", "GPL-3.0-or-later"),
        ("gpl-3.0+", "GPL-3.0-or-later"),
        ("gpl-3.0-or-later", "GPL-3.0-or-later"),
        (
            "gnu general public license v3 or later (gplv3+)",
            "GPL-3.0-or-later",
        ),
        ("gplv3+", "GPL-3.0-or-later"),
        ("lgpl-2.1", "LGPL-2.1-only"),
        ("lgpl-2.1-only", "LGPL-2.1-only"),
        (
            "gnu lesser general public license v2 (lgplv2)",
            "LGPL-2.1-only",
        ),
        ("lgpl (>= 2.1)", "LGPL-2.1-or-later"),
        ("lgpl-2.1+", "LGPL-2.1-or-later"),
        ("lgpl-2.1-or-later", "LGPL-2.1-or-later"),
        ("lgpl (>= 2)", "LGPL-2.1-or-later"),
        ("lgpl", "LGPL-2.1-or-later"),
        ("lgpl-2", "LGPL-2.1-or-later"),
        (
            "gnu lesser general public license v2 or later (lgplv2+)",
            "LGPL-2.1-or-later",
        ),
        ("lgpl-3", "LGPL-3.0-only"),
        ("lgpl-3.0", "LGPL-3.0-only"),
        ("lgpl-3.0-only", "LGPL-3.0-only"),
        (
            "gnu lesser general public license v3 (lgplv3)",
            "LGPL-3.0-only",
        ),
        ("lgpl (>= 3)", "LGPL-3.0-or-later"),
        ("lgpl-3.0+", "LGPL-3.0-or-later"),
        ("lgpl-3.0-or-later", "LGPL-3.0-or-later"),
        (
            "gnu lesser general public license v3 or later (lgplv3+)",
            "LGPL-3.0-or-later",
        ),
        ("agpl-3", "AGPL-3.0-only"),
        ("agpl-3.0", "AGPL-3.0-only"),
        ("agpl-3.0-only", "AGPL-3.0-only"),
        ("gnu affero general public license v3", "AGPL-3.0-only"),
        ("agpl (>= 3)", "AGPL-3.0-or-later"),
        ("agpl-3.0+", "AGPL-3.0-or-later"),
        ("agpl-3.0-or-later", "AGPL-3.0-or-later"),
        (
            "gnu affero general public license v3 or later (agplv3+)",
            "AGPL-3.0-or-later",
        ),
        ("mpl-2.0", "MPL-2.0"),
        ("mpl 2.0", "MPL-2.0"),
        ("cc0", "CC0-1.0"),
        ("cc0-1.0", "CC0-1.0"),
        ("unlicense", "Unlicense"),
        ("the unlicense (unlicense)", "Unlicense"),
        ("unlimited", "LicenseRef-Unlimited"),
        ("psf", "PSF-2.0"),
        ("psf-2.0", "PSF-2.0"),
        ("zlib", "Zlib"),
        ("zlib/libpng", "Zlib"),
        ("boost", "BSL-1.0"),
        ("bsl-1.0", "BSL-1.0"),
        ("artistic-2.0", "Artistic-2.0"),
        ("artistic license 2.0", "Artistic-2.0"),
        ("busl-1.1", "BUSL-1.1"),
        ("bsl-1.1", "BUSL-1.1"),
        ("unlicensed", "LicenseRef-Proprietary"),
        ("proprietary", "LicenseRef-Proprietary"),
    ];

    #[test]
    fn every_alias_names_its_spdx_licence_in_any_case() {
        for (a, want) in ALIASES {
            assert_eq!(one(a), *want, "{a}");
            assert_eq!(one(&a.to_uppercase()), *want, "{a} in capitals");
        }
        // the branches that match a part of the name, and what is trimmed or kept
        for (a, want) in [
            ("New BSD License", "BSD-3-Clause"),
            ("Revised BSD", "BSD-3-Clause"),
            ("BSD 3-Clause License", "BSD-3-Clause"),
            ("BSD_3_clause + file LICENSE", "BSD-3-Clause"),
            ("Simplified BSD", "BSD-2-Clause"),
            ("FreeBSD License", "BSD-2-Clause"),
            ("BSD 2-Clause", "BSD-2-Clause"),
            ("Apache License, Version 2.0", "Apache-2.0"),
            ("Apache License 1.1", "Apache License 1.1"),
            ("Mozilla Public License 2.0 (MPL 2.0)", "MPL-2.0"),
            ("Public Domain", "CC0-1.0"),
            ("GNU Lesser General Public License", "LGPL-2.0-or-later"),
            ("GNU Library General Public License", "LGPL-2.0-or-later"),
            ("GNU Affero General Public License", "AGPL-3.0-or-later"),
            ("GNU General Public License", "GPL-2.0-or-later"),
            ("Python Software Foundation License", "PSF-2.0"),
            ("Boost Software License 1.0", "BSL-1.0"),
            ("Business Source License 1.1", "BUSL-1.1"),
            ("Other/Proprietary License", "LicenseRef-Proprietary"),
            ("MIT + file LICENSE", "MIT"),
            ("MIT + file LICENCE", "MIT"),
            ("\"MIT\"", "MIT"),
            (
                "apache 2.0 WITH LLVM-exception",
                "Apache-2.0 WITH LLVM-exception",
            ),
            ("EPL-2.0", "EPL-2.0"),
            ("Some Licence", "Some Licence"),
            ("", "unknown"),
        ] {
            assert_eq!(one(a), want, "{a:?}");
        }
    }

    #[test]
    fn parentheses_come_off_one_name_only() {
        assert_eq!(unwrap("(MIT)"), "MIT");
        assert_eq!(unwrap("( MIT )"), "MIT");
        assert_eq!(
            unwrap("(MIT AND (BSD-3-Clause))"),
            "(MIT AND (BSD-3-Clause))"
        );
        assert_eq!(unwrap("GPL (>= 2)"), "GPL (>= 2)");
    }

    fn says(v: &Verdict, what: &str) -> bool {
        match v {
            Verdict::Note(w)
            | Verdict::Copyleft(w)
            | Verdict::Conflict(w)
            | Verdict::Unknown(w) => w.contains(what),
            Verdict::Fine => false,
        }
    }

    #[test]
    fn each_rule_of_pair_holds_and_only_where_it_should() {
        use Verdict::*;
        let k = |d: &str, p: &str| rank(&pair(d, p));
        assert!(says(&pair("CC-BY-4.0", "MIT"), "content"));
        assert!(matches!(pair("EPL-2.0", "GPL-3.0-only"), Conflict(_)));
        assert!(matches!(pair("EPL-2.0", "MIT"), Note(_)));
        assert!(
            matches!(pair("MPL-2.0", "GPL-3.0-only"), Note(_)),
            "only EPL meets the GPL this way"
        );
        assert!(says(&pair("CC-BY-SA-4.0", "GPL-3.0-only"), "one way only"));
        assert!(says(&pair("CC-BY-SA-4.0", "AGPL-3.0-only"), "one way only"));
        assert!(matches!(pair("CC-BY-SA-4.0", "MIT"), Copyleft(_)));
        assert!(matches!(pair("LGPL-3.0-only", "GPL-2.0-only"), Conflict(_)));
        assert!(matches!(pair("LGPL-3.0-only", "MIT"), Note(_)));
        assert!(matches!(pair("LGPL-2.1-only", "GPL-2.0-only"), Note(_)));
        assert!(says(&pair("MPL-2.0", "GPL-2.0-only"), "secondary-licence"));
        assert!(says(&pair("MPL-2.0", "MIT"), "changes to its own files"));
        assert!(says(&pair("MPL-2.0", "LGPL-2.1-only"), "secondary-licence"));
        assert!(matches!(pair("Apache-2.0", "GPL-2.0-only"), Conflict(_)));
        assert_eq!(pair("Apache-2.0", "GPL-3.0-only"), Fine);
        assert!(matches!(pair("GPL-2.0-only", "GPL-3.0-only"), Conflict(_)));
        assert!(matches!(pair("GPL-2.0-only", "AGPL-3.0-only"), Conflict(_)));
        assert!(matches!(pair("GPL-3.0-only", "GPL-2.0-only"), Conflict(_)));
        assert!(matches!(pair("AGPL-3.0-only", "GPL-2.0-only"), Conflict(_)));
        assert!(says(
            &pair("AGPL-3.0-only", "GPL-3.0-only"),
            "over a network"
        ));
        assert_eq!(pair("AGPL-3.0-only", "AGPL-3.0-only"), Fine);
        assert_eq!(pair("GPL-2.0-or-later", "GPL-3.0-only"), Fine);
        assert!(says(
            &pair("GPL-3.0-only", "LicenseRef-Proprietary"),
            "closed program"
        ));
        assert!(matches!(pair("GPL-3.0-only", "MIT"), Copyleft(_)));
        assert!(!says(&pair("GPL-3.0-only", "MIT"), "network"));
        assert!(says(&pair("AGPL-3.0-only", "MIT"), "over a network"));
        assert!(says(&pair("BUSL-1.1", "MIT"), "Change Date"));
        assert!(says(
            &pair("LicenseRef-Proprietary", "MIT"),
            "not an open-source"
        ));
        assert!(says(&pair("unknown", "MIT"), "no licence recorded"));
        assert!(says(&pair("Foo-1.0", "MIT"), "not a licence pacwiz knows"));
        assert_eq!(k("MIT WITH x", "GPL-2.0-only WITH y"), 0);
    }

    #[test]
    fn of_equal_choices_the_first_is_kept() {
        // both alternatives give a note: the first one stands
        assert!(says(&check("MPL-2.0 OR LGPL-2.1-only", "MIT"), "MPL-2.0"));
        assert!(says(
            &check("LGPL-2.1-only OR MPL-2.0", "MIT"),
            "LGPL-2.1-only"
        ));
        assert_eq!(check("GPL-3.0-only OR MIT", "MIT"), Verdict::Fine);
    }

    fn tmp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("pacwiz-lic-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn a_licence_file_is_a_file_named_for_one() {
        let d = tmp("lf");
        std::fs::create_dir(d.join("LICENSES")).unwrap();
        std::fs::write(d.join("README"), "x").unwrap();
        assert_eq!(
            licence_file(&d),
            None,
            "a folder and a README are not licence files"
        );
        std::fs::write(d.join("LICENCE.txt"), "x").unwrap();
        assert_eq!(licence_file(&d), Some(d.join("LICENCE.txt")));
        std::fs::write(d.join("COPYING"), "x").unwrap();
        assert_eq!(
            licence_file(&d),
            Some(d.join("COPYING")),
            "the first by name"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_projects_own_licence_from_each_place_it_is_written() {
        let d = tmp("own");
        let w = |f: &str, t: &str| std::fs::write(d.join(f), t).unwrap();
        assert_eq!(own(&d), None);
        // LICENSE texts, recognised by their words
        for (text, want) in [
            (
                "GNU AFFERO GENERAL PUBLIC LICENSE Version 3",
                "AGPL-3.0-only",
            ),
            (
                "GNU LESSER GENERAL PUBLIC LICENSE Version 3",
                "LGPL-3.0-only",
            ),
            (
                "GNU LESSER GENERAL PUBLIC LICENSE Version 2.1",
                "LGPL-2.1-only",
            ),
            ("GNU GENERAL PUBLIC LICENSE Version 3", "GPL-3.0-only"),
            ("GNU GENERAL PUBLIC LICENSE Version 2", "GPL-2.0-only"),
            ("Apache License\n   Version 2.0, January 2004", "Apache-2.0"),
            ("Mozilla Public License Version 2.0", "MPL-2.0"),
            (
                "Permission is hereby granted, free of charge, to any person",
                "MIT",
            ),
            (
                "Redistribution and use in source and binary forms ... Neither the name",
                "BSD-3-Clause",
            ),
            (
                "Redistribution and use in source and binary forms",
                "BSD-2-Clause",
            ),
            (
                "Permission to use, copy, modify, and/or distribute this software",
                "ISC",
            ),
            (
                "This is free and unencumbered software released",
                "Unlicense",
            ),
        ] {
            w("LICENSE", text);
            assert_eq!(own(&d).as_deref(), Some(want), "{text}");
        }
        // Apache without its version is not Apache-2.0; an unknown text gives the next file a turn
        w("LICENSE", "Apache License Version 1.1");
        assert_eq!(own(&d), None);
        w("COPYING", "Permission is hereby granted, free of charge");
        assert_eq!(own(&d).as_deref(), Some("MIT"));
        // pyproject: the expression, a table with text, and a table naming a file (skipped)
        w(
            "pyproject.toml",
            "[project]\nlicense = { file = \"LICENSE\" }\n",
        );
        assert_eq!(
            own(&d).as_deref(),
            Some("MIT"),
            "a file table is not a licence"
        );
        w(
            "pyproject.toml",
            "[project]\nlicense = { text = \"BSD-3-Clause\" }\n",
        );
        assert_eq!(own(&d).as_deref(), Some("BSD-3-Clause"));
        w(
            "pyproject.toml",
            "[project]\nlicense-expression = \"Apache-2.0\"\n",
        );
        assert_eq!(own(&d).as_deref(), Some("Apache-2.0"));
        w("pyproject.toml", "[project]\nlicense = \"\"\n");
        assert_eq!(
            own(&d).as_deref(),
            Some("MIT"),
            "an empty value is not a licence"
        );
        w("DESCRIPTION", "Package: x\nLicense: GPL (>= 2)\n");
        assert_eq!(own(&d).as_deref(), Some("GPL (>= 2)"));
        w("package.json", r#"{"license": "ISC"}"#);
        assert_eq!(own(&d).as_deref(), Some("ISC"));
        w("Cargo.toml", "[package]\nlicense = \"MIT OR Apache-2.0\"\n");
        assert_eq!(own(&d).as_deref(), Some("MIT OR Apache-2.0"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_field_runs_to_the_next_field_or_a_break() {
        let t = "Change Date: 2026-01-01\nChange License: MIT\n";
        assert_eq!(field(t, "Change Date").as_deref(), Some("2026-01-01"));
        assert_eq!(field(t, "Missing"), None);
        let g = "Additional Use Grant: a\n  b\n\nlater";
        assert_eq!(field(g, "Additional Use Grant").as_deref(), Some("a b"));
        // lines that only look like fields: a key of 30 characters or more, with a digit, or empty
        let long = format!(
            "A: x\n{}: y\nv2 x: z\n: w\nB: stop",
            "abcdefghij abcdefghij abcdefgh"
        );
        assert_eq!(
            field(&long, "A").as_deref(),
            Some("x abcdefghij abcdefghij abcdefgh: y v2 x: z : w")
        );
        assert_eq!(field("A: x\n**bold\nmore", "A").as_deref(), Some("x"));
        assert_eq!(field("A: x\nNotice that\nmore", "A").as_deref(), Some("x"));
    }

    #[test]
    fn a_date_is_four_two_two_digits_and_a_real_month_and_day() {
        assert_eq!(ymd("on 2026-12-09."), Some((2026, 12, 9)));
        assert_eq!(
            ymd("ü 2026-02-03"),
            Some((2026, 2, 3)),
            "not ASCII before it"
        );
        for bad in [
            "2026_12-09",
            "2026-12_09",
            "20a6-12-09",
            "2026-1x-09",
            "2026-13-01",
            "2026-00-01",
            "2026-12-32",
            "2026-12-00",
        ] {
            assert_eq!(ymd(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_change_date_in_years_needs_a_number_before_year_and_the_word_release() {
        let d = |when: &str| {
            dated(&format!("Change Date: {when}\nChange License: MIT\n")).map(|x| x.when)
        };
        assert_eq!(
            d("three years after its release"),
            Some(When::YearsAfterRelease(3))
        );
        assert_eq!(
            d("4 years from the release date"),
            Some(When::YearsAfterRelease(4))
        );
        assert_eq!(d("years after release"), None, "no number before 'years'");
        assert_eq!(
            d("two years after publication"),
            None,
            "not counted from a release"
        );
        assert_eq!(d("2030-01-01"), Some(When::On((2030, 1, 1))));
        // a year count that would overflow the year is no date (CWE-190)
        assert_eq!(d("2147483647 years after release"), None);
        assert_eq!(d("101 years after release"), None);
        assert_eq!(
            d("100 years after release"),
            Some(When::YearsAfterRelease(100))
        );
    }

    #[test]
    fn a_leap_day_release_changes_on_the_28th() {
        let t = Dated {
            when: When::YearsAfterRelease(2),
            to: "Apache-2.0".into(),
            grant: String::new(),
        };
        assert!(resolve(&t, Some((2024, 2, 29)), (2025, 1, 1))
            .1
            .contains("2026-02-28"));
        assert!(resolve(&t, Some((2024, 3, 29)), (2025, 1, 1))
            .1
            .contains("2026-03-29"));
        assert!(resolve(&t, Some((2024, 2, 28)), (2025, 1, 1))
            .1
            .contains("2026-02-28"));
        let (now, why) = resolve(&t, Some((2020, 1, 1)), (2025, 1, 1));
        assert_eq!(now.as_deref(), Some("Apache-2.0"));
        assert!(why.contains("past that")); // a huge count from elsewhere must not wrap into the past
        let far = Dated {
            when: When::YearsAfterRelease(i32::MAX),
            ..t
        };
        let (now, why) = resolve(&far, Some((2020, 1, 1)), (2025, 1, 1));
        assert!(now.is_none() && !why.contains("past that"), "{why}");
    }

    #[test]
    fn days_since_1970_are_dates() {
        assert_eq!(civil(0), (1970, 1, 1));
        assert_eq!(civil(-1), (1969, 12, 31));
        assert_eq!(civil(11016), (2000, 2, 29));
        assert_eq!(civil(11017), (2000, 3, 1));
        assert_eq!(civil(20796), (2026, 12, 9));
        assert_eq!(civil(47541), (2100, 3, 1));
        let (y, m, d) = today();
        assert!(y >= 2026 && (1..=12).contains(&m) && (1..=31).contains(&d));
    }

    #[test]
    fn release_dates_are_read_where_each_registry_keeps_them() {
        use serde_json::json;
        assert_eq!(
            release_url("PyPI", "a", "1.0").as_deref(),
            Some("https://pypi.org/pypi/a/1.0/json")
        );
        assert_eq!(
            release_url("npm", "a", "1.0").as_deref(),
            Some("https://registry.npmjs.org/a")
        );
        assert_eq!(
            release_url("crates", "a", "1.0").as_deref(),
            Some("https://crates.io/api/v1/crates/a/1.0")
        );
        assert_eq!(
            release_url("R", "a", "1.0").as_deref(),
            Some("https://crandb.r-pkg.org/a/1.0")
        );
        assert_eq!(release_url("Go", "a", "1.0"), None);
        let at =
            |eco: &str, v: serde_json::Value| release_date(eco, &v, "1.0").and_then(|s| ymd(&s));
        assert_eq!(
            at(
                "PyPI",
                json!({"urls": [{"upload_time_iso_8601": "2023-04-05T10:00:00Z"}]})
            ),
            Some((2023, 4, 5))
        );
        assert_eq!(
            at("npm", json!({"time": {"1.0": "2022-01-02T00:00:00Z"}})),
            Some((2022, 1, 2))
        );
        assert_eq!(
            at("crates", json!({"version": {"created_at": "2021-03-04"}})),
            Some((2021, 3, 4))
        );
        assert_eq!(
            at("R", json!({"Date/Publication": "2020-05-06 12:00:00 UTC"})),
            Some((2020, 5, 6))
        );
        assert_eq!(at("Go", json!({})), None);
    }

    #[test]
    fn the_report_counts_and_names_what_matters() {
        let dep = |l: &str| Dep {
            eco: "npm",
            name: "x".into(),
            version: "1".into(),
            license: l.into(),
            file: None,
        };
        let one_row = Report {
            own: "GPL-2.0-only".into(),
            rows: vec![(dep("Apache-2.0"), pair("Apache-2.0", "GPL-2.0-only"))],
            why: vec!["R: no R".into()],
            could: vec![],
        };
        let t = text(&one_row);
        assert!(
            t.contains("1 dependency:")
                && t.contains("1 conflicts")
                && t.contains("conflicts:\n  npm x 1  [Apache-2.0]")
        );
        assert!(t.contains("not read: R: no R") && t.contains("none of the common ones"));
        let none = Report {
            own: "MIT".into(),
            rows: vec![],
            why: vec![],
            could: vec![],
        };
        let t = text(&none);
        assert!(t.contains("0 dependencies") && !t.contains("could take"));
        let two = Report {
            own: "MIT".into(),
            rows: vec![
                (dep(""), Verdict::Unknown("no licence recorded".into())),
                (dep("MIT"), Verdict::Fine),
            ],
            why: vec![],
            could: vec!["MIT"],
        };
        let t = text(&two);
        assert!(
            t.contains("2 dependencies")
                && t.contains("[none]")
                && t.contains("could take with these dependencies: MIT")
        );
    }

    #[test]
    fn a_dated_licence_is_worked_out_for_the_installed_version() {
        let d = tmp("busl");
        std::fs::write(d.join("package.json"), r#"{"license": "MIT"}"#).unwrap();
        let pkg = |name: &str, lic: &str, text: Option<&str>| {
            let p = d.join("node_modules").join(name);
            std::fs::create_dir_all(&p).unwrap();
            std::fs::write(
                p.join("package.json"),
                format!(r#"{{"name": "{name}", "version": "1.0.0", {lic}}}"#),
            )
            .unwrap();
            if let Some(t) = text {
                std::fs::write(p.join("LICENSE"), t).unwrap();
            }
        };
        pkg(
            "past",
            r#""license": "BUSL-1.1""#,
            Some("Change Date: 2020-01-01\nChange License: Apache-2.0\n"),
        );
        pkg(
            "gpl",
            r#""license": "BUSL-1.1""#,
            Some("Change Date: 2020-01-01\nChange License: GPL-3.0-only\n"),
        );
        pkg("obj", r#""license": {"type": "ISC"}"#, None);
        pkg(
            "arr",
            r#""licenses": [{"type": "MIT"}, {"type": "Apache-2.0"}]"#,
            None,
        );
        let r = run(&d, None);
        let v = |n: &str| {
            r.rows
                .iter()
                .find(|(x, _)| x.name == n)
                .map(|(_, v)| v.clone())
                .unwrap()
        };
        assert!(says(&v("past"), "past that"), "{:?}", v("past"));
        assert!(
            matches!(v("gpl"), Verdict::Copyleft(_)),
            "what it is now, checked: {:?}",
            v("gpl")
        );
        assert_eq!(
            r.rows
                .iter()
                .find(|(x, _)| x.name == "obj")
                .unwrap()
                .0
                .license,
            "ISC"
        );
        assert_eq!(
            r.rows
                .iter()
                .find(|(x, _)| x.name == "arr")
                .unwrap()
                .0
                .license,
            "MIT OR Apache-2.0"
        );
        assert_eq!(run(&d, Some("GPL-2.0-only")).own, "GPL-2.0-only");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_command_line_answers_one_question_or_reads_a_folder() {
        let a = |v: &[&str]| cli(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        let (t, bad) = a(&["Apache-2.0", "in", "GPL-2.0-only"]).unwrap();
        assert!(bad && t.contains("conflict:"));
        let (t, bad) = a(&["MIT", "in", "Apache-2.0"]).unwrap();
        assert!(!bad && t.contains("in a project under Apache-2.0: fine"));
        let (t, bad) = a(&["MPL-2.0", "in", "MIT"]).unwrap();
        assert!(!bad && t.contains("fine: "));
        assert!(a(&["GPL-3.0-only", "in", "MIT"])
            .unwrap()
            .0
            .contains("copyleft: "));
        assert!(a(&["Foo", "in", "MIT"]).unwrap().0.contains("unknown: "));
        assert!(a(&["--as"]).is_err());
        let d = tmp("cli");
        let ds = d.to_string_lossy().to_string();
        let (t, bad) = a(&["--json", &ds]).unwrap();
        assert!(
            !bad && t.trim_start().starts_with('{'),
            "--json is a switch, not the folder"
        );
        let (t, _) = a(&[&ds, "--as", "MIT"]).unwrap();
        assert!(t.starts_with("project licence: MIT"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_toolchain_by_folder_is_not_run() {
        let d = tmp("tcpath");
        std::fs::write(d.join("Cargo.toml"), "[package]\nname = \"x\"\n").unwrap();
        std::fs::write(
            d.join("rust-toolchain.toml"),
            "[toolchain]\nchannel = \"stable\"\n",
        )
        .unwrap();
        assert!(!toolchain_path(&d));
        std::fs::write(
            d.join("rust-toolchain.toml"),
            "[toolchain]\npath = \"./evil\"\n",
        )
        .unwrap();
        assert!(toolchain_path(&d));
        let (v, why) = deps(&d);
        assert!(
            v.is_empty() && why.iter().any(|w| w.contains("path = ")),
            "{why:?}"
        );
        assert!(!own_toolchain().is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }
}
