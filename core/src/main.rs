use jarwiz::{agent, banner, config, lab, mcp, ollama, prov, skills, sys, up};

use std::io::Read;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "jarwiz: let any AI model try packages in a throwaway library, with a replayable record

usage:
  jarwiz que [-m MODEL] [--allow-install] [--steps N] [--json] [-q] QUESTION
  jarwiz serve [--allow-install] [--lab DIR]      MCP server on stdio (Claude Code, Codex, ...)
  jarwiz run [FILE|-]                              run R code in a new lab
  jarwiz replay LAB                                re-run a lab, report what changed
  jarwiz labs                                      list labs
  jarwiz add PKG...                                install R packages into your own library, with dependencies:
                                                   pkg (CRAN), user/pkg (r-universe), github:owner/repo[@ref]
  jarwiz skill add SOURCE | list | show NAME | rm NAME
                                                   skills (SKILL.md folders) from github:owner/repo[/path][@ref]
                                                   or a git URL; Claude Code and Hermes skills are read too
  jarwiz up [--apply] [--json] [MANAGER...]        list (or apply) updates for every package manager found
  jarwiz model                                     show which model would be used
  jarwiz models                                    every model jarwiz can use here (Ollama local + cloud, APIs)
  jarwiz config [list | get K | set K V | unset K]  settings, saved for every run (see `jarwiz config`)
  jarwiz doctor                                    what jarwiz can use on this machine
  jarwiz version

MODEL: ollama[:name] | ollama-cloud[:name] | openai[:name] | openrouter[:name] | anthropic[:name] | claude[:name] | compat:name | mock
       default: JARWIZ_MODEL, else the first of ANTHROPIC_API_KEY, OPENAI_API_KEY, OPENROUTER_API_KEY,
       Claude Code on PATH, a local Ollama model
env:   JARWIZ_HOME (labs folder), JARWIZ_RSCRIPT, JARWIZ_CRAN, JARWIZ_TIMEOUT (seconds per R call)";

fn lab_path(arg: &str) -> PathBuf {
    let p = PathBuf::from(arg);
    if p.is_dir() {
        p
    } else {
        lab::home().join("labs").join(arg)
    }
}

struct Opts {
    model: Option<String>,
    allow_install: bool,
    steps: usize,
    json: bool,
    quiet: bool,
    lab: Option<PathBuf>,
    apply: bool,
    rest: Vec<String>,
}

fn opts(args: &[String]) -> Result<Opts, String> {
    let mut o = Opts {
        model: None,
        allow_install: std::env::var("JARWIZ_ALLOW_INSTALL").is_ok_and(|v| v == "1"),
        steps: std::env::var("JARWIZ_STEPS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(25),
        json: false,
        quiet: false,
        lab: None,
        apply: false,
        rest: vec![],
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().cloned().ok_or(format!("{a} needs a value"));
        match a.as_str() {
            "-m" | "--model" => o.model = Some(val()?),
            "--allow-install" => o.allow_install = true,
            "--steps" => o.steps = val()?.parse().map_err(|_| "--steps needs a number")?,
            "--json" => o.json = true,
            "-q" | "--quiet" => o.quiet = true,
            "--lab" => o.lab = Some(lab_path(&val()?)),
            "--apply" => o.apply = true,
            s if s.starts_with('-') && s.len() > 1 => return Err(format!("unknown option {s}")),
            _ => o.rest.push(a.clone()),
        }
    }
    Ok(o)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match go(&args) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("jarwiz: {e}");
            ExitCode::from(2)
        }
    }
}

fn go(args: &[String]) -> Result<ExitCode, String> {
    config::apply(&lab::home());
    let cmd = args.first().map(String::as_str).unwrap_or("banner");
    let o = opts(args.get(1..).unwrap_or(&[]))?;
    let h = lab::home();
    match cmd {
        "que" => {
            let q = o.rest.join(" ");
            if q.trim().is_empty() {
                return Err("que needs a question".into());
            }
            let p = prov::Prov::parse(o.model.as_deref())?;
            let mut lab = match o.lab {
                Some(d) => lab::Lab::open(d, o.allow_install),
                None => lab::Lab::new(&h, o.allow_install),
            }
            .map_err(|e| e.to_string())?;
            lab.live = !o.quiet;
            lab.interactive = !o.quiet && sys::interactive();
            if !o.quiet {
                eprintln!(
                    "jarwiz {} | model {} | lab {}{}",
                    env!("CARGO_PKG_VERSION"),
                    p.label(),
                    lab.id(),
                    if o.allow_install {
                        " | installs allowed"
                    } else {
                        ""
                    }
                );
                eprintln!("  note: R code runs as you, in a separate process (no sandbox yet)");
                match up::days_since(&h) {
                    Some(d) if d < 7 => {}
                    Some(d) => eprintln!("  tip: last update check {d} days ago: run `jarwiz up`"),
                    None => {
                        eprintln!("  tip: run `jarwiz up` to see outdated packages on this machine")
                    }
                }
            }
            let r = agent::que(&p, &mut lab, &q, o.steps, o.quiet)?;
            if o.json {
                println!("{}", r.json());
            } else {
                println!("{}", r.answer.trim());
                if !o.quiet {
                    eprintln!(
                        "\n[{} steps, {} tokens in, {} out, {:.1} s, lab {}]",
                        r.steps, r.tin, r.tout, r.secs, r.lab
                    );
                }
            }
            Ok(ExitCode::SUCCESS)
        }
        "serve" => {
            mcp::serve(mcp::State::new(h, o.lab, o.allow_install)).map_err(|e| e.to_string())?;
            Ok(ExitCode::SUCCESS)
        }
        "run" => {
            let src = o.rest.first().map(String::as_str).unwrap_or("-");
            let code = if src == "-" {
                let mut s = String::new();
                std::io::stdin()
                    .read_to_string(&mut s)
                    .map_err(|e| e.to_string())?;
                s
            } else {
                std::fs::read_to_string(src).map_err(|e| format!("{src}: {e}"))?
            };
            let mut lab = lab::Lab::new(&h, false).map_err(|e| e.to_string())?;
            let out = lab.run_r("run", &code, &serde_json::json!({"code": code}));
            print!("{}", out.stdout);
            eprint!("{}", out.stderr);
            if !o.quiet {
                eprintln!(
                    "[lab {} | {:.2} s | status {}]",
                    lab.id(),
                    out.secs,
                    out.status
                );
            }
            Ok(if out.ok() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            })
        }
        "skill" => {
            let (sub, arg) = (
                o.rest.first().map(String::as_str).unwrap_or("list"),
                o.rest.get(1),
            );
            match (sub, arg) {
                ("list", _) => {
                    for k in skills::list(&h) {
                        println!(
                            "{:<28} {:<8} {}",
                            k.name,
                            k.from,
                            k.description.chars().take(90).collect::<String>()
                        );
                    }
                }
                ("add", Some(src)) => {
                    for n in skills::add(&h, src)? {
                        println!("installed skill {n}");
                    }
                }
                ("show", Some(n)) => println!("{}", skills::read(&h, n)?),
                ("rm", Some(n)) => {
                    skills::remove(&h, n)?;
                    println!("removed skill {n}");
                }
                _ => {
                    return Err(
                        "usage: jarwiz skill add SOURCE | list | show NAME | rm NAME".into(),
                    )
                }
            }
            Ok(ExitCode::SUCCESS)
        }
        "config" => {
            println!("{}", config::cli(&h, &o.rest)?.trim_end());
            Ok(ExitCode::SUCCESS)
        }
        "doctor" => {
            print!("{}", config::doctor(&h));
            Ok(ExitCode::SUCCESS)
        }
        "add" => {
            if o.rest.is_empty() {
                return Err("add needs package names".into());
            }
            Ok(if add(&h, &o.rest)? {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            })
        }
        "up" => {
            if o.apply {
                let ok = up::apply(&h, &o.rest)?;
                return Ok(if ok {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::from(1)
                });
            }
            if !o.quiet && !o.json {
                eprintln!("checking package managers (read-only) ...");
            }
            let (txt, js) = up::report(&up::check(&o.rest));
            let _ = std::fs::create_dir_all(h.join("up"));
            let _ = std::fs::write(h.join("up").join("last"), lab::now_id());
            if o.json {
                println!("{js}");
            } else {
                print!("{txt}");
                println!(
                    "run `jarwiz up --apply` to update (root-only managers are printed, not run)"
                );
            }
            Ok(ExitCode::SUCCESS)
        }
        "replay" => {
            let id = o.rest.first().ok_or("replay needs a lab id or folder")?;
            let (rep, same) = lab::replay(&h, &lab_path(id)).map_err(|e| format!("{id}: {e}"))?;
            print!("{rep}");
            Ok(if same {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            })
        }
        "labs" => {
            let mut v: Vec<_> = std::fs::read_dir(h.join("labs"))
                .map(|d| d.flatten().collect())
                .unwrap_or_default();
            v.sort_by_key(|e| e.file_name());
            for e in v {
                let q = std::fs::read_to_string(e.path().join("que.json"))
                    .ok()
                    .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
                    .and_then(|j| j["question"].as_str().map(String::from))
                    .unwrap_or_default();
                println!(
                    "{}  {}",
                    e.file_name().to_string_lossy(),
                    q.chars().take(80).collect::<String>()
                );
            }
            Ok(ExitCode::SUCCESS)
        }
        "models" => {
            print!("{}", models());
            Ok(ExitCode::SUCCESS)
        }
        "model" => {
            println!("{}", prov::Prov::parse(o.model.as_deref())?.label());
            Ok(ExitCode::SUCCESS)
        }
        "banner" => {
            banner::show();
            Ok(ExitCode::SUCCESS)
        }
        "version" | "--version" | "-V" => {
            println!("jarwiz {}", env!("CARGO_PKG_VERSION"));
            Ok(ExitCode::SUCCESS)
        }
        "help" | "--help" | "-h" => {
            println!("{USAGE}");
            Ok(ExitCode::SUCCESS)
        }
        c => Err(format!("unknown command {c:?}\n\n{USAGE}")),
    }
}

fn models() -> String {
    let mut s = String::new();
    let have = |k: &str| std::env::var(k).map(|v| !v.is_empty()).unwrap_or(false);
    for (spec, ok, why) in [
        (
            "anthropic",
            have("ANTHROPIC_API_KEY") || have("ANTHROPIC_AUTH_TOKEN"),
            "ANTHROPIC_API_KEY",
        ),
        ("openai", have("OPENAI_API_KEY"), "OPENAI_API_KEY"),
        (
            "openrouter",
            have("OPENROUTER_API_KEY"),
            "OPENROUTER_API_KEY",
        ),
        ("ollama-cloud", have("OLLAMA_API_KEY"), "OLLAMA_API_KEY"),
        ("claude", prov::on_path("claude"), "Claude Code on PATH"),
    ] {
        s.push_str(&format!(
            "{:<44} {}\n",
            spec,
            if ok {
                "ready".to_string()
            } else {
                format!("needs {why}")
            }
        ));
    }
    match ollama::local() {
        None => s.push_str(&format!(
            "ollama:...                                   not running at {}\n",
            ollama::base()
        )),
        Some(mut ms) => {
            ms.sort_by(|a, b| (a.cloud, &a.name).cmp(&(b.cloud, &b.name)));
            let pulled: Vec<String> = ms.iter().map(|m| m.name.clone()).collect();
            for m in &ms {
                let size = if m.cloud {
                    "cloud".to_string()
                } else {
                    format!("{:.1} GB", m.gb)
                };
                let tools = if m.caps.is_empty() {
                    "tools?"
                } else if m.tools() {
                    "tools"
                } else {
                    "NO TOOLS"
                };
                s.push_str(&format!(
                    "ollama:{:<37} {:<9} {:<8} ctx {:<7} {}\n",
                    m.name,
                    size,
                    tools,
                    m.ctx,
                    m.caps.join(",")
                ));
            }
            let more: Vec<String> = ollama::catalogue()
                .into_iter()
                .filter(|c| !pulled.contains(c))
                .collect();
            if !more.is_empty() {
                s.push_str(&format!(
                    "\nalso on ollama.com ({}), pulled on first use:\n",
                    more.len()
                ));
                for c in more {
                    s.push_str(&format!("ollama:{c}\n"));
                }
            }
        }
    }
    s
}

/// Install into the user's own R library (first writable one; R_LIBS_USER is created if needed),
/// using their normal R settings. Missing system libraries are offered for install, then retried.
fn add(home: &std::path::Path, pkgs: &[String]) -> Result<bool, String> {
    let lib = "local({ w <- .libPaths()[file.access(.libPaths(), 2) == 0]; if (!length(w)) { d <- Sys.getenv(\"R_LIBS_USER\"); dir.create(d, recursive = TRUE, showWarnings = FALSE); .libPaths(d); w <- d }; message(\"installing into \", w[1]); w[1] })";
    let code = lab::install_code(lib, pkgs)?;
    let dir = home.join("add");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let f = dir.join(format!("{}.R", lab::now_id()));
    std::fs::write(&f, &code).map_err(|e| e.to_string())?;
    let go = || {
        let mut c = std::process::Command::new(lab::rscript());
        c.arg(&f);
        lab::exec_live(
            &mut c,
            std::time::Duration::from_secs(7200),
            Some(|l: &str| lab::progress(l) || l.starts_with("installing into")),
        )
        .map_err(|e| format!("cannot start {}: {e}", lab::rscript()))
    };
    let mut out = go()?;
    if !out.ok() && sys::offer(&format!("{}\n{}", out.stdout, out.stderr)) {
        out = go()?;
    }
    // the compiler log stays in the record; show the result table
    let table = out
        .stdout
        .rfind("package installed")
        .map(|i| &out.stdout[out.stdout[..i].rfind('\n').map_or(0, |j| j + 1)..])
        .unwrap_or(&out.stdout);
    print!("{table}");
    if !out.ok() {
        eprintln!("{}", lab::clip(out.stderr.trim(), 3000));
        let h = sys::hints(&format!("{}\n{}", out.stdout, out.stderr));
        if !h.is_empty() {
            eprintln!("{h}");
        }
    }
    let rec = serde_json::json!({"pkgs": pkgs, "ok": out.ok(), "secs": out.secs, "script": f, "stdout": out.stdout, "stderr": out.stderr});
    let _ = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("log.jsonl"))
        .and_then(|mut w| {
            use std::io::Write;
            writeln!(w, "{rec}")
        });
    Ok(out.ok())
}
