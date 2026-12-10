//! Model providers. Each keeps its own message format, so nothing (thinking blocks, ids) is lost in conversion.
//! ollama    = Ollama native /api/chat: local models, cloud models via the local server, or ollama.com directly
//! compat    = any OpenAI-compatible /chat/completions server (OpenAI, OpenRouter, Gemini, DeepSeek, Grok, Muse, vLLM, LM Studio, Groq)
//! anthropic = Anthropic Messages API (raw HTTP; no official Rust SDK)
//! claude    = Claude Code CLI, which drives pacwiz through MCP (handled in agent.rs)
//! mock      = scripted replies for tests and CI

use serde_json::{json, Value};
use std::time::Duration;

#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    Ollama,
    Compat,
    Anthropic,
    Claude,
    Mock,
}

#[derive(Debug, Clone)]
pub struct Prov {
    pub kind: Kind,
    pub name: String,
    pub base: String,
    pub key: Option<String>,
    pub model: String,
    pub num_ctx: u64,
    mock: Vec<Value>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Call {
    pub id: String,
    pub name: String,
    pub args: Value,
}

#[derive(Debug, Default)]
pub struct Turn {
    pub text: String,
    pub calls: Vec<Call>,
    pub tin: u64,
    pub tout: u64,
}

pub const ANTHROPIC_DEFAULT: &str = "claude-opus-5-5";

fn env(k: &str) -> Option<String> {
    std::env::var(k).ok().filter(|v| !v.trim().is_empty())
}

pub fn on_path(bin: &str) -> bool {
    let exts: &[&str] = if cfg!(windows) {
        &[".exe", ".cmd", ""]
    } else {
        &[""]
    };
    std::env::var_os("PATH")
        .map(|p| {
            std::env::split_paths(&p)
                .any(|d| exts.iter().any(|e| d.join(format!("{bin}{e}")).is_file()))
        })
        .unwrap_or(false)
}

/// Is `host` (a name or address, with no port) this machine?
pub(crate) fn this_machine(host: &str) -> bool {
    let h = host.trim_start_matches('[').trim_end_matches(']');
    h.eq_ignore_ascii_case("localhost")
        || h.parse::<std::net::IpAddr>()
            .is_ok_and(|ip| ip.is_loopback() || ip.is_unspecified())
}

/// The host of `url` ("scheme://user@host:port/path"), without its port.
pub(crate) fn url_host(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |x| x.1);
    let auth = rest.split(['/', '?', '#']).next().unwrap_or("");
    let hp = auth.rsplit_once('@').map_or(auth, |x| x.1);
    if hp.starts_with('[') {
        hp.split_once(']')
            .map_or(hp, |x| x.0)
            .trim_start_matches('[')
    } else {
        hp.split(':').next().unwrap_or(hp)
    }
}

/// A server address as given (OPENAI_BASE_URL and the like): with no scheme it gets https://,
/// or http:// when it is this machine, never plain http to another one by default (CWE-319).
pub fn with_scheme(base: &str) -> String {
    let b = base.trim();
    if b.is_empty() || b.contains("://") {
        b.to_string()
    } else if this_machine(url_host(b)) {
        format!("http://{b}")
    } else {
        format!("https://{b}")
    }
}

/// Ok when an API key may go to `url`: https, or plain http on this machine. Plain http to
/// another machine shows the key to anyone on the path (CWE-319), so it is refused unless
/// PACWIZ_ALLOW_HTTP=1 says this network is the user's own.
pub fn key_safe(url: &str) -> Result<(), String> {
    let plain = url
        .get(..7)
        .is_some_and(|s| s.eq_ignore_ascii_case("http://"));
    if !plain || this_machine(url_host(url)) {
        return Ok(());
    }
    if std::env::var("PACWIZ_ALLOW_HTTP").is_ok_and(|v| v == "1") {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| {
            eprintln!(
                "  warning: sending an API key over plain http to {} (PACWIZ_ALLOW_HTTP=1)",
                url_host(url)
            );
        });
        return Ok(());
    }
    Err(format!(
        "not sending the API key to {}: plain http to another machine would show it to anyone on the way. Use https://, or set PACWIZ_ALLOW_HTTP=1 if the network between is yours",
        url_host(url)
    ))
}

impl Prov {
    fn mk(kind: Kind, name: &str, base: &str, key: Option<String>, model: &str) -> Prov {
        Prov {
            kind,
            name: name.into(),
            base: with_scheme(base),
            key,
            model: model.into(),
            num_ctx: 0,
            mock: vec![],
        }
    }

    pub fn label(&self) -> String {
        if self.model.is_empty() {
            self.name.clone()
        } else {
            format!("{}:{}", self.name, self.model)
        }
    }

    /// "provider:model", or None to detect what this machine has.
    /// Tests: a provider that gives these replies in turn.
    #[cfg(test)]
    pub fn mock(replies: Vec<Value>) -> Prov {
        let mut p = Prov::mk(Kind::Mock, "mock", "", None, "");
        p.mock = replies;
        p
    }

    pub fn parse(spec: Option<&str>) -> Result<Prov, String> {
        let spec = match spec.map(String::from).or_else(|| env("PACWIZ_MODEL")) {
            Some(s) => s,
            None => return Prov::detect(),
        };
        let (p, m) = spec.split_once(':').unwrap_or((spec.as_str(), ""));
        let need = |k: &str| env(k).ok_or_else(|| format!("{p} needs {k} set in the environment"));
        Ok(match p {
            "ollama" => {
                let mo = if m.is_empty() {
                    let ms = crate::ollama::local().ok_or("Ollama is not running")?;
                    let n = crate::ollama::pick(&ms).ok_or("Ollama has no model that can call tools: try `ollama pull qwen3.5:4b`")?;
                    crate::ollama::ensure(&n)?
                } else {
                    crate::ollama::ensure(m)?
                };
                let mut pv = Prov::mk(Kind::Ollama, "ollama", &crate::ollama::base(), None, &mo.name);
                if !mo.cloud {
                    pv.num_ctx = crate::ollama::num_ctx(&mo);
                }
                pv
            }
            "ollama-cloud" => Prov::mk(Kind::Ollama, "ollama-cloud", "https://ollama.com", Some(need("OLLAMA_API_KEY")?), if m.is_empty() { "gpt-oss:120b" } else { m }),
            "openai" => Prov::mk(Kind::Compat, "openai", &env("OPENAI_BASE_URL").unwrap_or("https://api.openai.com/v1".into()), Some(need("OPENAI_API_KEY")?), if m.is_empty() { "gpt-5" } else { m }),
            "openrouter" => Prov::mk(Kind::Compat, "openrouter", "https://openrouter.ai/api/v1", Some(need("OPENROUTER_API_KEY")?), if m.is_empty() { "openrouter/auto" } else { m }),
            // both speak OpenAI's /chat/completions (ai.google.dev/gemini-api/docs/openai, api-docs.deepseek.com)
            "gemini" => Prov::mk(Kind::Compat, "gemini", "https://generativelanguage.googleapis.com/v1beta/openai", Some(need("GEMINI_API_KEY")?), if m.is_empty() { "gemini-flash-latest" } else { m }),
            "deepseek" => Prov::mk(Kind::Compat, "deepseek", "https://api.deepseek.com", Some(need("DEEPSEEK_API_KEY")?), if m.is_empty() { "deepseek-flash" } else { m }),
            // xAI (docs.grok.com) and Meta's Model API (dev.meta.ai): OpenAI's /chat/completions too
            "grok" | "xai" => Prov::mk(Kind::Compat, "grok", "https://api.x.ai/v1", Some(need("XAI_API_KEY")?), if m.is_empty() { "grok-4.7" } else { m }),
            "muse" | "meta" => {
                let key = env("MODEL_API_KEY").or_else(|| env("META_API_KEY")).ok_or("muse needs MODEL_API_KEY (or META_API_KEY) set: a key from dev.meta.ai")?;
                Prov::mk(Kind::Compat, "muse", "https://api.meta.ai/v1", Some(key), if m.is_empty() { "muse-spark-1.3" } else { m })
            }
            // Amazon Bedrock's OpenAI-compatible endpoint, with a Bedrock API key; by default Amazon's
            // open-weight Ergo through its global inference profile (the bare model ID is refused)
            "bedrock" | "ergo" | "amazon" => {
                let region = env("AWS_REGION").or_else(|| env("AWS_DEFAULT_REGION")).unwrap_or("us-east-1".into());
                if !region.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
                    return Err(format!("AWS_REGION {region:?} is not a region name"));
                }
                let key = env("AWS_BEARER_TOKEN_BEDROCK").ok_or("bedrock needs AWS_BEARER_TOKEN_BEDROCK set: a Bedrock API key from the AWS console")?;
                Prov::mk(Kind::Compat, "bedrock", &format!("https://bedrock-runtime.{region}.amazonaws.com/openai/v1"), Some(key), if m.is_empty() { "global.amazon.ergo-1.0" } else { m })
            }
            "compat" => Prov::mk(Kind::Compat, "compat", &need("PACWIZ_BASE_URL")?, env("PACWIZ_API_KEY"), m),
            "anthropic" => {
                let key = env("ANTHROPIC_API_KEY").or_else(|| env("ANTHROPIC_AUTH_TOKEN").map(|t| format!("Bearer {t}")));
                Prov::mk(Kind::Anthropic, "anthropic", &env("ANTHROPIC_BASE_URL").unwrap_or("https://api.anthropic.com".into()), Some(key.ok_or("anthropic needs ANTHROPIC_API_KEY set")?), if m.is_empty() { ANTHROPIC_DEFAULT } else { m })
            }
            "claude" => {
                if !on_path("claude") {
                    return Err("Claude Code (claude) is not on PATH".into());
                }
                Prov::mk(Kind::Claude, "claude", "", None, m)
            }
            "mock" => {
                let f = need("PACWIZ_MOCK")?;
                let txt = std::fs::read_to_string(&f).map_err(|e| format!("{f}: {e}"))?;
                let v: Value = serde_json::from_str(&txt).map_err(|e| format!("{f}: {e}"))?;
                let mut pv = Prov::mk(Kind::Mock, "mock", "", None, "");
                pv.mock = v.as_array().cloned().ok_or("PACWIZ_MOCK must hold a JSON array")?;
                pv
            }
            _ => return Err(format!("unknown provider {p:?}: use ollama, ollama-cloud, openai, openrouter, gemini, deepseek, grok, muse, bedrock (ergo), anthropic, claude, compat or mock")),
        })
    }

    /// Zero-setup choice: env model, API keys, Claude Code, then a local Ollama model.
    pub fn detect() -> Result<Prov, String> {
        if env("ANTHROPIC_API_KEY").is_some() || env("ANTHROPIC_AUTH_TOKEN").is_some() {
            return Prov::parse(Some("anthropic"));
        }
        if env("OPENAI_API_KEY").is_some() {
            return Prov::parse(Some("openai"));
        }
        if env("OPENROUTER_API_KEY").is_some() {
            return Prov::parse(Some("openrouter"));
        }
        if env("GEMINI_API_KEY").is_some() {
            return Prov::parse(Some("gemini"));
        }
        if env("DEEPSEEK_API_KEY").is_some() {
            return Prov::parse(Some("deepseek"));
        }
        if env("XAI_API_KEY").is_some() {
            return Prov::parse(Some("grok"));
        }
        if env("MODEL_API_KEY")
            .or_else(|| env("META_API_KEY"))
            .is_some()
        {
            return Prov::parse(Some("muse"));
        }
        if env("AWS_BEARER_TOKEN_BEDROCK").is_some() {
            return Prov::parse(Some("bedrock"));
        }
        if on_path("claude") {
            return Prov::parse(Some("claude"));
        }
        if let Some(n) = crate::ollama::local().and_then(|ms| crate::ollama::pick(&ms)) {
            return Prov::parse(Some(&format!("ollama:{n}")));
        }
        Err("no model found. Do one of: install Ollama (https://ollama.com) and run `ollama pull qwen3.5:4b`; \
             or set ANTHROPIC_API_KEY, OPENAI_API_KEY, OPENROUTER_API_KEY, GEMINI_API_KEY, DEEPSEEK_API_KEY, XAI_API_KEY or MODEL_API_KEY (Meta); or install Claude Code."
            .into())
    }

    /// First message list for a question.
    pub fn start(&self, question: &str) -> Vec<Value> {
        vec![json!({"role": "user", "content": question})]
    }

    /// One model call. Appends the assistant message to `msgs` and returns its text and tool calls.
    pub fn step(
        &self,
        system: &str,
        tools: &[Value],
        msgs: &mut Vec<Value>,
    ) -> Result<Turn, String> {
        match self.kind {
            Kind::Ollama => self.step_ollama(system, tools, msgs),
            Kind::Compat => self.step_compat(system, tools, msgs),
            Kind::Anthropic => self.step_anthropic(system, tools, msgs),
            Kind::Mock => self.step_mock(msgs),
            Kind::Claude => Err("claude runs through MCP, not step()".into()),
        }
    }

    /// Append tool results (call, output, is_error) in this provider's format.
    pub fn push_results(&self, msgs: &mut Vec<Value>, res: &[(Call, String, bool)]) {
        match self.kind {
            Kind::Anthropic => {
                let blocks: Vec<Value> = res
                    .iter()
                    .map(|(c, out, err)| json!({"type": "tool_result", "tool_use_id": c.id, "content": out, "is_error": err}))
                    .collect();
                msgs.push(json!({"role": "user", "content": blocks}));
            }
            Kind::Ollama => {
                for (c, out, _) in res {
                    msgs.push(json!({"role": "tool", "tool_name": c.name, "content": out}));
                }
            }
            _ => {
                for (c, out, _) in res {
                    msgs.push(json!({"role": "tool", "tool_call_id": c.id, "name": c.name, "content": out}));
                }
            }
        }
    }

    fn step_ollama(
        &self,
        system: &str,
        tools: &[Value],
        msgs: &mut Vec<Value>,
    ) -> Result<Turn, String> {
        let mut all = vec![json!({"role": "system", "content": system})];
        all.extend(msgs.iter().cloned());
        let tools: Vec<Value> = tools
            .iter()
            .map(|t| json!({"type": "function", "function": {"name": t["name"], "description": t["description"], "parameters": t["schema"]}}))
            .collect();
        let mut body =
            json!({"model": self.model, "messages": all, "tools": tools, "stream": false});
        if self.num_ctx > 0 {
            body["options"] = json!({"num_ctx": self.num_ctx});
        }
        let mut hdr = vec![];
        if let Some(k) = &self.key {
            hdr.push(("Authorization".to_string(), format!("Bearer {k}")));
        }
        let r = post(&format!("{}/api/chat", self.base), &hdr, &body)?;
        let msg = &r["message"];
        if msg.is_null() {
            return Err(format!(
                "unexpected reply: {}",
                crate::lab::clip(&r.to_string(), 500)
            ));
        }
        let mut t = parse_compat(msg, msgs.len());
        t.tin = r["prompt_eval_count"].as_u64().unwrap_or(0);
        t.tout = r["eval_count"].as_u64().unwrap_or(0);
        let mut keep = json!({"role": "assistant", "content": t.text});
        if !t.calls.is_empty() {
            keep["tool_calls"] = json!(t
                .calls
                .iter()
                .map(|c| json!({"function": {"name": c.name, "arguments": c.args}}))
                .collect::<Vec<_>>());
        }
        msgs.push(keep);
        Ok(t)
    }

    fn step_compat(
        &self,
        system: &str,
        tools: &[Value],
        msgs: &mut Vec<Value>,
    ) -> Result<Turn, String> {
        let mut all = vec![json!({"role": "system", "content": system})];
        all.extend(msgs.iter().cloned());
        let tools: Vec<Value> = tools
            .iter()
            .map(|t| json!({"type": "function", "function": {"name": t["name"], "description": t["description"], "parameters": t["schema"]}}))
            .collect();
        let mut body = json!({"model": self.model, "messages": all});
        if !tools.is_empty() {
            body["tools"] = json!(tools);
        }
        let mut hdr = vec![];
        if let Some(k) = &self.key {
            hdr.push(("Authorization".to_string(), format!("Bearer {k}")));
        }
        let r = post(
            &format!("{}/chat/completions", self.base.trim_end_matches('/')),
            &hdr,
            &body,
        )?;
        let msg = r["choices"][0]["message"].clone();
        if msg.is_null() {
            return Err(format!(
                "unexpected reply: {}",
                crate::lab::clip(&r.to_string(), 500)
            ));
        }
        let mut t = parse_compat(&msg, msgs.len());
        t.tin = r["usage"]["prompt_tokens"].as_u64().unwrap_or(0);
        t.tout = r["usage"]["completion_tokens"].as_u64().unwrap_or(0);
        // Store the message with ids filled in, so tool results can refer to them.
        let mut keep =
            json!({"role": "assistant", "content": msg["content"].as_str().unwrap_or("")});
        if !t.calls.is_empty() {
            keep["tool_calls"] = json!(t
                .calls
                .iter()
                .map(|c| json!({"id": c.id, "type": "function", "function": {"name": c.name, "arguments": c.args.to_string()}}))
                .collect::<Vec<_>>());
        }
        msgs.push(keep);
        Ok(t)
    }

    fn step_anthropic(
        &self,
        system: &str,
        tools: &[Value],
        msgs: &mut Vec<Value>,
    ) -> Result<Turn, String> {
        let tools: Vec<Value> = tools
            .iter()
            .map(|t| json!({"name": t["name"], "description": t["description"], "input_schema": t["schema"]}))
            .collect();
        let mut body = json!({
            "model": self.model, "max_tokens": 16000,
            "system": [{"type": "text", "text": system}],
            "cache_control": {"type": "ephemeral"},
            "messages": msgs,
        });
        if !tools.is_empty() {
            body["tools"] = json!(tools);
        }
        let key = self.key.clone().unwrap_or_default();
        let mut hdr = vec![("anthropic-version".to_string(), "2023-06-01".to_string())];
        if let Some(tok) = key.strip_prefix("Bearer ") {
            hdr.push(("Authorization".into(), format!("Bearer {tok}")));
        } else {
            hdr.push(("x-api-key".into(), key));
        }
        // Server-side refusal fallback on current models; PACWIZ_NO_FALLBACK=1 turns it off.
        let fb = [
            "claude-opus-5-5",
            "claude-sonnet-5-5",
            "claude-fable-5-2",
            "claude-fable-5-1",
            "claude-opus-5",
        ];
        if fb.contains(&self.model.as_str()) && env("PACWIZ_NO_FALLBACK").is_none() {
            hdr.push((
                "anthropic-beta".into(),
                "server-side-fallback-2026-07-01".into(),
            ));
            body["fallbacks"] = json!("default");
        }
        let r = post(
            &format!("{}/v1/messages", self.base.trim_end_matches('/')),
            &hdr,
            &body,
        )?;
        let content = r["content"].clone();
        if !content.is_array() {
            return Err(format!(
                "unexpected reply: {}",
                crate::lab::clip(&r.to_string(), 500)
            ));
        }
        let mut t = Turn::default();
        for b in content.as_array().unwrap() {
            match b["type"].as_str() {
                Some("text") => t.text.push_str(b["text"].as_str().unwrap_or("")),
                Some("tool_use") => t.calls.push(Call {
                    id: b["id"].as_str().unwrap_or("").into(),
                    name: b["name"].as_str().unwrap_or("").into(),
                    args: b["input"].clone(),
                }),
                _ => {}
            }
        }
        if r["stop_reason"] == "refusal" {
            t.calls.clear();
            t.text = format!(
                "[the model declined: {}]",
                r["stop_details"]["category"]
                    .as_str()
                    .unwrap_or("no reason given")
            );
        }
        let u = &r["usage"];
        t.tin = [
            "input_tokens",
            "cache_read_input_tokens",
            "cache_creation_input_tokens",
        ]
        .iter()
        .map(|k| u[k].as_u64().unwrap_or(0))
        .sum();
        t.tout = u["output_tokens"].as_u64().unwrap_or(0);
        // Keep the whole content (thinking blocks included) exactly as returned.
        msgs.push(json!({"role": "assistant", "content": content}));
        Ok(t)
    }

    fn step_mock(&self, msgs: &mut Vec<Value>) -> Result<Turn, String> {
        let i = msgs.iter().filter(|m| m["role"] == "assistant").count();
        let r = self
            .mock
            .get(i)
            .cloned()
            .unwrap_or(json!({"text": "(mock script ended)"}));
        let msg = json!({
            "content": r["text"],
            "tool_calls": r["calls"].as_array().map(|a| a.iter().map(|c| json!({"function": {"name": c["name"], "arguments": c["args"]}})).collect::<Vec<_>>()),
        });
        let mut t = parse_compat(&msg, msgs.len());
        // a script may say what each reply cost, to test token limits
        t.tin = r["tin"].as_u64().unwrap_or(t.tin);
        t.tout = r["tout"].as_u64().unwrap_or(t.tout);
        let mut keep = json!({"role": "assistant", "content": t.text});
        keep["tool_calls"] = json!(t.calls.iter().map(|c| json!({"id": c.id, "function": {"name": c.name, "arguments": c.args.to_string()}})).collect::<Vec<_>>());
        msgs.push(keep);
        Ok(t)
    }
}

/// OpenAI-style assistant message -> Turn. Arguments may be a JSON string or an object (Ollama).
pub fn parse_compat(msg: &Value, n: usize) -> Turn {
    let mut t = Turn {
        text: msg["content"].as_str().unwrap_or("").to_string(),
        ..Default::default()
    };
    for (j, c) in msg["tool_calls"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
    {
        let f = &c["function"];
        let args = match &f["arguments"] {
            Value::String(s) => serde_json::from_str(s).unwrap_or(Value::Null),
            Value::Null => json!({}),
            v => v.clone(),
        };
        let id = c["id"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(String::from)
            .unwrap_or_else(|| format!("call_{n}_{j}"));
        t.calls.push(Call {
            id,
            name: f["name"].as_str().unwrap_or("").into(),
            args,
        });
    }
    t
}

/// The config of a request that carries a key: no redirect is followed, as ureq would send the
/// key on to wherever it points, another host or plain http (CWE-201, CWE-522); and to this
/// machine no proxy from HTTP_PROXY, which would get the key in clear.
pub(crate) fn keyed<B>(r: ureq::RequestBuilder<B>, url: &str) -> ureq::RequestBuilder<B> {
    let c = r.config().max_redirects(0);
    if this_machine(url_host(url)) {
        c.proxy(None).build()
    } else {
        c.build()
    }
}

/// The error for a 3xx to a request that carries a key.
pub(crate) fn moved(url: &str, r: &ureq::http::Response<ureq::Body>) -> String {
    let to = r
        .headers()
        .get("location")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("?");
    format!(
        "{} redirected (HTTP {}) to {}: not followed, so the key is not sent on there",
        url_host(url),
        r.status().as_u16(),
        crate::guard::term(to)
    )
}

/// POST JSON with retries on 429/5xx and network errors (1, 2, 4 s, or the server's retry-after).
fn post(url: &str, hdr: &[(String, String)], body: &Value) -> Result<Value, String> {
    let secret =
        |k: &str| k.eq_ignore_ascii_case("authorization") || k.eq_ignore_ascii_case("x-api-key");
    if hdr.iter().any(|(k, _)| secret(k)) {
        key_safe(url)?;
    }
    let mut wait = 1u64;
    for attempt in 0..4 {
        // an error status is a response here, not an Err: its body says what went wrong
        let mut rq = keyed(ureq::post(url), url)
            .config()
            .timeout_global(Some(Duration::from_secs(600)))
            .http_status_as_error(false)
            .build();
        for (k, v) in hdr {
            rq = rq.header(k, v);
        }
        match rq.send_json(body.clone()) {
            Ok(mut r) if r.status().is_success() => {
                return r
                    .body_mut()
                    .read_json()
                    .map_err(|e| format!("bad JSON from {url}: {e}"))
            }
            Ok(r) if r.status().is_redirection() => return Err(moved(url, &r)),
            Ok(mut r) => {
                let code = r.status().as_u16();
                let ra = r
                    .headers()
                    .get("retry-after")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|s| s.parse::<u64>().ok());
                let txt = r.body_mut().read_to_string().unwrap_or_default();
                if (code == 429 || code >= 500) && attempt < 3 {
                    std::thread::sleep(Duration::from_secs(ra.unwrap_or(wait).min(60)));
                    wait *= 2;
                    continue;
                }
                return Err(format!(
                    "HTTP {code} from {url}: {}",
                    crate::lab::clip(&txt, 800)
                ));
            }
            Err(e) => {
                if attempt < 3 {
                    std::thread::sleep(Duration::from_secs(wait));
                    wait *= 2;
                    continue;
                }
                return Err(format!("{url}: {e}"));
            }
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compat_args_string_object_and_bad() {
        let m = json!({"content": null, "tool_calls": [
            {"id": "a", "function": {"name": "run", "arguments": "{\"code\":\"1\"}"}},
            {"function": {"name": "find", "arguments": {"query": "x"}}},
            {"id": "", "function": {"name": "run", "arguments": "{broken"}}
        ]});
        let t = parse_compat(&m, 3);
        assert_eq!(t.text, "");
        assert_eq!(
            t.calls[0],
            Call {
                id: "a".into(),
                name: "run".into(),
                args: json!({"code": "1"})
            }
        );
        assert_eq!(t.calls[1].id, "call_3_1");
        assert_eq!(t.calls[1].args, json!({"query": "x"}));
        assert_eq!(t.calls[2].args, Value::Null);
    }

    #[test]
    fn anthropic_results_in_one_user_message() {
        let p = Prov::mk(Kind::Anthropic, "anthropic", "", None, ANTHROPIC_DEFAULT);
        let c = |id: &str| Call {
            id: id.into(),
            name: "run".into(),
            args: json!({}),
        };
        let mut m = vec![];
        p.push_results(
            &mut m,
            &[(c("1"), "ok".into(), false), (c("2"), "bad".into(), true)],
        );
        assert_eq!(m.len(), 1);
        assert_eq!(m[0]["content"][1]["tool_use_id"], "2");
        assert_eq!(m[0]["content"][1]["is_error"], true);
    }

    #[test]
    fn compat_results_one_message_each() {
        let p = Prov::mk(Kind::Compat, "ollama", "", None, "x");
        let c = Call {
            id: "9".into(),
            name: "run".into(),
            args: json!({}),
        };
        let mut m = vec![];
        p.push_results(
            &mut m,
            &[(c.clone(), "a".into(), false), (c, "b".into(), false)],
        );
        assert_eq!(m.len(), 2);
        assert_eq!(m[1]["tool_call_id"], "9");
    }

    #[test]
    fn ollama_results_name_the_tool() {
        let p = Prov::mk(Kind::Ollama, "ollama", "", None, "x");
        let c = Call {
            id: "1".into(),
            name: "run".into(),
            args: json!({}),
        };
        let mut m = vec![];
        p.push_results(&mut m, &[(c, "out".into(), false)]);
        assert_eq!(
            m[0],
            json!({"role": "tool", "tool_name": "run", "content": "out"})
        );
    }

    #[test]
    fn unknown_provider_is_an_error() {
        assert!(Prov::parse(Some("nope:x"))
            .unwrap_err()
            .contains("unknown provider"));
    }

    #[test]
    fn keys_go_only_over_https_or_to_this_machine() {
        for (given, want) in [
            ("api.example.com/v1", "https://api.example.com/v1"),
            ("zeus:11434", "https://zeus:11434"),
            ("localhost:8080/v1", "http://localhost:8080/v1"),
            ("127.0.0.1:11434", "http://127.0.0.1:11434"),
            ("[::1]:8080", "http://[::1]:8080"),
            ("0.0.0.0:11434", "http://0.0.0.0:11434"),
            ("http://zeus:11434", "http://zeus:11434"),
            ("https://x", "https://x"),
            ("", ""),
        ] {
            assert_eq!(with_scheme(given), want, "{given}");
        }
        assert_eq!(url_host("https://u:p@h.example:8443/v1?x"), "h.example");
        assert_eq!(url_host("http://[::1]:80/x"), "::1");
        assert_eq!(url_host("h"), "h");
        for ok in [
            "https://api.example.com/v1",
            "http://localhost:11434",
            "HTTP://127.0.0.1/x",
            "http://[::1]:8080",
        ] {
            assert!(key_safe(ok).is_ok(), "{ok}");
        }
        if std::env::var_os("PACWIZ_ALLOW_HTTP").is_none() {
            for bad in [
                "http://api.example.com/v1",
                "HTTP://zeus:11434",
                "http://localhost.evil.com/",
            ] {
                let e = key_safe(bad).unwrap_err();
                assert!(e.starts_with("not sending the API key to "), "{e}");
            }
            // the request is refused before anything is sent
            let hdr = vec![("Authorization".to_string(), "Bearer k".to_string())];
            assert!(post("http://192.0.2.1:9/v1", &hdr, &json!({}))
                .unwrap_err()
                .contains("plain http"));
        }
    }
}
