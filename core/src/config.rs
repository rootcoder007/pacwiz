//! Settings: `pacwiz config set KEY VALUE` writes them to config.json in the pacwiz folder.
//! Order of precedence: command-line options, then environment variables, then this file, then
//! the built-in defaults. Each setting is the environment variable of the same meaning, so the
//! whole program reads one place (std::env) and a setting can always be overridden per run.

use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

/// (key, environment variable, what it does, default shown to people)
pub const KEYS: &[(&str, &str, &str, &str)] = &[
    (
        "theme",
        "PACWIZ_THEME",
        "the colours: pacwiz, solarized-osaka, solarized-osaka-light, kanagawa-dragon",
        "pacwiz",
    ),
    (
        "session",
        "PACWIZ_SESSION",
        "1 reopens the last session (its questions and lab) in the interactive screen",
        "1",
    ),
    (
        "memory",
        "PACWIZ_MEMORY",
        "1 lets the model keep notes for later sessions (pacwiz memory shows them)",
        "1",
    ),
    (
        "approvals",
        "PACWIZ_APPROVALS",
        "ask (every run and install), auto (a safety check; asks only about risky steps), off",
        "auto",
    ),
    (
        "net",
        "PACWIZ_NET",
        "1 gives code the model writes network access (installs always have it)",
        "0",
    ),
    (
        "hosts",
        "PACWIZ_HOSTS",
        "sites model code may reach with the network off, comma-separated; a name covers its subdomains",
        "",
    ),
    (
        "keyhosts",
        "PACWIZ_KEYHOSTS",
        "keys from keys.env and the only sites each goes to: NAME=host,host;NAME2=host (code sees a stand-in)",
        "",
    ),
    (
        "allow_http",
        "PACWIZ_ALLOW_HTTP",
        "1 lets an API key go over plain http to another machine (a server address with http://); by default keys go only over https or to this machine",
        "0",
    ),
    (
        "webhook",
        "PACWIZ_WEBHOOK",
        "an https address that gets each finished question's record (JSON, POST)",
        "",
    ),
    (
        "sandbox",
        "PACWIZ_SANDBOX",
        "model code runs sandboxed: auto (when the system has one), require, off",
        "auto",
    ),
    (
        "repos",
        "PACWIZ_REPO_ROOTS",
        "folders `pacwiz repos` searches for copies of repositories, separated by : (; on Windows)",
        "~/work ~/src ~/code ~/projects ~/dev ~/git ~/repos",
    ),
    (
        "model",
        "PACWIZ_MODEL",
        "model to use, e.g. ollama:qwen3.5:4b, anthropic, claude",
        "first one found",
    ),
    (
        "install",
        "PACWIZ_ALLOW_INSTALL",
        "1 lets the model install into labs without --allow-install",
        "0",
    ),
    (
        "here",
        "PACWIZ_HERE",
        "1 answers in your own R and Python and the current folder instead of a fresh lab",
        "0",
    ),
    (
        "max_tokens",
        "PACWIZ_MAX_TOKENS",
        "tokens (in and out) after which a question asks whether to go on (a background run stops); 0, the default, means no limit",
        "0",
    ),
    (
        "steps",
        "PACWIZ_STEPS",
        "most model turns per question",
        "25",
    ),
    (
        "timeout",
        "PACWIZ_TIMEOUT",
        "seconds each run or install may take",
        "300",
    ),
    (
        "ctx",
        "PACWIZ_NUM_CTX",
        "the model's context window in tokens: asked of local Ollama models; for every model, pacwiz condenses the conversation at 75% of it (default 32768 for Ollama, 200000 for Anthropic, 128000 otherwise)",
        "32768",
    ),
    (
        "cran",
        "PACWIZ_CRAN",
        "CRAN mirror for R installs",
        "https://cloud.r-project.org",
    ),
    (
        "rscript",
        "PACWIZ_RSCRIPT",
        "Rscript program",
        "Rscript on PATH",
    ),
    (
        "python",
        "PACWIZ_PYTHON",
        "Python program for lab environments when uv is missing",
        "python3",
    ),
    (
        "models",
        "OLLAMA_MODELS",
        "folder Ollama's models are in, e.g. on an external drive (used when pacwiz starts Ollama)",
        "~/.ollama/models",
    ),
    (
        "ollama",
        "OLLAMA_HOST",
        "where Ollama listens",
        "127.0.0.1:11434",
    ),
    (
        "url",
        "PACWIZ_BASE_URL",
        "server for compat:MODEL (OpenAI-compatible)",
        "none",
    ),
    (
        "noask",
        "PACWIZ_NO_PROMPT",
        "1 never asks questions in the terminal",
        "0",
    ),
    (
        "nofallback",
        "PACWIZ_NO_FALLBACK",
        "1 turns off Anthropic's refusal fallback",
        "0",
    ),
    ("quiet", "PACWIZ_QUIET", "1 hides install progress", "0"),
];

pub fn path(home: &Path) -> PathBuf {
    home.join("config.json")
}

pub fn read(home: &Path) -> Map<String, Value> {
    std::fs::read_to_string(path(home))
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default()
}

pub fn write(home: &Path, m: &Map<String, Value>) -> Result<(), String> {
    std::fs::create_dir_all(home).map_err(|e| e.to_string())?;
    let tmp = path(home).with_extension("json.new");
    std::fs::write(
        &tmp,
        serde_json::to_string_pretty(&Value::Object(m.clone())).unwrap_or_default(),
    )
    .map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path(home)).map_err(|e| e.to_string())
}

/// Names settings had before they lost their underscores; still read and accepted.
const OLD: [(&str, &str); 8] = [
    ("repo_roots", "repos"),
    ("allow_install", "install"),
    ("allow_update", "update"),
    ("num_ctx", "ctx"),
    ("ollama_host", "ollama"),
    ("base_url", "url"),
    ("no_prompt", "noask"),
    ("no_fallback", "nofallback"),
];

/// A setting's current name (an old name maps to its new one).
pub fn canon(key: &str) -> &str {
    OLD.iter().find(|o| o.0 == key).map_or(key, |o| o.1)
}

fn env_of(key: &str) -> Option<&'static str> {
    let key = canon(key);
    KEYS.iter().find(|k| k.0 == key).map(|k| k.1)
}

/// Put saved settings into the environment where the environment does not set them already.
pub fn apply(home: &Path) {
    for (k, v) in read(home) {
        if let (Some(e), Some(v)) = (env_of(&k), v.as_str()) {
            if std::env::var_os(e).is_none() {
                std::env::set_var(e, v);
            }
        }
    }
}

/// A webhook address: https, or plain http only to this machine. The host is parsed, so
/// http://localhost.evil.tld/ and http://localhost:80@evil.tld/ are refused (CWE-319).
pub fn webhook_ok(url: &str) -> bool {
    let low = url
        .get(..8)
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    low == "https://"
        || (low.starts_with("http://") && crate::prov::this_machine(crate::prov::url_host(url)))
}

fn check(key: &str, val: &str) -> Result<(), String> {
    let num = |lo: u64, hi: u64| match val.parse::<u64>() {
        Ok(n) if (lo..=hi).contains(&n) => Ok(()),
        _ => Err(format!("{key} must be a whole number from {lo} to {hi}")),
    };
    match key {
        "install" | "here" | "update" | "noask" | "nofallback" | "quiet" => {
            if val == "0" || val == "1" {
                Ok(())
            } else {
                Err(format!("{key} is 0 or 1"))
            }
        }
        "steps" => num(1, 500),
        "max_tokens" => num(0, 1_000_000_000),
        "timeout" => num(5, 86_400),
        "ctx" => num(1024, 2_097_152),
        "webhook" if !webhook_ok(val) => {
            Err("webhook must be an https address (or http on localhost)".into())
        }
        "cran" | "url" if !(val.starts_with("https://") || val.starts_with("http://")) => {
            Err(format!("{key} must be an http(s) address"))
        }
        "models" if !Path::new(val).is_dir() => Err(format!("there is no folder at {val}")),
        "model" => crate::prov::Prov::parse(Some(val))
            .map(|_| ())
            .map_err(|e| format!("model {val:?} cannot be used here: {e}")),
        _ => Ok(()),
    }
}

/// `pacwiz config [list | get KEY | set KEY VALUE | unset KEY | path]`
pub fn cli(home: &Path, args: &[String]) -> Result<String, String> {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let saved = read(home);
    match a.as_slice() {
        [] | ["list"] => {
            let mut out = format!("settings in {}\n\n", path(home).display());
            for (k, e, what, def) in KEYS {
                let (val, from) = match (
                    std::env::var(e).ok().filter(|v| !v.is_empty()),
                    saved
                        .iter()
                        .find(|(old, _)| canon(old) == *k)
                        .and_then(|(_, v)| v.as_str()),
                ) {
                    (Some(v), Some(s)) if v == s => (v, "saved"),
                    (Some(v), _) => (v, "environment"),
                    (None, _) => (def.to_string(), "default"),
                };
                out.push_str(&format!("{k:<14} {val:<34} {from:<12} {what}\n"));
            }
            let ks = crate::secrets::status(home);
            out.push_str(&format!(
                "\nAPI keys (values never shown): {}\n",
                if ks.is_empty() {
                    "none; `pacwiz setup` stores one".to_string()
                } else {
                    ks.iter()
                        .map(|(k, f)| format!("{k} ({f})"))
                        .collect::<Vec<_>>()
                        .join(", ")
                }
            ));
            Ok(out)
        }
        ["get", k] => {
            let e = env_of(k)
                .ok_or_else(|| format!("unknown setting {k:?}; see pacwiz config list"))?;
            Ok(std::env::var(e)
                .ok()
                .or_else(|| {
                    saved
                        .iter()
                        .find(|(old, _)| canon(old) == canon(k))
                        .and_then(|(_, v)| v.as_str().map(String::from))
                })
                .unwrap_or_default())
        }
        ["set", k, v] => {
            env_of(k).ok_or_else(|| format!("unknown setting {k:?}; see pacwiz config list"))?;
            let k = canon(k);
            check(k, v)?;
            let mut m = saved;
            m.retain(|old, _| canon(old) != k);
            m.insert(k.to_string(), json!(v));
            write(home, &m)?;
            Ok(format!("{k} = {v}"))
        }
        ["unset", k] => {
            let k = canon(k);
            let mut m = saved;
            let n = m.len();
            m.retain(|old, _| canon(old) != k);
            if m.len() == n {
                return Err(format!("{k} is not set"));
            }
            write(home, &m)?;
            Ok(format!("{k} back to its default"))
        }
        ["path"] => Ok(path(home).display().to_string()),
        _ => Err("usage: pacwiz config [list | get KEY | set KEY VALUE | unset KEY | path]".into()),
    }
}

/// `pacwiz doctor`: what pacwiz can see on this machine, and what each missing piece is for.
pub fn doctor(home: &Path) -> String {
    use crate::prov::on_path;
    let ver = |cmd: &str, arg: &str| -> Option<String> {
        let o = std::process::Command::new(cmd).arg(arg).output().ok()?;
        let s = String::from_utf8_lossy(if o.stdout.is_empty() {
            &o.stderr
        } else {
            &o.stdout
        })
        .into_owned();
        s.lines()
            .next()
            .map(|l| l.trim().chars().take(60).collect())
    };
    let mut out = format!(
        "pacwiz {}  (labs, skills and settings in {})\n{}\n\n",
        env!("PACWIZ_VERSION"),
        home.display(),
        crate::sandbox::describe()
    );
    // set by secrets::shell_keys when it had keys to move out of the starting environment
    if cfg!(target_os = "macos") && std::env::var_os("PACWIZ_KEYS_MOVED").is_some() {
        out.push_str(
            "warning: API keys exported in your shell can be read by any program you run on \
             macOS, model code included; keep them in pacwiz's keys.env instead (pacwiz setup), \
             and remove the exports\n\n",
        );
    }
    let rows: &[(&str, &str, &str, &str)] = &[
        (
            "R",
            "Rscript",
            "--version",
            "R labs, pacwiz add  (https://cran.r-project.org)",
        ),
        (
            "Python",
            "python3",
            "--version",
            "Python labs  (https://python.org)",
        ),
        (
            "uv",
            "uv",
            "--version",
            "fast Python environments  (https://docs.astral.sh/uv)",
        ),
        (
            "Node",
            "node",
            "--version",
            "Node labs  (https://nodejs.org)",
        ),
        (
            "Rust",
            "cargo",
            "--version",
            "Rust labs  (https://rustup.rs)",
        ),
        ("Go", "go", "version", "Go labs  (https://go.dev/dl)"),
        (
            "Java",
            "java",
            "-version",
            "Java labs  (https://adoptium.net)",
        ),
        (
            "Maven",
            "mvn",
            "--version",
            "Maven packages in Java labs  (https://maven.apache.org)",
        ),
        (
            "Ruby",
            "ruby",
            "--version",
            "Ruby labs  (https://www.ruby-lang.org)",
        ),
        ("git", "git", "--version", "skills and GitHub sources"),
        (
            "Ollama",
            "ollama",
            "--version",
            "local and cloud models  (https://ollama.com)",
        ),
        (
            "Claude Code",
            "claude",
            "--version",
            "the claude model route",
        ),
    ];
    for (name, bin, arg, what) in rows {
        let bin = if *bin == "python3" && cfg!(windows) {
            "python"
        } else {
            bin
        };
        match on_path(bin).then(|| ver(bin, arg)).flatten() {
            Some(v) => out.push_str(&format!("  ok       {name:<12} {v}\n")),
            None => out.push_str(&format!("  missing  {name:<12} needed for {what}\n")),
        }
    }
    out.push_str("\nmodel: ");
    out.push_str(&match crate::prov::Prov::parse(None) {
        Ok(p) => format!("{} (change with pacwiz config set model ...)\n", p.label()),
        Err(e) => format!("none found. {e}\n"),
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn webhooks_go_by_https_or_to_this_machine() {
        for ok in [
            "http://localhost:8080/x",
            "http://127.0.0.1/x",
            "https://anything",
            "http://[::1]/h",
        ] {
            assert!(webhook_ok(ok), "{ok}");
        }
        for bad in [
            "http://localhost.evil.tld/",
            "http://localhost:80@evil.tld/",
            "http://127.0.0.1.evil.tld/",
            "http://evil.tld/",
            "ftp://localhost/",
        ] {
            assert!(!webhook_ok(bad), "{bad}");
        }
    }

    #[test]
    fn set_get_unset_and_validation() {
        let h = std::env::temp_dir().join(format!("pacwiz-test-config-{}", crate::lab::now_id()));
        assert!(cli(&h, &["set".into(), "steps".into(), "40".into()]).is_ok());
        assert!(cli(&h, &["set".into(), "steps".into(), "0".into()])
            .unwrap_err()
            .contains("1 to 500"));
        assert!(cli(&h, &["set".into(), "cran".into(), "ftp://x".into()]).is_err());
        assert!(cli(&h, &["set".into(), "nope".into(), "1".into()])
            .unwrap_err()
            .contains("unknown setting"));
        assert_eq!(read(&h)["steps"], "40");
        assert!(cli(&h, &[]).unwrap().contains("steps"));
        assert!(cli(&h, &["unset".into(), "steps".into()]).is_ok());
        assert!(read(&h).get("steps").is_none());
        assert!(cli(&h, &["unset".into(), "steps".into()]).is_err());
        let _ = std::fs::remove_dir_all(h);
    }
}
