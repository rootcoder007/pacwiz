//! `pacwiz setup`: the first run, in the terminal. Shows what is already here (Claude Code, Ollama
//! and its models, stored keys, R, Python), asks which model to use and says where to get one,
//! takes an API key without echoing it, then where to look for repositories and two preferences.
//! Every answer is saved with the same checks as `pacwiz config set`; keys go to keys.env (0600).

use crate::{config, ollama, prov::on_path, secrets, sys};
use std::io::{BufRead, Write};
use std::path::Path;

/// One line from the terminal; Enter keeps `default`.
fn line(prompt: &str, default: &str) -> String {
    if default.is_empty() {
        eprint!("{prompt}: ");
    } else {
        eprint!("{prompt} [{default}]: ");
    }
    let _ = std::io::stderr().flush();
    #[cfg(unix)]
    let got = std::fs::File::open("/dev/tty")
        .ok()
        .and_then(|f| std::io::BufReader::new(f).lines().next()?.ok());
    #[cfg(not(unix))]
    let got = std::io::stdin().lock().lines().next().and_then(|l| l.ok());
    match got.map(|s| s.trim().to_string()) {
        Some(s) if !s.is_empty() => s,
        _ => default.to_string(),
    }
}

fn save(home: &Path, k: &str, v: &str) -> Result<(), String> {
    config::cli(home, &[String::from("set"), k.into(), v.into()]).map(|_| ())
}

/// A key for `name`: keep the stored one, or type a new one (hidden).
fn key(home: &Path, name: &str, where_: &str) -> Result<(), String> {
    if secrets::status(home).iter().any(|(k, _)| k == name)
        && !no(&format!("  keep the {name} already set?"))
    {
        return Ok(());
    }
    eprintln!("  get one at {where_}");
    let v = secrets::hidden(&format!("  paste {name} (hidden): ")).unwrap_or_default();
    if v.is_empty() {
        return Err(format!("no {name} given; nothing saved"));
    }
    secrets::set(home, name, &v)?;
    std::env::set_var(name, v);
    eprintln!(
        "  saved in {} (readable by you only)",
        secrets::path(home).display()
    );
    Ok(())
}

/// A yes/no question whose default is yes. True means the user said no.
fn no(q: &str) -> bool {
    let a = line(&format!("{q} (Y/n)"), "y");
    matches!(a.as_str(), "n" | "N" | "no" | "No")
}

/// The choices, in menu order: (label, what it needs).
pub const CHOICES: [(&str, &str); 12] = [
    (
        "Ollama on this machine",
        "free and private; a few GB of disk",
    ),
    (
        "Ollama Cloud",
        "large open models; a key from your Ollama account",
    ),
    ("Anthropic", "Claude models; an API key"),
    ("OpenAI", "GPT models; an API key"),
    ("OpenRouter", "one key for many providers"),
    (
        "Google Gemini",
        "Gemini models; a key from Google AI Studio",
    ),
    ("DeepSeek", "DeepSeek models; an API key"),
    ("xAI Grok", "Grok models; a key from console.x.ai"),
    ("Meta Muse", "Muse Spark; a key from dev.meta.ai"),
    (
        "Amazon Bedrock",
        "Amazon's open-weight Ergo and more; a Bedrock API key",
    ),
    ("Claude Code", "uses your Claude Code sign-in"),
    (
        "Another server",
        "any OpenAI-compatible endpoint: LM Studio, vLLM, llama.cpp",
    ),
];

/// The menu answer as a choice index; Enter or anything else keeps the current model.
pub fn choice(a: &str) -> Option<usize> {
    a.trim()
        .parse::<usize>()
        .ok()
        .filter(|n| (1..=CHOICES.len()).contains(n))
        .map(|n| n - 1)
}

fn here(home: &Path) {
    eprintln!("\nWhat is on this machine");
    eprintln!(
        "  Claude Code   {}",
        if on_path("claude") {
            "found"
        } else {
            "not found"
        }
    );
    let ol = if !on_path("ollama") {
        "not installed".to_string()
    } else {
        match ollama::local() {
            None => "installed, not running (start it with `ollama serve` or the app)".into(),
            Some(ms) => format!(
                "running, {} model(s), {} that can use tools",
                ms.len(),
                ms.iter().filter(|m| m.tools()).count()
            ),
        }
    };
    eprintln!("  Ollama        {ol}");
    let ks = secrets::status(home);
    eprintln!(
        "  API keys      {}",
        if ks.is_empty() {
            "none".to_string()
        } else {
            ks.iter()
                .map(|(k, f)| format!("{k} ({f})"))
                .collect::<Vec<_>>()
                .join(", ")
        }
    );
    eprintln!(
        "  R             {}",
        if on_path("Rscript") {
            "found"
        } else {
            "not found (https://cran.r-project.org)"
        }
    );
    eprintln!(
        "  Python        {}",
        match (on_path("uv"), on_path("python3")) {
            (true, _) => "uv found",
            (false, true) => "python3 found (uv makes labs faster: https://docs.astral.sh/uv)",
            _ => "not found",
        }
    );
}

/// The command that installs Ollama here, where there is one to run.
fn ollama_installer() -> Option<(&'static str, Vec<&'static str>)> {
    if cfg!(windows) {
        on_path("winget").then_some((
            "winget install Ollama.Ollama",
            vec!["winget", "install", "Ollama.Ollama"],
        ))
    } else if cfg!(target_os = "macos") {
        on_path("brew").then_some(("brew install ollama", vec!["brew", "install", "ollama"]))
    } else {
        const LINE: &str = "curl -fsSL https://ollama.com/install.sh | sh";
        on_path("curl").then_some((LINE, vec!["sh", "-c", LINE]))
    }
}

/// Offer to install Ollama; true when it is there afterwards.
fn install_ollama() -> bool {
    let Some((shown, argv)) = ollama_installer() else {
        eprintln!("\n  Ollama is not installed: https://ollama.com/download, then `pacwiz setup`.");
        return false;
    };
    if !sys::confirm(&format!(
        "\n  Ollama is not installed. Install it now with `{shown}`?"
    )) {
        eprintln!("  Later: run that, then `pacwiz setup`.");
        return false;
    }
    let argv: Vec<String> = argv.into_iter().map(String::from).collect();
    if !sys::run_attached(&argv) || !on_path("ollama") {
        eprintln!("  The install did not finish.");
        return false;
    }
    true
}

/// One of `rows`: with the arrow keys where they work, by number elsewhere.
fn menu(rows: &[String], start: usize) -> Option<usize> {
    if cfg!(unix) {
        eprintln!("  ↑ ↓ to move, Enter to choose");
        return crate::chat::pick(rows, start);
    }
    for (i, r) in rows.iter().enumerate() {
        eprintln!("  {:>2}  {r}", i + 1);
    }
    line("  which one", &(start + 1).to_string())
        .parse::<usize>()
        .ok()?
        .checked_sub(1)
        .filter(|i| *i < rows.len())
}

/// Which folder Ollama reads its models from: one of those found, or one typed. Saved, so
/// pacwiz starts Ollama on it from then on.
fn pick_store(home: &Path) {
    let found = ollama::stores();
    let dir = if found.is_empty() {
        None
    } else {
        eprintln!("\n  Where are your models?");
        let mut rows: Vec<String> = found
            .iter()
            .map(|(p, n)| {
                format!(
                    "{}  ({n} model(s))",
                    crate::guard::term(&p.display().to_string())
                )
            })
            .collect();
        rows.push("Somewhere else (type the folder)".into());
        let cur = std::env::var("OLLAMA_MODELS").unwrap_or_default();
        let start = found
            .iter()
            .position(|f| f.0.as_os_str() == cur.as_str())
            .unwrap_or(0);
        match menu(&rows, start) {
            Some(i) if i < found.len() => Some(found[i].0.clone()),
            Some(_) => None,
            // Esc: leave the setting alone
            None => return,
        }
    };
    let dir = match dir {
        Some(d) => d,
        None => {
            let typed = line(
                "  the folder your models are in (Enter for Ollama's own)",
                "",
            );
            if typed.is_empty() {
                return;
            }
            let typed = match (typed.strip_prefix("~/"), std::env::var("HOME")) {
                (Some(rest), Ok(h)) => Path::new(&h).join(rest),
                _ => typed.into(),
            };
            // a drive or a home folder will do: the models folder inside it is taken
            ollama::store_in(&typed).unwrap_or(typed)
        }
    };
    let dir = dir.display().to_string();
    match save(home, "models", &dir) {
        Ok(()) => std::env::set_var("OLLAMA_MODELS", &dir),
        Err(e) => eprintln!("  {e}"),
    }
}

/// Ask where the models are (they may be on another drive), then start Ollama's server.
fn start_ollama(home: &Path) -> Option<Vec<ollama::Model>> {
    if !sys::confirm("\n  Ollama is not running. Start it now?") {
        return None;
    }
    pick_store(home);
    if let Err(e) = ollama::start() {
        eprintln!("  {e}");
    }
    ollama::local()
}

fn ollama_local(home: &Path) -> Result<(), String> {
    if !on_path("ollama") && !install_ollama() {
        return Ok(());
    }
    let Some(ms) = ollama::local().or_else(|| start_ollama(home)) else {
        eprintln!(
            "\n  Ollama did not start. Open the app or run `ollama serve`, then `pacwiz setup`."
        );
        return Ok(());
    };
    eprintln!("\n  Where should the model run?");
    let places = [
        "On this machine   private and free".to_string(),
        "In the cloud      bigger models, on ollama.com (needs an Ollama account)".to_string(),
    ];
    let Some(place) = menu(&places, 0) else {
        return Ok(());
    };
    let cloud = place == 1;
    let name = if cloud {
        pick_cloud(&ms)
    } else {
        pick_here(&ms)?
    };
    let Some(name) = name else {
        return Ok(());
    };
    let model = format!("ollama:{name}");
    if let Err(e) = save(home, "model", &model) {
        eprintln!("  {e}");
        if !cloud || !sys::yes("  Sign in to Ollama now?") {
            return Err(format!("{model} was not saved"));
        }
        sys::run_attached(&["ollama".into(), "signin".into()]);
        line("  press Enter once you have signed in", "");
        save(home, "model", &model)?;
    }
    eprintln!("  model: {model}");
    Ok(())
}

/// A model that runs on this machine: one that is here, or a name typed and downloaded. With
/// none here that can call tools, offers to download one.
fn pick_here(ms: &[ollama::Model]) -> Result<Option<String>, String> {
    let here: Vec<&ollama::Model> = ms
        .iter()
        .filter(|m| m.tools() && !ollama::is_cloud(&m.name))
        .collect();
    if here.is_empty() {
        const PICK: &str = "qwen3.5:4b";
        eprintln!("\n  No model on this machine can call tools, which pacwiz needs.");
        if !sys::yes(&format!("  Download {PICK} now (about 3 GB)?")) {
            eprintln!(
                "  Later: `ollama pull {PICK}`, then `pacwiz config set model ollama:{PICK}`."
            );
            return Ok(None);
        }
        if !sys::run_attached(&["ollama".into(), "pull".into(), PICK.into()]) {
            return Err(format!("ollama pull {PICK} failed"));
        }
        return Ok(Some(PICK.to_string()));
    }
    eprintln!("\n  Which model? (these can call tools, which pacwiz needs)");
    let mut rows: Vec<String> = here
        .iter()
        .map(|m| format!("{:<32} {:>5.1} GB", crate::guard::term(&m.name), m.gb))
        .collect();
    rows.push("Another one (type its name)".into());
    Ok(match menu(&rows, 0) {
        Some(i) if i < here.len() => Some(here[i].name.clone()),
        Some(_) => {
            let name = line("  model name, e.g. qwen3.5:4b", "");
            let ready = !name.is_empty()
                && (ms.iter().any(|m| m.name == name)
                    || (sys::yes(&format!("  You do not have {name}. Download it now?"))
                        && sys::run_attached(&["ollama".into(), "pull".into(), name.clone()])));
            ready.then_some(name)
        }
        None => None,
    })
}

/// A cloud model: those already added, then ollama.com's list, or a name typed.
fn pick_cloud(ms: &[ollama::Model]) -> Option<String> {
    let mut names: Vec<String> = ms
        .iter()
        .filter(|m| m.tools() && ollama::is_cloud(&m.name))
        .map(|m| m.name.clone())
        .collect();
    for n in ollama::catalogue() {
        if !names.contains(&n) {
            names.push(n);
        }
    }
    // a list taller than the terminal cannot be redrawn; the rest can be typed
    names.truncate(15);
    eprintln!("\n  Which cloud model?");
    let mut rows: Vec<String> = names.iter().map(|n| crate::guard::term(n)).collect();
    rows.push("Another one (type its name)".into());
    match menu(&rows, 0)? {
        i if i < names.len() => Some(names[i].clone()),
        _ => {
            let name = line("  model name, e.g. gpt-oss:120b", "");
            (!name.is_empty()).then(|| {
                if ollama::is_cloud(&name) {
                    name
                } else {
                    ollama::cloud_name(&name)
                }
            })
        }
    }
}

fn pick_model(home: &Path) -> Result<(), String> {
    let now = crate::prov::Prov::parse(None)
        .map(|p| p.label())
        .unwrap_or_else(|_| "none".into());
    eprintln!("\nWhich model should answer questions?  (now: {now})");
    let rows: Vec<String> = CHOICES
        .iter()
        .enumerate()
        .map(|(i, (what, needs))| format!("{:>2}  {what:<24} {needs}", i + 1))
        .collect();
    let picked = if cfg!(unix) {
        eprintln!("  ↑ ↓ to move, Enter to choose");
        let mut all = vec![format!(" 0  {:<24} {now}", "Keep what you have")];
        all.extend(rows);
        // with no model yet, the cursor starts on the free local one
        crate::chat::pick(&all, usize::from(crate::prov::Prov::parse(None).is_err()))
            .and_then(|i| i.checked_sub(1))
    } else {
        for r in &rows {
            eprintln!("  {r}");
        }
        choice(&line("  1-12, or Enter to keep", ""))
    };
    let Some(c) = picked else {
        return Ok(());
    };
    match c {
        0 => ollama_local(home),
        1 => {
            key(home, "OLLAMA_API_KEY", "https://ollama.com/settings/keys")?;
            save(home, "model", "ollama-cloud")
        }
        2 => {
            key(
                home,
                "ANTHROPIC_API_KEY",
                "https://console.anthropic.com/settings/keys",
            )?;
            save(home, "model", "anthropic")
        }
        3 => {
            key(
                home,
                "OPENAI_API_KEY",
                "https://platform.openai.com/api-keys",
            )?;
            save(home, "model", "openai")
        }
        4 => {
            key(home, "OPENROUTER_API_KEY", "https://openrouter.ai/keys")?;
            save(home, "model", "openrouter")
        }
        5 => {
            key(home, "GEMINI_API_KEY", "https://aistudio.google.com/apikey")?;
            save(home, "model", "gemini")
        }
        6 => {
            key(
                home,
                "DEEPSEEK_API_KEY",
                "https://platform.deepseek.com/api_keys",
            )?;
            save(home, "model", "deepseek")
        }
        7 => {
            key(home, "XAI_API_KEY", "https://console.x.ai")?;
            save(home, "model", "grok")
        }
        8 => {
            key(home, "MODEL_API_KEY", "https://dev.meta.ai")?;
            save(home, "model", "muse")
        }
        9 => {
            key(
                home,
                "AWS_BEARER_TOKEN_BEDROCK",
                "https://console.aws.amazon.com/bedrock (API keys); set AWS_REGION for a region other than us-east-1",
            )?;
            save(home, "model", "bedrock")
        }
        10 => {
            if !on_path("claude") {
                eprintln!("  Claude Code is not installed: https://docs.claude.com/en/docs/claude-code/setup");
                return Ok(());
            }
            save(home, "model", "claude")
        }
        _ => {
            let url = line("  the server's base URL, e.g. http://localhost:1234/v1", "");
            if !(url.starts_with("http://") || url.starts_with("https://")) {
                return Err("the base URL starts with http:// or https://".into());
            }
            let model = line("  the model name it serves", "");
            if model.is_empty() {
                return Err("no model name given".into());
            }
            save(home, "url", &url)?;
            if sys::yes("  Does it need an API key?") {
                key(home, "PACWIZ_API_KEY", "the server's own settings")?;
            }
            save(home, "model", &format!("compat:{model}"))
        }
    }
}

fn places(home: &Path) -> Result<(), String> {
    eprintln!("\nWhere things go");
    eprintln!(
        "  labs and settings   {}   (move with PACWIZ_HOME)",
        home.display()
    );
    let cur = std::env::var("PACWIZ_REPO_ROOTS").unwrap_or_default();
    let shown = if cur.is_empty() {
        "the usual: ~/work, ~/src, ~/code, ~/projects, ..."
    } else {
        &cur
    };
    let roots = line(
        "  folders to search for copies of repositories, separated by :",
        shown,
    );
    // Enter keeps what is there, including the built-in list
    if roots == shown {
        return Ok(());
    }
    save(home, "repos", &roots)
}

fn prefs(home: &Path) -> Result<(), String> {
    eprintln!("\nPreferences");
    let inst =
        sys::ask("  Let the model install packages into its own lab without asking each time?");
    save(home, "install", if inst { "1" } else { "0" })?;
    let here = sys::ask("  Answer in your own R and Python and the current folder by default (instead of a fresh lab)?");
    save(home, "here", if here { "1" } else { "0" })?;
    if sys::yes("  Check now which software on this machine is out of date?") {
        eprint!("{}", crate::up::report(&crate::up::check(&[])).0);
    }
    Ok(())
}

/// `if_new` is how the installers call it: quiet when pacwiz is already set up or when there is
/// no terminal to ask on.
pub fn run(home: &Path, if_new: bool) -> Result<(), String> {
    if if_new && (config::path(home).exists() || !sys::interactive()) {
        return Ok(());
    }
    if !sys::interactive() {
        return Err("setup asks questions in a terminal. Without one: `pacwiz config set model ...` and keys in the environment (see `pacwiz config`)".into());
    }
    eprintln!(
        "pacwiz setup: your other agents, a model, where things go, two preferences. Enter keeps what is shown."
    );
    here(home);
    // each part stands alone: a failure is reported and the next part still runs.
    // What other agents already know comes first: it can settle the model too.
    for (name, part) in [
        (
            "other agents",
            (|h: &Path| crate::import::cli(h, false).map(|s| eprintln!("  {s}")))
                as fn(&Path) -> Result<(), String>,
        ),
        ("model", pick_model),
        ("places", places),
        ("preferences", prefs),
    ] {
        if let Err(e) = part(home) {
            eprintln!("  {name}: {e}");
        }
    }
    match crate::prov::Prov::parse(None) {
        Ok(p) => eprintln!("\n✓ pacwiz is ready. Model: {}", p.label()),
        Err(_) => eprintln!("\nAlmost ready: no model yet. `pacwiz setup` picks one."),
    }
    eprintln!("  settings: {}", config::path(home).display());
    eprintln!("\n  When you want more:");
    for (cmd, what) in [
        ("pacwiz setup", "change the model, keys or preferences"),
        ("pacwiz config", "every setting"),
        ("pacwiz import", "bring over anything new from other agents"),
        ("pacwiz mcp", "the tool servers it can use"),
        ("pacwiz up", "what on this machine is out of date"),
        (
            "pacwiz aye \"QUESTION\"",
            "one question, then back to the shell",
        ),
    ] {
        eprintln!("    {cmd:<24} {what}");
    }
    eprintln!("\n  Start asking:  pacwiz");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preferences_are_known_settings() {
        for k in ["install", "here", "model", "models", "url", "repos"] {
            assert!(config::KEYS.iter().any(|s| s.0 == k), "{k}");
        }
    }

    #[test]
    fn menu_answers() {
        assert_eq!(choice("1"), Some(0));
        assert_eq!(choice(" 12 "), Some(11));
        for a in ["", "0", "13", "x", "-1"] {
            assert_eq!(choice(a), None, "{a:?}");
        }
    }
}
