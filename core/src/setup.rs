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

fn ollama_local(home: &Path) -> Result<(), String> {
    if !on_path("ollama") {
        eprintln!("\n  Ollama is not installed. Install it, then run `pacwiz setup` again:");
        if cfg!(target_os = "macos") {
            eprintln!("    brew install ollama        (or the app: https://ollama.com/download)");
        } else if cfg!(windows) {
            eprintln!("    https://ollama.com/download");
        } else {
            eprintln!("    curl -fsSL https://ollama.com/install.sh | sh");
        }
        return Ok(());
    }
    let Some(ms) = ollama::local() else {
        eprintln!("\n  Ollama is installed but not running. Start it (`ollama serve`, or open the app) and run `pacwiz setup` again.");
        return Ok(());
    };
    let tools: Vec<&ollama::Model> = ms.iter().filter(|m| m.tools()).collect();
    let name = if tools.is_empty() {
        const PICK: &str = "qwen3.5:4b";
        eprintln!("\n  None of your Ollama models can call tools, which pacwiz needs.");
        if !sys::ask(&format!("  Download {PICK} now (about 3 GB)?")) {
            eprintln!(
                "  Later: `ollama pull {PICK}`, then `pacwiz config set model ollama:{PICK}`."
            );
            return Ok(());
        }
        if !sys::run_attached(&["ollama".into(), "pull".into(), PICK.into()]) {
            return Err(format!("ollama pull {PICK} failed"));
        }
        PICK.to_string()
    } else {
        eprintln!("\n  Models that can call tools:");
        for (i, m) in tools.iter().enumerate() {
            eprintln!("    {:>2}  {:<32} {:>5.1} GB", i + 1, m.name, m.gb);
        }
        let a = line("  which one", "1");
        let i = a
            .parse::<usize>()
            .ok()
            .filter(|n| (1..=tools.len()).contains(n))
            .unwrap_or(1);
        tools[i - 1].name.clone()
    };
    save(home, "model", &format!("ollama:{name}"))?;
    eprintln!("  model: ollama:{name}");
    Ok(())
}

fn pick_model(home: &Path) -> Result<(), String> {
    let now = crate::prov::Prov::parse(None)
        .map(|p| p.label())
        .unwrap_or_else(|_| "none".into());
    eprintln!("\nWhich model should answer questions?  (now: {now})");
    for (i, (what, needs)) in CHOICES.iter().enumerate() {
        eprintln!("  {:>2}  {what:<24} {needs}", i + 1);
    }
    let Some(c) = choice(&line("  1-12, or Enter to keep", "")) else {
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
            if sys::ask("  Does it need an API key?") {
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
    if sys::ask("  Check now which software on this machine is out of date?") {
        eprint!("{}", crate::up::report(&crate::up::check(&[])).0);
    }
    Ok(())
}

pub fn run(home: &Path) -> Result<(), String> {
    if !sys::interactive() {
        return Err("setup asks questions in a terminal. Without one: `pacwiz config set model ...` and keys in the environment (see `pacwiz config`)".into());
    }
    eprintln!(
        "pacwiz setup: a model, where things go, two preferences. Enter keeps what is shown."
    );
    here(home);
    // each part stands alone: a failure is reported and the next part still runs
    for (name, part) in [
        ("model", pick_model as fn(&Path) -> Result<(), String>),
        ("places", places),
        ("preferences", prefs),
        ("other agents", |h: &Path| {
            crate::import::cli(h, false).map(|s| eprintln!("  {s}"))
        }),
    ] {
        if let Err(e) = part(home) {
            eprintln!("  {name}: {e}");
        }
    }
    let m = crate::prov::Prov::parse(None)
        .map(|p| p.label())
        .unwrap_or_else(|e| e);
    eprintln!(
        "\nDone. model: {m}\nsettings: {}\n",
        config::path(home).display()
    );
    eprintln!("  pacwiz                     ask questions here, one after another");
    eprintln!("  pacwiz aye \"QUESTION\"      one question");
    eprintln!("  pacwiz config              every setting");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_answers() {
        assert_eq!(choice("1"), Some(0));
        assert_eq!(choice(" 12 "), Some(11));
        for a in ["", "0", "13", "x", "-1"] {
            assert_eq!(choice(a), None, "{a:?}");
        }
    }
}
