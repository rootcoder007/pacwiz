use pacwiz::{
    agent, banner, chat, config, lab, mcp, ollama, prov, repos, secrets, setup, skills, sys, up,
};

use std::io::Read;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "pacwiz: an AI package manager and research agent (the package manager works without AI)

usage:
  pacwiz                                           in a terminal: questions one after another, /help for commands
  pacwiz setup                                     choose a model (and where to get one), keys, folders, preferences
  pacwiz aye [-m MODEL] [--allow-install] [--here] [--allow-update] [--net] [--data FILE]
             [--steps N] [--json] [-q] QUESTION
                                                   --here: your own R/Python, this folder, installs where packages
                                                   usually live; --data: a file to analyse
  pacwiz aye -c QUESTION                           continue the last session (its lab and earlier questions)
  pacwiz call TOOL [JSON] [--lab DIR] [--net]      run one tool here and print the result as JSON (local tools
                                                   for a cloud agent)
  pacwiz bridge tools | SESSION_ID [--lab DIR]     Claude Managed Agents: the custom tool definitions, or
                                                   run a session's tool calls here until it ends
  pacwiz memory [clear]                            the notes the model keeps between sessions
  pacwiz import [--yes]                            bring over memories, MCP servers, keys and the model from
                                                   Claude Code, Claude Desktop, Codex, Hermes, Cursor,
                                                   OpenCode, Gemini CLI and Antigravity (asks for each)
  pacwiz mcp [list | add NAME [-e K=V] -- CMD ARGS | rm NAME]
                                                   other MCP servers whose tools the model may use
  pacwiz serve [--allow-install] [--here] [--allow-update] [--lab DIR]      MCP server on stdio (Claude Code, Codex, ...)
  pacwiz run [FILE|-]                              run R code in a new lab
  pacwiz replay LAB                                re-run a lab, report what changed
  pacwiz labs                                      list labs
  pacwiz export LAB [DIR]                          the lab as an environment to rebuild without pacwiz: renv.lock,
                                                   requirements.txt, package.json, its steps, run.sh, a Dockerfile
  pacwiz name NAME... [--json]                     is a name free? asks 33 registries and distributions at once
  pacwiz license [DIR] [--as EXPR] [--json]         the licences of a project's dependencies, whether each goes
                                                   with the project's, and which licences it could take
  pacwiz connect [AGENT... | all] [--use-path]      register pacwiz with other agents (Claude Code, Codex, Cursor, VS Code,
                                                   Copilot, Gemini CLI, OpenCode, Hermes, Zed, Goose...); remove AGENT
  pacwiz review [DIR] [--json]                     an R package's review: goodpractice (R CMD check, coverage,
                                                   complexity, lintr, spelling) and srr's statistical standards
  pacwiz vulns [DIR] [--fix] [--json]              known vulnerabilities in the dependencies (OSV.dev): CVE,
                                                   severity, CWE, RCE, the fixed version; --fix installs it
  pacwiz vulns --code [DIR] [--json]               your own code, read by Semgrep's security rules (and pacwiz's
                                                   for code wrapping C crypto); nothing is run
  pacwiz db TARGET [ACTION [ARG]]                  read a database: SQLite, DuckDB, PostgreSQL, MySQL, Parquet/CSV, ArcticDB
                                                   (list, schema TABLE, query SQL, symbols LIB, read LIB/SYMBOL)
  pacwiz editor install nvim [DIR]                 the Neovim plugin (:Pacwiz, :PacwizRun, ...)
  pacwiz editor install obsidian VAULT              the Obsidian plugin (ask about a note, run its code blocks)
  pacwiz license DEP in PROJECT                     can code under DEP go into a PROJECT-licensed program?
  pacwiz add [--deps] PKG...                       install where packages usually live, with dependencies:
                                                   R pkg, user/pkg, github:owner/repo; pypi:, npm:, crates:,
                                                   go:, gem:, maven:group:artifact:version
                                                   --deps: theirs too, where newer (else offered)
  pacwiz skill add SOURCE | list | show NAME | rm NAME
                                                   skills (SKILL.md folders) from github:owner/repo[/path][@ref]
                                                   or a git URL; Claude Code and Hermes skills are read too
  pacwiz up [--apply] [--json] [MANAGER...]        list (or apply) updates for every package manager found
  pacwiz repos [DIR...] [--json]                   copies of the same repository: the main one, which are
                                                   behind, unpushed, changed, or spare
  pacwiz repos --on HOST,HOST                      the same across machines, over ssh (pacwiz on each):
                                                   which machine has the newest copy of each repository
  pacwiz repos check [--push] | check hook         is it safe to commit or push from here; `check hook`
                                                   reads a Claude Code PreToolUse call from stdin
  pacwiz repos sync [--apply] | tidy [--apply]     fast-forward main copies | move spare copies to the attic
  pacwiz repos main DIR | guard [DIR]              choose the main copy | install a pre-push check
  pacwiz model                                     show which model would be used
  pacwiz models                                    every model pacwiz can use here (Ollama local + cloud, APIs)
  pacwiz config [list | get K | set K V | unset K]  settings, saved for every run (see `pacwiz config`)
  pacwiz doctor                                    what pacwiz can use on this machine
  pacwiz audit                                     its security: settings that leave openings, and what was stopped
  pacwiz version

MODEL: ollama[:name] | ollama-cloud[:name] | openai[:name] | openrouter[:name] | gemini[:name] | deepseek[:name] | grok[:name] | muse[:name] | anthropic[:name] | claude[:name] | compat:name | mock
       default: PACWIZ_MODEL, else the first of ANTHROPIC_API_KEY, OPENAI_API_KEY, OPENROUTER_API_KEY,
       GEMINI_API_KEY, DEEPSEEK_API_KEY, XAI_API_KEY, MODEL_API_KEY, AWS_BEARER_TOKEN_BEDROCK, Claude Code on PATH, a local Ollama model
settings: `pacwiz config` lists them, each with its environment variable (PACWIZ_HOME: where labs live)";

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
    /// repos: also list repositories with one copy (for --on)
    all: bool,
    /// repos --on: other machines, over ssh
    on: Vec<String>,
    quiet: bool,
    lab: Option<PathBuf>,
    apply: bool,
    here: bool,
    allow_update: bool,
    data: Option<PathBuf>,
    push: bool,
    net: bool,
    cont: bool,
    rest: Vec<String>,
}

fn opts(args: &[String]) -> Result<Opts, String> {
    let mut o = Opts {
        model: None,
        allow_install: std::env::var("PACWIZ_ALLOW_INSTALL").is_ok_and(|v| v == "1"),
        steps: std::env::var("PACWIZ_STEPS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(25),
        json: false,
        all: false,
        on: vec![],
        quiet: false,
        lab: None,
        apply: false,
        here: std::env::var("PACWIZ_HERE").is_ok_and(|v| v == "1"),
        allow_update: std::env::var("PACWIZ_ALLOW_UPDATE").is_ok_and(|v| v == "1"),
        data: None,
        push: false,
        net: std::env::var("PACWIZ_NET").is_ok_and(|v| v == "1"),
        cont: false,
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
            "--all" => o.all = true,
            "--on" => o.on.extend(
                val()?
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty()),
            ),
            "-q" | "--quiet" => o.quiet = true,
            "--lab" => o.lab = Some(lab_path(&val()?)),
            "--apply" | "--fix" => o.apply = true,
            // switches that belong to one command (connect, setup)
            "--use-path" | "--dry-run" | "--deps" | "--code" | "--if-new" => o.rest.push(a.clone()),
            "--here" => o.here = true,
            "--net" => o.net = true,
            "-c" | "--continue" => o.cont = true,
            "--allow-update" => o.allow_update = true,
            "--data" => o.data = Some(PathBuf::from(val()?)),
            "--push" => o.push = true,
            // the end of options: what follows is text, even a question that looks like one (CWE-88)
            "--" => {
                o.rest.extend(it.by_ref().cloned());
                break;
            }
            s if s.starts_with('-') && s.len() > 1 => return Err(format!("unknown option {s}")),
            _ => o.rest.push(a.clone()),
        }
    }
    Ok(o)
}

fn main() -> ExitCode {
    // srt-win (the opt-in Windows sandbox) starts pacwiz again as `pacwiz --srt-win ...`, for its
    // runner and for the elevated install step: those go to it untouched
    #[cfg(windows)]
    if std::env::args_os().nth(1).as_deref() == Some(srt_win::SRT_WIN_DISPATCH_ARG1.as_ref()) {
        std::process::exit(srt_win::run_from_args(std::env::args_os()));
    }
    // before anything else: keys exported in the shell leave the exec-time environment
    #[cfg(target_os = "macos")]
    secrets::shell_keys();
    pacwiz::tls();
    let args: Vec<String> = std::env::args().skip(1).collect();
    match go(&args) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("pacwiz: {e}");
            ExitCode::from(2)
        }
    }
}

fn go(args: &[String]) -> Result<ExitCode, String> {
    // pacwiz's folder is closed to other users before anything is written to it
    let _ = lab::private_home();
    // the sandbox launchers: their arguments are another program's, so no option parsing, and
    // no settings or keys loaded
    match args.first().map(String::as_str) {
        // pacwiz __sandbox POLICY -- PROGRAM ARGS...: the Windows sandbox launcher (winbox.rs)
        Some("__sandbox") => return sandbox_launch(),
        // pacwiz __landlock POLICY -- PROGRAM ARGS...: the Linux sandbox launcher (llock.rs)
        #[cfg(target_os = "linux")]
        Some("__landlock") => {
            let a: Vec<std::ffi::OsString> = std::env::args_os().skip(2).collect();
            let i = a
                .iter()
                .position(|x| x == "--")
                .ok_or("__landlock POLICY -- PROGRAM ...")?;
            let pol = a.first().and_then(|p| p.to_str()).ok_or("no policy")?;
            let prog = a.get(i + 1).ok_or("no program")?;
            return Err(pacwiz::llock::launch(pol, prog, &a[i + 2..]));
        }
        // pacwiz mcp add NAME -e K=V -- COMMAND ARGS: its arguments are another program's too
        Some("import") => {
            let yes = args.iter().any(|a| a == "--yes" || a == "-y");
            println!("{}", pacwiz::import::cli(&lab::home(), yes)?);
            return Ok(ExitCode::SUCCESS);
        }
        Some("mcp") => {
            println!("{}", pacwiz::mcpc::cli(&lab::home(), &args[1..])?);
            return Ok(ExitCode::SUCCESS);
        }
        // pacwiz __relay SOCK -- PROGRAM ARGS...: inside the Linux sandbox, to the proxy (egress.rs)
        #[cfg(unix)]
        Some("__relay") => {
            let a: Vec<std::ffi::OsString> = std::env::args_os().skip(2).collect();
            let code = pacwiz::egress::relay(&a)?;
            return Ok(ExitCode::from(u8::try_from(code).unwrap_or(1)));
        }
        _ => {}
    }
    config::apply(&lab::home());
    secrets::apply(&lab::home());
    // `pacwiz` alone in a terminal opens the interactive screen; piped, it prints the banner
    let term = std::io::IsTerminal::is_terminal(&std::io::stdin()) && sys::interactive();
    let cmd = args
        .first()
        .map(String::as_str)
        .unwrap_or(if term { "chat" } else { "banner" });
    let o = opts(args.get(1..).unwrap_or(&[]))?;
    let h = lab::home();
    match cmd {
        "aye" => {
            let mut q = o.rest.join(" ");
            if q.trim().is_empty() {
                return Err("aye needs a question".into());
            }
            if let Some(d) = &o.data {
                q.push_str(&data_note(d)?);
            }
            let p = prov::Prov::parse(o.model.as_deref())?;
            // -c: continue the last session (its lab and earlier questions)
            let resume = if o.cont {
                pacwiz::session::last(&h)
            } else {
                None
            };
            let hist = resume
                .as_deref()
                .map(pacwiz::session::history)
                .unwrap_or_default();
            let asked = q.clone();
            let q = pacwiz::session::with_context(&hist, &q);
            let mut lab = match (o.lab, resume) {
                (Some(d), _) | (None, Some(d)) => lab::Lab::open(d, o.allow_install),
                (None, None) => lab::Lab::new(&h, o.allow_install),
            }
            .map_err(|e| e.to_string())?;
            lab.live = !o.quiet;
            lab.interactive = !o.quiet && sys::interactive();
            lab.here = o.here;
            lab.allow_update = o.allow_update;
            lab.allow_net = o.net;
            if !o.quiet {
                let c = pacwiz::fmt::color(false);
                eprintln!(
                    "{}",
                    pacwiz::fmt::head(
                        &format!(
                            "pacwiz {} · {} · lab {}{}",
                            env!("PACWIZ_VERSION"),
                            p.label(),
                            lab.id(),
                            match (o.allow_install, o.here) {
                                (true, true) => " · installs where packages usually live",
                                (true, false) => " · installs into the lab",
                                _ => "",
                            }
                        ),
                        c
                    )
                );
                if o.here {
                    eprintln!(
                        "  here: your own R and Python, in this folder{}",
                        if o.allow_update {
                            "; updates allowed"
                        } else {
                            ""
                        }
                    );
                }
                eprintln!("{}", pacwiz::fmt::note(&pacwiz::sandbox::describe(), c));
                match up::days_since(&h) {
                    Some(d) if d < 7 => {}
                    Some(d) => eprintln!(
                        "{}",
                        pacwiz::fmt::note(
                            &format!("last update check {d} days ago: run `pacwiz up`"),
                            c
                        )
                    ),
                    None => {
                        eprintln!(
                            "{}",
                            pacwiz::fmt::note(
                                "run `pacwiz up` to see outdated packages on this machine",
                                c
                            )
                        )
                    }
                }
            }
            if !o.quiet {
                eprintln!();
            }
            let r = agent::aye(&p, &mut lab, &q, o.steps, o.quiet)?;
            if !o.quiet {
                eprintln!();
            }
            pacwiz::session::append(&h, &lab.dir, &asked, r.answer.trim());
            if o.json {
                println!("{}", r.json());
            } else {
                println!(
                    "{}",
                    pacwiz::fmt::answer(&r.answer, pacwiz::fmt::color(true))
                );
                if !o.quiet {
                    let c = pacwiz::fmt::color(false);
                    let rest = format!("{} · lab {}", r.model, r.lab);
                    eprintln!(
                        "\n{}",
                        pacwiz::fmt::status(r.steps, r.tin, r.tout, r.secs, &rest, c)
                    );
                }
            }
            Ok(ExitCode::SUCCESS)
        }
        "serve" => {
            let mut st = mcp::State::new(h, o.lab, o.allow_install);
            st.here = o.here;
            st.allow_update = o.allow_update;
            st.allow_net = o.net;
            mcp::serve(st).map_err(|e| e.to_string())?;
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
                        "usage: pacwiz skill add SOURCE | list | show NAME | rm NAME".into(),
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
        "sandbox" => {
            print!("{}", pacwiz::sandbox::cli(&o.rest[1..])?);
            Ok(ExitCode::SUCCESS)
        }
        "audit" => {
            let (report, clean) = pacwiz::audit::run(&h);
            print!("{report}");
            Ok(if clean {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            })
        }
        "add" => {
            if o.rest.is_empty() {
                return Err("add needs package names".into());
            }
            let deps = o.rest.iter().any(|a| a == "--deps");
            let names: Vec<String> = o.rest.iter().filter(|a| *a != "--deps").cloned().collect();
            Ok(if add(&h, &names, deps)? {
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
            let (txt, js) = up::report_c(&up::check(&o.rest), !o.json && pacwiz::fmt::color(true));
            let _ = std::fs::create_dir_all(h.join("up"));
            let _ = std::fs::write(h.join("up").join("last"), lab::now_id());
            if o.json {
                println!("{js}");
            } else {
                print!("{txt}");
                println!(
                    "run `pacwiz up --apply` to update (root-only managers are printed, not run)"
                );
            }
            Ok(ExitCode::SUCCESS)
        }
        "repos" => {
            if !pacwiz::prov::on_path("git") {
                return Err("git is not installed, so there are no clones to look at. `pacwiz add git` installs it.".into());
            }
            let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
            let sub = o.rest.first().map(String::as_str).unwrap_or("");
            let arg = |i: usize| {
                o.rest
                    .get(i)
                    .map(PathBuf::from)
                    .unwrap_or_else(|| cwd.clone())
            };
            let found = |dirs: &[String]| {
                let roots: Vec<PathBuf> = if dirs.is_empty() {
                    repos::roots(&cwd)
                } else {
                    dirs.iter().map(PathBuf::from).collect()
                };
                repos::group(&h, &repos::scan(&roots, 3))
            };
            let lines = |v: Vec<String>| {
                for l in &v {
                    println!("{l}");
                }
                if v.is_empty() {
                    println!("nothing to do");
                }
            };
            let rest = o.rest.get(1..).unwrap_or(&[]);
            match sub {
                "check" => {
                    let hook = o.rest.iter().any(|a| a == "hook");
                    let mut push = o.push;
                    if hook {
                        let mut s = String::new();
                        let _ = std::io::stdin().read_to_string(&mut s);
                        match repos::hook_command(&s) {
                            None => return Ok(ExitCode::SUCCESS),
                            Some(is_push) => push = is_push,
                        }
                    }
                    let p = repos::check(&h, &cwd, push)?;
                    for x in &p {
                        eprintln!("pacwiz repos: {x}");
                    }
                    return Ok(if p.is_empty() {
                        ExitCode::SUCCESS
                    } else if hook {
                        ExitCode::from(2)
                    } else {
                        ExitCode::from(1)
                    });
                }
                "sync" => lines(repos::sync(&found(rest), o.apply)),
                "tidy" => lines(repos::tidy(&h, &found(rest), o.apply)),
                "main" => println!("{}", repos::set_main(&h, &arg(1))?),
                "guard" => println!("{}", repos::guard(&arg(1))?),
                _ if !o.on.is_empty() => {
                    // this machine and the others, over ssh
                    let (_, here) = repos::report(&found(&o.rest), true);
                    let mut ms = vec![("this machine".to_string(), here)];
                    for (m, r) in repos::remote(&o.on) {
                        match r {
                            Ok(v) => ms.push((m, v)),
                            Err(e) => eprintln!("  {m}: {e}"),
                        }
                    }
                    let (t, js) = repos::across(&ms);
                    if o.json {
                        println!("{js}");
                    } else {
                        print!("{t}");
                    }
                }
                _ => {
                    let (t, js) = repos::report(&found(&o.rest), o.all);
                    if o.json {
                        println!("{js}");
                    } else {
                        print!("{t}");
                    }
                }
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
        "export" => {
            println!("{}", pacwiz::export::cli(&h, &o.rest)?);
            Ok(ExitCode::SUCCESS)
        }
        "connect" => {
            println!("{}", pacwiz::connect::cli(&o.rest)?.trim_end());
            Ok(ExitCode::SUCCESS)
        }
        "vulns" | "cve" | "cves" => {
            let mut a = o.rest.clone();
            if o.json {
                a.push("--json".into());
            }
            if o.apply {
                a.push("--fix".into());
            }
            let (t, bad) = pacwiz::vulns::cli(&a)?;
            println!("{}", t.trim_end());
            // a known vulnerability fails, so CI can gate on it
            Ok(if bad {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            })
        }
        "db" => {
            let (t, a) = (o.rest.first().ok_or("pacwiz db TARGET [list | schema TABLE | query SQL | symbols LIB | read LIB/SYMBOL]")?, o.rest.get(1).map(String::as_str).unwrap_or("list"));
            let arg = o.rest.get(2..).map(|r| r.join(" ")).unwrap_or_default();
            // a path is the user's: the lab runs elsewhere, so it gets the full path
            let target = if std::path::Path::new(t).exists() {
                std::fs::canonicalize(t)
                    .map_err(|e| e.to_string())?
                    .display()
                    .to_string()
            } else {
                t.clone()
            };
            // one lab for every pacwiz db: each driver is installed once, not on every call
            let mut lab =
                lab::Lab::open(h.join("labs").join("db"), true).map_err(|e| e.to_string())?;
            lab.allow_net |= o.net;
            let (text, bad) = pacwiz::db::ask(&mut lab, &target, a, &arg);
            println!("{}", text.trim_end());
            Ok(if bad {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            })
        }
        "review" => {
            let mut a = o.rest.clone();
            if o.json {
                a.push("--json".into());
            }
            let (t, bad) = pacwiz::review::cli(&a)?;
            println!("{t}");
            // something to fix fails, so a CI step can gate on it
            Ok(if bad {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            })
        }
        "editor" | "editors" => {
            println!("{}", pacwiz::editor::cli(&o.rest)?);
            Ok(ExitCode::SUCCESS)
        }
        "license" | "licence" | "licenses" | "licences" => {
            let mut a = o.rest.clone();
            if o.json {
                a.push("--json".into());
            }
            let (t, bad) = pacwiz::licenses::cli(&a)?;
            println!("{t}");
            // a conflict fails, so a CI step can gate on it
            Ok(if bad {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            })
        }
        "name" => {
            let mut a = o.rest.clone();
            if o.json {
                a.push("--json".into());
            }
            println!("{}", pacwiz::names::cli(&a)?);
            Ok(ExitCode::SUCCESS)
        }
        "labs" => {
            let mut v: Vec<_> = std::fs::read_dir(h.join("labs"))
                .map(|d| d.flatten().collect())
                .unwrap_or_default();
            v.sort_by_key(|e| e.file_name());
            for e in v {
                let q = pacwiz::lab::read_lab_file(
                    &e.path(),
                    &e.path().join("que.json"),
                    pacwiz::lab::SMALL_MAX,
                )
                .ok()
                .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
                .and_then(|j| j["question"].as_str().map(String::from))
                .unwrap_or_default();
                println!(
                    "{}  {}",
                    pacwiz::guard::term(&e.file_name().to_string_lossy()),
                    pacwiz::guard::term(&q.chars().take(80).collect::<String>())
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
            if o.rest.first().is_some_and(|a| a == "words") {
                banner::words();
            } else {
                banner::show();
            }
            Ok(ExitCode::SUCCESS)
        }
        // one tool call, run here: for a cloud agent's local tools (e.g. a Managed Agents
        // handle_tool body is one subprocess call). Prints {"text", "error", "lab"}.
        "call" => {
            let name = o
                .rest
                .first()
                .ok_or("call needs a tool name: find, help, run, install, skill, updates, repos")?;
            let args: serde_json::Value = match o.rest.get(1) {
                Some(j) => {
                    serde_json::from_str(j).map_err(|e| format!("arguments are not JSON: {e}"))?
                }
                None => serde_json::json!({}),
            };
            let mut lab = match o.lab {
                Some(d) => lab::Lab::open(d, o.allow_install),
                None => lab::Lab::new(&h, o.allow_install),
            }
            .map_err(|e| e.to_string())?;
            lab.here = o.here;
            lab.allow_net = o.net;
            lab.allow_update = o.allow_update;
            lab.live = false;
            // the names a Managed Agent uses (pacwiz-run) work too
            let name = name.strip_prefix(pacwiz::bridge::PREFIX).unwrap_or(name);
            let (text, err) = pacwiz::tools::call(&mut lab, name, &args);
            println!(
                "{}",
                serde_json::json!({"text": text, "error": err, "lab": lab.dir})
            );
            Ok(if err {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            })
        }
        // this machine's side of a Claude Managed Agents session: its custom tools run here
        "bridge" => {
            let mut lab = match o.lab {
                Some(d) => lab::Lab::open(d, o.allow_install),
                None => lab::Lab::new(&h, o.allow_install),
            }
            .map_err(|e| e.to_string())?;
            lab.here = o.here;
            lab.allow_net = o.net;
            lab.allow_update = o.allow_update;
            lab.interactive = sys::interactive();
            if o.rest.first().is_none_or(|a| a == "tools") {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&pacwiz::bridge::tools_json(&lab))
                        .unwrap_or_default()
                );
                let _ = std::fs::remove_dir_all(&lab.dir);
                return Ok(ExitCode::SUCCESS);
            }
            pacwiz::bridge::run(&o.rest[0], &mut lab)?;
            Ok(ExitCode::SUCCESS)
        }
        "memory" => {
            let f = pacwiz::session::memory_path(&h);
            if o.rest.first().is_some_and(|a| a == "clear") {
                let _ = std::fs::remove_file(&f);
                println!("notes cleared");
            } else {
                let m = std::fs::read_to_string(&f).unwrap_or_default();
                print!(
                    "{}",
                    if m.is_empty() {
                        "no notes yet\n".to_string()
                    } else {
                        m
                    }
                );
            }
            Ok(ExitCode::SUCCESS)
        }
        "chat" => {
            chat::run(&h, o.steps)?;
            Ok(ExitCode::SUCCESS)
        }
        "setup" => {
            setup::run(&h, o.rest.iter().any(|a| a == "--if-new"))?;
            Ok(ExitCode::SUCCESS)
        }
        "version" | "--version" | "-V" => {
            println!("pacwiz {}", env!("PACWIZ_VERSION"));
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
        ("gemini", have("GEMINI_API_KEY"), "GEMINI_API_KEY"),
        ("deepseek", have("DEEPSEEK_API_KEY"), "DEEPSEEK_API_KEY"),
        ("grok", have("XAI_API_KEY"), "XAI_API_KEY"),
        (
            "muse",
            have("MODEL_API_KEY") || have("META_API_KEY"),
            "MODEL_API_KEY (Meta)",
        ),
        (
            "bedrock (Ergo)",
            have("AWS_BEARER_TOKEN_BEDROCK"),
            "AWS_BEARER_TOKEN_BEDROCK",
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

/// Install where packages usually live (pkgs::add), offering missing system libraries.
fn add(home: &std::path::Path, pkgs: &[String], deps: bool) -> Result<bool, String> {
    // `pacwiz add git`: the tool, from the system's package manager (CRAN has no package "git")
    if pkgs == ["git"] {
        eprintln!("{}", sys::install_git()?);
        return Ok(true);
    }
    let mut out = pacwiz::pkgs::add(pkgs, true);
    if !out.ok() && sys::offer(&format!("{}\n{}", out.stdout, out.stderr)) {
        out = pacwiz::pkgs::add(pkgs, true);
    }
    // the compiler and installer logs stay in the record; show R's result table when there is one
    let table = out
        .stdout
        .rfind("package installed")
        .map(|i| &out.stdout[out.stdout[..i].rfind('\n').map_or(0, |j| j + 1)..])
        .unwrap_or("");
    print!("{table}");
    if out.ok() {
        eprintln!("installed: {}", pkgs.join(" "));
        // their dependencies too: what is older than its newest release, offered (or with --deps, done)
        let stale = pacwiz::pkgs::stale_deps(pkgs);
        if !stale.is_empty() {
            let n = stale.len();
            let verb = if n == 1 { "has" } else { "have" };
            eprintln!("\n{n} of their dependencies {verb} a newer release:");
            for s in &stale {
                eprintln!("  {:<28} {} -> {}", s.spec, s.have, s.newest);
            }
            let specs: Vec<String> = stale.iter().map(|s| s.spec.clone()).collect();
            if deps || (sys::interactive() && sys::ask("\nUpdate them too?")) {
                let o = pacwiz::pkgs::add(&specs, true);
                if o.ok() {
                    eprintln!("updated: {}", specs.join(" "));
                } else {
                    eprintln!("{}", lab::clip(o.stderr.trim(), 3000));
                }
            } else {
                eprintln!("`pacwiz add --deps {}` updates them too.", pkgs.join(" "));
            }
        }
    } else {
        eprintln!("{}", lab::clip(out.stderr.trim(), 3000));
    }
    let dir = home.join("add");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let rec = serde_json::json!({"pkgs": pkgs, "ok": out.ok(), "secs": out.secs, "stdout": out.stdout, "stderr": out.stderr});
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

/// What the model is told about a data file: where it is, how big, and its first lines.
fn data_note(p: &std::path::Path) -> Result<String, String> {
    let abs = std::fs::canonicalize(p).map_err(|e| format!("{}: {e}", p.display()))?;
    let size = std::fs::metadata(&abs).map(|m| m.len()).unwrap_or(0);
    let head: String = std::fs::read(&abs)
        .ok()
        .map(|b| {
            String::from_utf8_lossy(&b[..b.len().min(4000)])
                .lines()
                .take(8)
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default();
    let text = head
        .chars()
        .all(|c| !c.is_control() || c == '\n' || c == '\t' || c == '\r');
    Ok(format!(
        "\n\nData file: {} ({} bytes).{}\nRead it from that path; install whatever reader it needs.",
        abs.display(),
        size,
        if text && !head.is_empty() { format!(" First lines:\n```\n{head}\n```") } else { " (binary: use a reader for its format)".to_string() }
    ))
}

#[cfg(windows)]
fn sandbox_launch() -> Result<ExitCode, String> {
    let a: Vec<std::ffi::OsString> = std::env::args_os().skip(2).collect();
    let i = a
        .iter()
        .position(|x| x == "--")
        .ok_or("__sandbox POLICY -- PROGRAM ...")?;
    let pol = a.first().and_then(|p| p.to_str()).ok_or("no policy")?;
    let prog = a.get(i + 1).ok_or("no program")?;
    let code = pacwiz::winbox::launch(pol, prog, &a[i + 2..])?;
    Ok(ExitCode::from(u8::try_from(code).unwrap_or(1)))
}

#[cfg(not(windows))]
fn sandbox_launch() -> Result<ExitCode, String> {
    Err("__sandbox is the Windows sandbox launcher".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn after_two_dashes_everything_is_text() {
        let a = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let o = opts(&a(&["aye", "--json", "--", "--net", "-x"])).unwrap();
        assert!(o.json && !o.net);
        assert_eq!(o.rest, ["aye", "--net", "-x"]);
        assert!(opts(&a(&["aye", "--net"])).unwrap().net);
        assert!(opts(&a(&["aye", "-x"])).is_err());
    }
}
