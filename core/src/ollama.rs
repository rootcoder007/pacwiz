//! Ollama: local models, cloud models through the local server (name:cloud / name-cloud),
//! and the ollama.com API directly (ollama-cloud, with OLLAMA_API_KEY).

use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

#[derive(Debug, Clone, Default)]
pub struct Model {
    pub name: String,
    pub caps: Vec<String>,
    pub ctx: u64,
    pub gb: f64,
    pub cloud: bool,
}

impl Model {
    pub fn tools(&self) -> bool {
        // unknown capabilities (older servers, some cloud entries): let it try
        self.caps.is_empty() || self.caps.iter().any(|c| c == "tools")
    }
}

pub fn base() -> String {
    let h = std::env::var("OLLAMA_HOST")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "127.0.0.1:11434".into());
    let h = h.replace("0.0.0.0", "127.0.0.1");
    let h = if h.starts_with("http") {
        h
    } else {
        format!("http://{h}")
    };
    h.trim_end_matches('/').to_string()
}

pub fn is_cloud(name: &str) -> bool {
    name.ends_with(":cloud") || name.ends_with("-cloud")
}

/// ollama.com catalogue name -> the name the local server uses: "gpt-oss:120b" -> "gpt-oss:120b-cloud", "kimi-k2.6" -> "kimi-k2.6:cloud".
pub fn cloud_name(n: &str) -> String {
    if n.contains(':') {
        format!("{n}-cloud")
    } else {
        format!("{n}:cloud")
    }
}

fn get(url: &str, secs: u64) -> Option<Value> {
    ureq::get(url)
        .config()
        .timeout_global(Some(Duration::from_secs(secs)))
        .build()
        .call()
        .ok()?
        .into_body()
        .read_json()
        .ok()
}

fn show(name: &str) -> (Vec<String>, u64) {
    let r: Value = ureq::post(&format!("{}/api/show", base()))
        .config()
        .timeout_global(Some(Duration::from_secs(10)))
        .build()
        .send_json(json!({"model": name}))
        .ok()
        .and_then(|r| r.into_body().read_json().ok())
        .unwrap_or(Value::Null);
    let caps = r["capabilities"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|c| c.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();
    let ctx = r["model_info"]
        .as_object()
        .and_then(|o| {
            o.iter()
                .find(|(k, _)| k.ends_with(".context_length"))
                .and_then(|(_, v)| v.as_u64())
        })
        .unwrap_or(0);
    (caps, ctx)
}

/// Models the local server has, with capabilities and context length (queried in parallel).
pub fn local() -> Option<Vec<Model>> {
    let r = get(&format!("{}/api/tags", base()), 2)?;
    let names: Vec<(String, f64)> = r["models"]
        .as_array()?
        .iter()
        .filter_map(|m| {
            Some((
                m["name"].as_str()?.to_string(),
                m["size"].as_f64().unwrap_or(0.0) / 1e9,
            ))
        })
        .collect();
    let hs: Vec<_> = names
        .into_iter()
        .map(|(n, gb)| {
            std::thread::spawn(move || {
                let (caps, ctx) = show(&n);
                Model {
                    cloud: is_cloud(&n),
                    name: n,
                    caps,
                    ctx,
                    gb,
                }
            })
        })
        .collect();
    Some(hs.into_iter().filter_map(|h| h.join().ok()).collect())
}

/// Cloud models ollama.com offers, under their local names.
pub fn catalogue() -> Vec<String> {
    get("https://ollama.com/api/tags", 10)
        .and_then(|r| r["models"].as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|m| m["name"].as_str().map(cloud_name))
        .collect()
}

/// Best default: a local model that can call tools, else a cloud one.
pub fn pick(ms: &[Model]) -> Option<String> {
    let ok = |m: &&Model| !m.caps.is_empty() && m.caps.iter().any(|c| c == "tools");
    ms.iter()
        .filter(|m| !m.cloud)
        .find(ok)
        .or_else(|| ms.iter().filter(|m| m.cloud).find(ok))
        .map(|m| m.name.clone())
}

/// `dir` itself, or the models folder inside it: Ollama keeps `manifests` and `blobs` in one.
pub fn store_in(dir: &Path) -> Option<PathBuf> {
    ["", "models", ".ollama/models", "ollama/models"]
        .iter()
        .map(|s| {
            if s.is_empty() {
                dir.to_path_buf()
            } else {
                dir.join(s)
            }
        })
        .find(|p| p.join("manifests").is_dir() && p.join("blobs").is_dir())
}

/// Files under a manifests folder: one for each model tag.
fn count(dir: &Path, depth: usize) -> usize {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return 0;
    };
    rd.flatten()
        .take(500)
        .map(|e| match e.file_type() {
            Ok(t) if t.is_dir() && depth < 4 => count(&e.path(), depth + 1),
            Ok(t) if t.is_file() => 1,
            _ => 0,
        })
        .sum()
}

fn look(dir: &Path, depth: usize, out: &mut Vec<(PathBuf, usize)>) {
    if let Some(s) = store_in(dir) {
        let real = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
        let n = count(&s.join("manifests"), 0);
        if n > 0 && !out.iter().any(|o| real(&o.0) == real(&s)) {
            out.push((s, n));
        }
    }
    if depth == 0 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    // links are not followed, and a crowded folder is only looked at in part
    for e in rd.flatten().take(200) {
        if e.file_type().is_ok_and(|t| t.is_dir())
            && !e.file_name().to_string_lossy().starts_with('.')
        {
            look(&e.path(), depth - 1, out);
        }
    }
}

/// Model folders on this machine, other drives included, each with how many models it holds.
pub fn stores() -> Vec<(PathBuf, usize)> {
    let mut out = vec![];
    let user = std::env::var("USER").unwrap_or_default();
    let here = [
        std::env::var("OLLAMA_MODELS").ok(),
        std::env::var("HOME").ok(),
        std::env::var("USERPROFILE").ok(),
        Some("/usr/share/ollama".into()),
        Some("/var/lib/ollama".into()),
    ];
    for d in here.into_iter().flatten().filter(|d| !d.is_empty()) {
        look(Path::new(&d), 0, &mut out);
    }
    if cfg!(windows) {
        for l in 'D'..='Z' {
            look(Path::new(&format!("{l}:\\")), 1, &mut out);
        }
    } else {
        // where Linux and macOS mount drives; two folders down is enough for a copied home
        for d in [
            format!("/run/media/{user}"),
            format!("/media/{user}"),
            "/mnt".into(),
            "/Volumes".into(),
        ] {
            look(Path::new(&d), 2, &mut out);
        }
    }
    out
}

/// Start the server on this machine and wait up to twenty seconds for it. It keeps running after
/// pacwiz leaves, and reads its models from OLLAMA_MODELS (the `models` setting) when that is set.
pub fn start() -> Result<(), String> {
    use std::process::Stdio;
    if let Ok(d) = std::env::var("OLLAMA_MODELS") {
        if !d.is_empty() && !Path::new(&d).is_dir() {
            return Err(format!(
                "no models folder at {d}: is the drive plugged in? `pacwiz config set models FOLDER` changes it"
            ));
        }
    }
    let mut c = Command::new("ollama");
    c.arg("serve")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // its own process group, so Ctrl-C in pacwiz does not stop the server
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut c, 0);
    c.spawn().map_err(|e| format!("cannot start ollama: {e}"))?;
    for _ in 0..40 {
        std::thread::sleep(Duration::from_millis(500));
        if get(&format!("{}/api/version", base()), 2).is_some() {
            return Ok(());
        }
    }
    Err("ollama did not answer; run `ollama serve` in another terminal to see why".into())
}

/// The server is not answering: when it belongs on this machine, offer to start it.
fn offer_start() -> Option<Vec<Model>> {
    if !crate::prov::this_machine(crate::prov::url_host(&base()))
        || !crate::sys::yes("Ollama is not running. Start it now?")
    {
        return None;
    }
    if let Err(e) = start() {
        eprintln!("  {e}");
    }
    local()
}

/// Make sure the local server can run `name`: cloud models are pulled on first use (a small
/// manifest); a missing local model is an error naming the command, since it can be gigabytes.
pub fn ensure(name: &str) -> Result<Model, String> {
    let ms = local().or_else(offer_start).ok_or_else(|| {
        format!(
            "Ollama is not answering at {} (start it with `ollama serve`)",
            base()
        )
    })?;
    if let Some(m) = ms
        .iter()
        .find(|m| m.name == name || m.name == format!("{name}:latest"))
    {
        return check_tools(m.clone(), &ms);
    }
    if !is_cloud(name) {
        return Err(format!(
            "Ollama has no model {name:?}. Download it with: ollama pull {name}"
        ));
    }
    eprintln!("  pulling cloud model {name} ...");
    let st = Command::new("ollama")
        .args(["pull", name])
        .status()
        .map_err(|e| format!("cannot run ollama: {e}"))?;
    if !st.success() {
        return Err(format!(
            "`ollama pull {name}` failed; cloud models need `ollama signin` first"
        ));
    }
    let (caps, ctx) = show(name);
    check_tools(
        Model {
            name: name.into(),
            caps,
            ctx,
            cloud: true,
            gb: 0.0,
        },
        &ms,
    )
}

fn check_tools(m: Model, all: &[Model]) -> Result<Model, String> {
    if m.tools() {
        return Ok(m);
    }
    let alt: Vec<&str> = all
        .iter()
        .filter(|x| x.caps.iter().any(|c| c == "tools"))
        .map(|x| x.name.as_str())
        .take(8)
        .collect();
    Err(format!(
        "{} cannot call tools, which pacwiz needs. Models here that can: {}",
        m.name,
        alt.join(", ")
    ))
}

/// Context to ask for: the model's own limit, capped (KV cache memory grows with it).
pub fn num_ctx(m: &Model) -> u64 {
    let cap = std::env::var("PACWIZ_NUM_CTX")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(32_768);
    if m.ctx == 0 {
        cap
    } else {
        m.ctx.min(cap)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cloud_names() {
        assert_eq!(cloud_name("gpt-oss:120b"), "gpt-oss:120b-cloud");
        assert_eq!(cloud_name("kimi-k2.6"), "kimi-k2.6:cloud");
        assert!(
            is_cloud("deepseek-v4-flash:cloud")
                && is_cloud("gemma4:31b-cloud")
                && !is_cloud("qwen3.5:4b")
        );
    }

    #[test]
    fn pick_prefers_local_tool_models() {
        let m = |n: &str, caps: &[&str]| Model {
            name: n.into(),
            caps: caps.iter().map(|s| s.to_string()).collect(),
            cloud: is_cloud(n),
            ..Default::default()
        };
        let ms = vec![
            m("gemma3:270m", &["completion"]),
            m("gpt-oss:120b-cloud", &["completion", "tools"]),
            m("qwen3.5:4b", &["completion", "tools"]),
        ];
        assert_eq!(pick(&ms).unwrap(), "qwen3.5:4b");
        assert_eq!(pick(&ms[..2]).unwrap(), "gpt-oss:120b-cloud");
        assert!(pick(&ms[..1]).is_none());
        assert!(check_tools(ms[0].clone(), &ms)
            .unwrap_err()
            .contains("qwen3.5:4b"));
    }

    #[test]
    fn ctx_capped() {
        let mut m = Model {
            ctx: 262_144,
            ..Default::default()
        };
        assert_eq!(num_ctx(&m), 32_768);
        m.ctx = 8192;
        assert_eq!(num_ctx(&m), 8192);
    }
}

#[cfg(test)]
mod store_tests {
    use super::*;

    #[test]
    fn finds_a_models_folder_two_folders_down_a_drive() {
        let t = std::env::temp_dir().join(format!("pacwiz-stores-{}", std::process::id()));
        let m = t.join("drive/oldhome/.ollama/models");
        std::fs::create_dir_all(m.join("manifests/registry/library/llama")).unwrap();
        std::fs::create_dir_all(m.join("blobs")).unwrap();
        std::fs::write(m.join("manifests/registry/library/llama/3b"), "{}").unwrap();
        let mut out = vec![];
        look(&t, 2, &mut out);
        assert_eq!(out, vec![(m.clone(), 1)]);
        assert_eq!(store_in(&t.join("drive/oldhome")), Some(m.clone()));
        assert_eq!(store_in(&t), None);
        std::fs::remove_dir_all(&t).unwrap();
    }
}
