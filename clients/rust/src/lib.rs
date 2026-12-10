//! Rust client for pacwiz, an AI package manager and research agent.
//!
//! It starts the pacwiz program (`pacwiz serve`) and talks to it over MCP, JSON-RPC lines on
//! stdin and stdout, so a Rust program can run R code in a lab and ask a model research
//! questions.
//!
//! # The program
//!
//! The client needs the pacwiz program: install it with the script in the project's README,
//! or set `PACWIZ_CORE` to its path (see [`bin`]).
//!
//! # Running code
//!
//! [`Client::start`] gives a client with a lab of its own:
//!
//! ```no_run
//! let mut c = pacwiz::Client::start(false)?;
//! let r = c.run("fit <- lm(mpg ~ wt, data = mtcars)\nprint(round(coef(fit), 3))")?;
//! println!("{}", r.text);
//! assert!(c.run("stop('no')")?.is_error); // an R error is reported, not an Err
//! # Ok::<(), std::io::Error>(())
//! ```
//!
//! With installs allowed, packages go into the lab's own library, never yours:
//!
//! ```no_run
//! let mut c = pacwiz::Client::start(true)?;
//! println!("{}", c.find("negative binomial mixed model")?.text);
//! c.install(&["glmmTMB"])?;
//! println!("{}", c.run("packageVersion('glmmTMB')")?.text);
//! # Ok::<(), std::io::Error>(())
//! ```
//!
//! # Asking a model
//!
//! [`aye`] asks a research question. The model writes and runs the code in the operating
//! system's sandbox, and every step is kept:
//!
//! ```no_run
//! let a = pacwiz::aye("Do lm() and glm() agree on mpg ~ wt?", None, false)?;
//! println!("{}", a["answer"]);
//! # Ok::<(), std::io::Error>(())
//! ```
//!
//! Models: Ollama on this or another machine (`OLLAMA_HOST`), Ollama Cloud, Anthropic,
//! OpenAI, Google Gemini, DeepSeek, OpenRouter, any OpenAI-compatible server, or Claude Code.
//! `pacwiz setup` in a terminal sets a model and keys once.
//!
//! # Environment
//!
//! - `PACWIZ_CORE`: the pacwiz program; else `pacwiz` on `PATH`.
//! - `PACWIZ_HOME`: where labs and settings are kept.
//! - `PACWIZ_MODEL`: the model, as in [`aye`].
#![forbid(unsafe_code)]
#![deny(missing_docs)]

use serde_json::{json, Value};
use std::io::{self, BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

/// The pacwiz program this client starts: the environment variable `PACWIZ_CORE` when it is
/// set, else `"pacwiz"`, found on `PATH`.
pub fn bin() -> String {
    std::env::var("PACWIZ_CORE")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "pacwiz".into())
}

/// What a tool returned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolResult {
    /// The tool's output: for [`Client::run`], what the R code printed, then its messages,
    /// warnings and errors.
    pub text: String,
    /// True when the tool reported a failure, such as an R error or a refused install.
    pub is_error: bool,
}

fn other<E: std::fmt::Display>(e: E) -> io::Error {
    io::Error::other(e.to_string())
}

/// A running `pacwiz serve`, with a lab of its own.
///
/// Every call runs in that lab, so packages added with [`Client::install`] are there for later
/// [`Client::run`] calls. The process stops when the client is dropped; the lab is kept.
pub struct Client {
    child: Child,
    stdin: Option<ChildStdin>,
    stdout: BufReader<ChildStdout>,
    id: u64,
}

impl Client {
    /// Start `pacwiz serve` and complete the MCP handshake.
    ///
    /// With `allow_install`, [`Client::install`] may add packages to the lab's own library;
    /// your own libraries are never changed.
    ///
    /// # Errors
    ///
    /// When the program cannot be started (see [`bin`]) or closes during the handshake.
    pub fn start(allow_install: bool) -> io::Result<Client> {
        let mut cmd = Command::new(bin());
        cmd.arg("serve");
        if allow_install {
            cmd.arg("--allow-install");
        }
        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|e| io::Error::new(e.kind(), format!("cannot start {}: {e}", bin())))?;
        let stdin = child.stdin.take();
        let stdout = BufReader::new(child.stdout.take().ok_or_else(|| other("no stdout"))?);
        let mut c = Client {
            child,
            stdin,
            stdout,
            id: 0,
        };
        c.rpc("initialize", json!({"protocolVersion": "2025-06-18"}))?;
        Ok(c)
    }

    fn rpc(&mut self, method: &str, params: Value) -> io::Result<Value> {
        self.id += 1;
        let req = json!({"jsonrpc": "2.0", "id": self.id, "method": method, "params": params});
        let w = self.stdin.as_mut().ok_or_else(|| other("closed"))?;
        writeln!(w, "{req}")?;
        w.flush()?;
        let mut line = String::new();
        if self.stdout.read_line(&mut line)? == 0 {
            return Err(other("pacwiz closed"));
        }
        let mut r: Value = serde_json::from_str(&line).map_err(other)?;
        if let Some(e) = r.get("error").filter(|e| !e.is_null()) {
            return Err(other(e["message"].as_str().unwrap_or("error")));
        }
        Ok(r["result"].take())
    }

    /// The names of the tools this pacwiz offers, such as `run`, `find` and `help`.
    ///
    /// # Errors
    ///
    /// When pacwiz has closed.
    pub fn tools(&mut self) -> io::Result<Vec<String>> {
        let r = self.rpc("tools/list", json!({}))?;
        Ok(r["tools"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|t| t["name"].as_str().map(String::from))
            .collect())
    }

    /// Call any tool by name, with the arguments its schema gives.
    ///
    /// A failure inside the tool is not an `Err`: it comes back with `is_error` set.
    ///
    /// # Errors
    ///
    /// When pacwiz refuses the call (an unknown tool, for one) or has closed.
    pub fn call(&mut self, tool: &str, args: Value) -> io::Result<ToolResult> {
        let r = self.rpc("tools/call", json!({"name": tool, "arguments": args}))?;
        Ok(ToolResult {
            text: r["content"][0]["text"].as_str().unwrap_or("").to_string(),
            is_error: r["isError"].as_bool().unwrap_or(false),
        })
    }

    /// Run R code in a new R process inside the lab (`--vanilla`, the lab's library first).
    /// An R error comes back with `is_error` set.
    ///
    /// # Errors
    ///
    /// When pacwiz has closed.
    pub fn run(&mut self, code: &str) -> io::Result<ToolResult> {
        self.call("run", json!({"code": code}))
    }

    /// Search CRAN, r-universe and GitHub for R packages, such as
    /// `"negative binomial mixed model"`.
    ///
    /// # Errors
    ///
    /// When pacwiz has closed.
    pub fn find(&mut self, query: &str) -> io::Result<ToolResult> {
        self.call("find", json!({"query": query}))
    }

    /// Read a package's help: one topic, such as a function name, or with `""` the package's
    /// index.
    ///
    /// # Errors
    ///
    /// When pacwiz has closed.
    pub fn help(&mut self, pkg: &str, topic: &str) -> io::Result<ToolResult> {
        self.call("help", json!({"pkg": pkg, "topic": topic}))
    }

    /// Install packages into the lab's own library: `"pkg"` (CRAN), `"user/pkg"` (r-universe)
    /// or `"github:owner/repo"`. Refused, with `is_error` set, unless the client was started
    /// with `allow_install`.
    ///
    /// # Errors
    ///
    /// When pacwiz has closed.
    pub fn install(&mut self, pkgs: &[&str]) -> io::Result<ToolResult> {
        self.call("install", json!({"pkgs": pkgs}))
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        drop(self.stdin.take()); // EOF ends the server
        let _ = self.child.wait();
    }
}

/// Ask a model a research question; it answers by running code.
///
/// Runs `pacwiz aye --json`: the model writes and runs code in a new lab, in the operating
/// system's sandbox, and every step is kept there. `model` is `provider:model`, such as
/// `"ollama:qwen3.5:4b"`, `"anthropic"`, `"openai:gpt-5"`, `"gemini"`, `"deepseek"`,
/// `"openrouter"` or `"claude"`; `None` lets pacwiz choose (its model setting, else the first
/// API key in the environment, Claude Code, then a local Ollama model). `allow_install` lets
/// the model install packages into the lab's own library.
///
/// Returns the answer object: `answer`, `model`, `lab`, `steps`, `tokens_in`, `tokens_out`,
/// `cost_usd` and `secs`.
///
/// # Errors
///
/// When pacwiz fails, for example with no model available, or prints something that is not
/// JSON.
pub fn aye(question: &str, model: Option<&str>, allow_install: bool) -> io::Result<Value> {
    let mut cmd = Command::new(bin());
    cmd.args(["aye", "--json", "-q"]);
    if let Some(m) = model {
        cmd.args(["-m", m]);
    }
    if allow_install {
        cmd.arg("--allow-install");
    }
    // "--": a question that starts with "-" is the question, not an option
    cmd.args(["--", question]);
    let out = cmd.stderr(Stdio::inherit()).output()?;
    if !out.status.success() {
        return Err(other("pacwiz aye failed"));
    }
    serde_json::from_slice(&out.stdout).map_err(other)
}
