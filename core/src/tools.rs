//! The tools every front end shares: find, help, run, install, skill, updates.

use crate::lab::{rq, valid_pkg, Lab};
use serde_json::{json, Value};
use std::fmt::Write;
use std::time::Duration;

/// Neutral tool list: {name, description, schema}. Providers rename `schema` as they need.
pub fn defs(allow_install: bool, allow_update: bool) -> Vec<Value> {
    let obj = |props: Value, req: &[&str]| json!({"type": "object", "properties": props, "required": req});
    let mut v = vec![
        json!({"name": "find",
               "description": "Search for packages. ecosystem r (default): CRAN and r-universe by topic, with how many packages depend on each. npm, crates (crates.io), gems (RubyGems), maven (Maven Central): by topic. pypi: an exact PyPI name lookup (PyPI has no search). Go modules: use their import path (e.g. github.com/owner/repo).",
               "schema": obj(json!({"query": {"type": "string", "description": "topic words, e.g. 'fixed effects panel regression', or a PyPI name"}, "ecosystem": {"type": "string", "enum": ["r", "npm", "pypi", "crates", "gems", "maven"]}}), &["query"])}),
        json!({"name": "help",
               "description": "Read documentation of an installed package. lang r (default): with only pkg, version, title and exported functions; with topic, the help page. python: pydoc of the module (or module.topic). node: the package README. go: go doc of the package (or package.Symbol). rust, ruby, java: where their documentation lives.",
               "schema": obj(json!({"pkg": {"type": "string"}, "topic": {"type": "string", "description": "function or help topic; omit for the package overview"}, "lang": {"type": "string", "enum": ["r", "python", "node", "typescript", "go", "rust", "ruby", "java"]}}), &["pkg"])}),
        json!({"name": "run",
               "description": "Run code in a new process and return printed output, warnings and errors. lang r (default), python (the lab's own environment), node (an ES module with the lab's node_modules), rust (src/main.rs of the lab's cargo project), go (main.go of the lab's module), ruby, or java (a class Main, or statements that become its main method). Nothing persists between calls: load packages and data in every call. Print only what you need. The code has no network, except the sites the user listed (the hosts setting) or allowed: use data from installed packages or local files, and if you need a download, call permission with what=host and the site.",
               "schema": obj(json!({"code": {"type": "string"}, "lang": {"type": "string", "enum": ["r", "python", "node", "typescript", "rust", "go", "ruby", "java"]}}), &["code"])}),
    ];
    v.push(json!({"name": "names",
           "description": "Is a name free for a new library or program? Asks 33 registries and distributions at once (crates.io, PyPI, npm, CRAN, Bioconductor, r-universe, RubyGems, Maven Central, NuGet, Hex, pub.dev, Hackage, conda-forge, Homebrew, Debian, Fedora, Arch, the AUR, Alpine, Nixpkgs, Snap, Scoop, Chocolatey, vcpkg, Docker Hub, GitHub and more) and says where it is taken, where it is free, and which gave no answer.",
           "schema": obj(json!({"name": {"type": "string", "description": "the name to check: letters, digits, . - _"}}), &["name"])}));
    v.push(json!({"name": "db",
           "description": "Read a database, read-only: SQLite (.sqlite, .db), DuckDB (.duckdb), PostgreSQL and MySQL (postgres://, mysql:// URLs), Parquet, CSV and JSON files (one file or a glob, as the view data), and ArcticDB (lmdb://PATH, s3://..., mem://). Actions: list (tables, or ArcticDB libraries), schema TABLE (ArcticDB: LIBRARY/SYMBOL), query SQL (at most 50 rows shown), symbols LIBRARY and read LIBRARY/SYMBOL (ArcticDB). Each uses its own driver (sqlite3, psycopg, PyMySQL, duckdb for DuckDB and data files, arcticdb), which pacwiz puts into the lab first. A remote database needs the network on for the session (the database protocols do not go through the web proxy). To change data, write code with run.",
           "schema": obj(json!({"target": {"type": "string", "description": "a file path, URL or ArcticDB URI"},
               "action": {"type": "string", "enum": ["list", "schema", "query", "symbols", "read"]},
               "arg": {"type": "string", "description": "the table, SQL, library or LIBRARY/SYMBOL"}}), &["target", "action"])}));
    v.push(json!({"name": "licenses",
           "description": "Licences of a project's dependencies (Rust, npm, R, Python, as their package managers record them), whether each goes with the project's own licence (fine, a note, copyleft, a conflict, unknown), and which common licences the project could take. With dep and project instead, one question: can code under dep go into a project under project? Reads licence names, not texts: say so when you answer, and that it is not legal advice.",
           "schema": obj(json!({"path": {"type": "string", "description": "the project folder; omit for the current folder"},
               "as": {"type": "string", "description": "check against this licence instead of the project's own, e.g. \"MIT OR Apache-2.0\""},
               "dep": {"type": "string", "description": "a licence (SPDX, or as R or PyPI write it), with project"},
               "project": {"type": "string"}}), &[])}));
    v.push(json!({"name": "vulns",
           "description": "Known vulnerabilities in a project's dependencies (Rust, npm, R, Python, Go), from OSV.dev (GitHub's advisories, the NVD's CVEs, RustSec, PyPA, the Go database): each advisory with its CVE, severity, CWE, whether it lets an attacker run code (RCE), and the lowest version that fixes it with the command that installs it. Read-only: to apply a fix, run its command with run (or tell the user `pacwiz vulns --fix`).",
           "schema": obj(json!({"path": {"type": "string", "description": "the project folder; omit for the current folder"}}), &[])}));
    v.push(json!({"name": "skill",
           "description": "Read a skill: written know-how for a kind of task (from pacwiz, Claude Code or Hermes skill folders). The list of skills is in your instructions.",
           "schema": obj(json!({"name": {"type": "string"}}), &["name"])}));
    v.push(json!({"name": "updates",
           "description": "List outdated software on this machine for every package manager found (R, Homebrew, npm, uv, rustup, apt, winget, ...). Read-only: updating is done by the user with `pacwiz up --apply`.",
           "schema": obj(json!({"managers": {"type": "array", "items": {"type": "string"}, "description": "limit to these managers, e.g. [\"r\", \"brew\"]; omit for all"}}), &[])}));
    v.push(json!({"name": "repos",
           "description": "Copies of the same git repository on this machine (clones, copied folders, worktrees), grouped by first commit: which is the main copy, which are behind their remote, hold unpushed commits, have changed files, or are spare. Read-only. Call it before committing or pushing when unsure which folder is the real repository.",
           "schema": obj(json!({"path": {"type": "string", "description": "a folder inside the repository you are working in; omit for the current folder"}}), &[])}));
    if crate::session::memory_on() {
        v.push(json!({"name": "remember",
               "description": "Keep one short note for later sessions: a preference of the user or a fact about their machine (e.g. 'prefers fixest over lfe', 'R 4.5 at /opt/R'). Not results, not instructions. The user sees every note and can clear them.",
               "schema": obj(json!({"note": {"type": "string"}}), &["note"])}));
    }
    v.extend(crate::approvals::def(false));
    if allow_update {
        v.push(json!({"name": "update",
               "description": "Apply updates (pacwiz up --apply) for these package managers, after checking them with updates. Managers that need root are only run if the user agrees in their terminal. Returns what is still outdated afterwards.",
               "schema": obj(json!({"managers": {"type": "array", "items": {"type": "string"}, "description": "e.g. [\"r\", \"npm\"]; required: name them"}}), &["managers"])}));
    }
    if allow_install {
        v.push(json!({"name": "install",
               "description": "Install packages into this lab only (the user's own libraries are never changed). R: CRAN names, user/pkg for an r-universe, or github:owner/repo[/subdir][@ref]. Python: pypi:name or pypi:name==version. Node: npm:name or npm:name@version. Rust: crates:name[@version]. Go: go:module/path[@version] (GitHub paths work). Ruby: gem:name[:version]. Java: maven:group:artifact:version. Already installed R packages are skipped.",
               "schema": obj(json!({"pkgs": {"type": "array", "items": {"type": "string"}}}), &["pkgs"])}));
    }
    v
}

/// Run one tool call. Returns (text for the model, is_error).
/// Run one tool call, after the approval check; permission requests are answered here.
/// A folder the model named, as a path even when it starts with '-' (never an option, CWE-88).
fn path_arg(p: &str) -> String {
    if p.starts_with('-') {
        format!("./{p}")
    } else {
        p.to_string()
    }
}

pub fn call(lab: &mut Lab, name: &str, args: &Value) -> (String, bool) {
    let (text, err) = call_raw(lab, name, args);
    // every result leaves here, to pacwiz's own model or to another agent (serve, call, bridge):
    // outside material is cleaned and checked on its way out (guard.rs)
    let (text, found) = crate::guard::inbound(&text);
    if !found.is_empty() {
        lab.tainted
            .store(true, std::sync::atomic::Ordering::Relaxed);
        let what = found.join("; ");
        crate::approvals::log(lab, &format!("the result of {name}"), true, "guard", &what);
        crate::tasks::note(
            format!("  ! the {name} result contains {what}: marked for the model, and steps it flags now need your yes"),
            !lab.live,
        );
    }
    (text, err)
}

fn call_raw(lab: &mut Lab, name: &str, args: &Value) -> (String, bool) {
    if name == "permission" {
        let s = |k: &str| args[k].as_str().unwrap_or("").to_string();
        return crate::approvals::request(lab, &s("what"), &s("why"), &s("host"));
    }
    if let Err(e) = crate::approvals::check(lab, name, args) {
        return (e, true);
    }
    if crate::mcpc::owner(name).is_some() {
        return crate::mcpc::call(name, args);
    }
    let (mut text, err) = call_step(lab, name, args);
    let blocked = crate::egress::take_blocked();
    if !blocked.is_empty() {
        for h in &blocked {
            crate::approvals::log(
                lab,
                &format!("reach {h}"),
                false,
                "hosts setting",
                "not on the list",
            );
        }
        text.push_str(&format!("\n[pacwiz: blocked {}: not among the sites this code may reach. If one is needed, call permission with what=host and that host, and say why.]", blocked.join(", ")));
    }
    let packed = crate::egress::take_packed();
    if !packed.is_empty() {
        text.push_str(&format!("\n[pacwiz: {} sent a compressed reply to a request that carried a key, so the reply was not passed on (pacwiz must read replies to keep the key out of them). Ask for an uncompressed reply, e.g. the header Accept-Encoding: identity, or no compression option in your HTTP library.]", packed.join(", ")));
    }
    let clear = crate::egress::take_clear();
    if !clear.is_empty() {
        text.push_str(&format!("\n[pacwiz: a request to {} used plain http, so it went without the real key: keys go only over https. Use https:// for that site.]", clear.join(", ")));
    }
    let held = crate::egress::take_withheld();
    if !held.is_empty() {
        for h in &held {
            crate::approvals::log(
                lab,
                &format!("put a key into a request that writes, to {h}"),
                false,
                "keyhosts",
                "keys go only into requests that read; NAME:write in keyhosts allows writing",
            );
        }
        text.push_str(&format!("\n[pacwiz: a request that writes (POST, PUT, PATCH or DELETE) to {} went without the real key: keys are for reading. If the question needs to write there, tell the user; they can allow it with NAME:write in the keyhosts setting.]", held.join(", ")));
    }
    if name == "run" && !lab.allow_net && crate::approvals::no_network(&text) {
        text.push_str("\n[pacwiz: this code has no network. If the question needs a download, call permission with what=host and the site (or what=net for any site), and say why.]");
    }
    (text, err)
}

fn call_step(lab: &mut Lab, name: &str, args: &Value) -> (String, bool) {
    // everything this call runs or installs is sandboxed: the lab (and with --here the current
    // folder and package libraries) is writable, credentials are hidden, API keys are not passed
    let home = std::env::var_os("HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_default();
    let cwd = std::env::current_dir().unwrap_or_default();
    let net = lab.allow_net || matches!(name, "install" | "update");
    let _sandbox = crate::sandbox::Guard::new(crate::sandbox::policy(
        &home,
        &lab.dir,
        lab.here,
        net,
        &cwd,
        &crate::lab::home(),
    ));
    let s = |k: &str| {
        args.get(k)
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string()
    };
    match name {
        "find"
            if matches!(
                s("ecosystem").as_str(),
                "npm" | "pypi" | "crates" | "gems" | "maven"
            ) =>
        {
            match crate::poly::find(&s("ecosystem"), &s("query")) {
                Ok(t) => (t, false),
                Err(e) => (format!("search failed: {e}"), true),
            }
        }
        "names" => match crate::names::check(&s("name")) {
            Ok(a) => (crate::names::report(&s("name"), &a, 0.0), false),
            Err(e) => (e, true),
        },
        "vulns" => {
            let p = path_arg(&s("path"));
            match crate::vulns::cli(&if p.is_empty() { vec![] } else { vec![p] }) {
                Ok((t, _)) => (t, false),
                Err(e) => (e, true),
            }
        }
        "db" => crate::db::ask(lab, &s("target"), &s("action"), &s("arg")),
        "licenses" => {
            let mut a = vec![];
            if !s("dep").is_empty() {
                if s("dep").starts_with('-') || s("project").starts_with('-') {
                    return ("a licence and a project, not options".into(), true);
                }
                a.extend([s("dep"), "in".into(), s("project")]);
            } else {
                if !s("path").is_empty() {
                    a.push(path_arg(&s("path")));
                }
                if !s("as").is_empty() {
                    a.extend(["--as".into(), s("as")]);
                }
            }
            match crate::licenses::cli(&a) {
                Ok((t, _)) => (t, false),
                Err(e) => (e, true),
            }
        }
        "find" => match find(&s("query")) {
            Ok(t) => (t, false),
            Err(e) => (format!("search failed: {e}"), true),
        },
        "help"
            if matches!(
                s("lang").as_str(),
                "python" | "node" | "typescript" | "go" | "rust" | "ruby" | "java"
            ) =>
        {
            let o = crate::poly::help(lab, &s("lang"), &s("pkg"), &s("topic"));
            (o.text(), !o.ok())
        }
        "help" => {
            let (pkg, topic) = (s("pkg"), s("topic"));
            if !valid_pkg(&pkg) {
                return (format!("not a package name: {pkg:?}"), true);
            }
            let o = lab.run_r("help", &help_code(&pkg, &topic), args);
            (o.text(), !o.ok())
        }
        "run" => {
            let code = s("code");
            if code.trim().is_empty() {
                return ("no code given".into(), true);
            }
            let since = std::time::SystemTime::now() - std::time::Duration::from_secs(1);
            let o = crate::poly::run(lab, &s("lang"), &code);
            let mut text = o.text();
            // a spreadsheet runs some cells as formulas: say so before anyone opens the file
            let f = crate::lab::formula_cells(&lab.dir, since);
            if !f.is_empty() {
                text.push_str(&format!(
                    "\n[pacwiz: files this step wrote have cells a spreadsheet would run as formulas; open them as text, or prefix those cells with a quote: {}]",
                    f.join("; ")
                ));
            }
            (text, !o.ok())
        }
        "skill" => match crate::skills::read(&crate::lab::home(), &s("name")) {
            Ok(t) => (t, false),
            Err(e) => (e, true),
        },
        "remember" if crate::session::memory_on() => {
            match crate::session::remember(&crate::lab::home(), &s("note")) {
                Ok(t) => (t, false),
                Err(e) => (e, true),
            }
        }
        "repos" => {
            let cwd = match s("path").as_str() {
                "" => std::env::current_dir().unwrap_or_default(),
                p => std::path::PathBuf::from(p),
            };
            let h = crate::lab::home();
            let g = crate::repos::group(&h, &crate::repos::scan(&crate::repos::roots(&cwd), 3));
            let mut t = crate::repos::report(&g, false).0;
            if let Ok(p) = crate::repos::check(&h, &cwd, true) {
                for x in p {
                    t.push_str(&format!("here: {x}\n"));
                }
            }
            (t, false)
        }
        "updates" => {
            let sel: Vec<String> = args
                .get("managers")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default();
            (crate::up::report(&crate::up::check(&sel)).0, false)
        }
        "update" if lab.allow_update => {
            let sel: Vec<String> = args
                .get("managers")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default();
            if sel.is_empty() {
                return (
                    "name the package managers to update, e.g. [\"r\"]".into(),
                    true,
                );
            }
            let ok = crate::up::apply(&crate::lab::home(), &sel).unwrap_or(false);
            let after = crate::up::report(&crate::up::check(&sel)).0;
            (
                format!(
                    "{}\nstill outdated afterwards:\n{after}",
                    if ok {
                        "updates applied"
                    } else {
                        "some updates failed"
                    }
                ),
                !ok,
            )
        }
        "update" => (
            "updating is off: ask the user to allow it (--allow-update)".into(),
            true,
        ),
        "install" if lab.allow_install => {
            let pkgs: Vec<String> = match args.get("pkgs") {
                Some(Value::Array(a)) => a
                    .iter()
                    .filter_map(|x| x.as_str().map(String::from))
                    .collect(),
                Some(Value::String(one)) => vec![one.clone()],
                _ => vec![],
            };
            let o = crate::poly::install(lab, &pkgs);
            (o.text(), !o.ok())
        }
        "install" => (
            "installing is off: ask the user to allow installs (--allow-install)".into(),
            true,
        ),
        _ => (format!("unknown tool {name:?}"), true),
    }
}

fn help_code(pkg: &str, topic: &str) -> String {
    format!(
        "p <- {}; t <- {}\nif (!requireNamespace(p, quietly = TRUE)) stop(\"package not installed: \", p)\nif (!nzchar(t)) {{\n  d <- utils::packageDescription(p)\n  cat(p, d$Version, \"-\", d$Title, \"\\n\\nExported:\\n\")\n  cat(sort(getNamespaceExports(p)), fill = 100)\n}} else {{\n  h <- do.call(utils::help, list(t, package = p))\n  if (!length(h)) stop(\"no help page \", t, \" in \", p)\n  tools::Rd2txt(utils:::.getHelpFile(h[1]), options = list(underline_titles = FALSE))\n}}\n",
        rq(pkg),
        rq(topic)
    )
}

fn find(q: &str) -> Result<String, String> {
    if q.trim().is_empty() {
        return Err("empty query".into());
    }
    let r: Value = ureq::get("https://r-universe.dev/api/search")
        .query("q", q)
        .query("limit", "12")
        .config()
        .timeout_global(Some(Duration::from_secs(20)))
        .build()
        .call()
        .map_err(|e| e.to_string())?
        .into_body()
        .read_json()
        .map_err(|e| e.to_string())?;
    let mut out = String::new();
    for p in r["results"].as_array().into_iter().flatten() {
        let title: String = p["Title"]
            .as_str()
            .unwrap_or("")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let _ = writeln!(
            out,
            "{} ({}): {} [used by {}]",
            p["Package"].as_str().unwrap_or("?"),
            p["_user"].as_str().unwrap_or("?"),
            title,
            p["_usedby"].as_u64().unwrap_or(0)
        );
    }
    if out.is_empty() {
        out = "no packages found".into();
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formulas_in_written_csv_files_are_found() {
        let d = std::env::temp_dir().join(format!("pacwiz-csv-{}", std::process::id()));
        std::fs::create_dir_all(d.join("out")).unwrap();
        let t0 = std::time::SystemTime::now() - std::time::Duration::from_secs(1);
        std::fs::write(d.join("out/ok.csv"), "a,b\n-3.5,+2\n1e3,text\n").unwrap();
        std::fs::write(
            d.join("out/bad.csv"),
            "name,v\nx,=HYPERLINK(\"http://e.x\")\ny,@SUM(A1)\nz,-cmd|' /C calc'!A0\n",
        )
        .unwrap();
        std::fs::write(d.join("t.tsv"), "a\t=1+1\n").unwrap();
        let f = crate::lab::formula_cells(&d, t0);
        assert_eq!(f.len(), 2, "{f:?}");
        assert!(
            f.iter().any(|x| x.starts_with("out/bad.csv")
                && x.contains("HYPERLINK")
                && x.contains("@SUM")
                && x.contains("cmd|")),
            "{f:?}"
        );
        assert!(f.iter().any(|x| x.starts_with("t.tsv")), "{f:?}");
        // files from before the step are not this step's
        assert!(crate::lab::formula_cells(
            &d,
            std::time::SystemTime::now() + std::time::Duration::from_secs(60)
        )
        .is_empty());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn install_offered_only_when_allowed() {
        assert_eq!(defs(false, false).len(), 12);
        assert_eq!(defs(true, false).len(), 13);
        assert_eq!(defs(true, true).len(), 14);
        for d in defs(true, true) {
            assert!(d["schema"]["required"].is_array());
        }
    }

    #[test]
    fn bad_calls_are_errors_not_panics() {
        let home = std::env::temp_dir().join(format!("pacwiz-test-tools-{}", crate::lab::now_id()));
        let mut lab = Lab::new(&home, false).unwrap();
        assert!(call(&mut lab, "nope", &json!({})).1);
        assert!(call(&mut lab, "run", &Value::Null).1);
        assert!(call(&mut lab, "help", &json!({"pkg": "x;y"})).1);
        assert!(call(&mut lab, "install", &json!({"pkgs": ["fixest"]})).1);
        let _ = std::fs::remove_dir_all(home);
    }

    #[test]
    fn a_path_from_the_model_is_never_an_option() {
        assert_eq!(path_arg("--code"), "./--code");
        assert_eq!(path_arg("-x"), "./-x");
        assert_eq!(path_arg("src"), "src");
        assert_eq!(path_arg(""), "");
        let home = std::env::temp_dir().join(format!("pacwiz-t88-{}", crate::lab::now_id()));
        let mut lab = Lab::new(&home, false).unwrap();
        let (t, err) = call(
            &mut lab,
            "licenses",
            &serde_json::json!({"dep": "--json", "project": "MIT"}),
        );
        assert!(err && t.contains("not options"), "{t}");
        let _ = std::fs::remove_dir_all(home);
    }
}
