//! Rust client for the pacwiz program: starts `pacwiz serve` and talks MCP (JSON-RPC lines on
//! stdin/stdout). The program is found through `PACWIZ_CORE`, else `pacwiz` on `PATH`.
//!
//! ```no_run
//! let mut j = pacwiz::Client::start(false)?;
//! println!("{}", j.run("summary(lm(mpg ~ wt, mtcars))")?.text);
//! # Ok::<(), std::io::Error>(())
//! ```
#![forbid(unsafe_code)]

use serde_json::{json, Value};
use std::io::{self, BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

/// The pacwiz program to run.
pub fn bin() -> String {
    std::env::var("PACWIZ_CORE")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "pacwiz".into())
}

/// Text a tool returned and whether it reported an error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolResult {
    pub text: String,
    pub is_error: bool,
}

fn other<E: std::fmt::Display>(e: E) -> io::Error {
    io::Error::other(e.to_string())
}

/// One running `pacwiz serve` with its own lab. Stops it when dropped.
pub struct Client {
    child: Child,
    stdin: Option<ChildStdin>,
    stdout: BufReader<ChildStdout>,
    id: u64,
}

impl Client {
    /// Start `pacwiz serve` and complete the MCP handshake.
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

    /// Names of the tools the server offers.
    pub fn tools(&mut self) -> io::Result<Vec<String>> {
        let r = self.rpc("tools/list", json!({}))?;
        Ok(r["tools"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|t| t["name"].as_str().map(String::from))
            .collect())
    }

    /// Run one tool with JSON arguments.
    pub fn call(&mut self, tool: &str, args: Value) -> io::Result<ToolResult> {
        let r = self.rpc("tools/call", json!({"name": tool, "arguments": args}))?;
        Ok(ToolResult {
            text: r["content"][0]["text"].as_str().unwrap_or("").to_string(),
            is_error: r["isError"].as_bool().unwrap_or(false),
        })
    }

    /// Run R code in a new R process inside the lab.
    pub fn run(&mut self, code: &str) -> io::Result<ToolResult> {
        self.call("run", json!({"code": code}))
    }

    pub fn find(&mut self, query: &str) -> io::Result<ToolResult> {
        self.call("find", json!({"query": query}))
    }

    pub fn help(&mut self, pkg: &str, topic: &str) -> io::Result<ToolResult> {
        self.call("help", json!({"pkg": pkg, "topic": topic}))
    }

    /// Add packages ("pkg", "user/pkg", "github:owner/repo") to the lab; needs `allow_install`.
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

/// Ask a model a question (`model` None lets pacwiz choose). Returns the JSON answer object.
pub fn que(question: &str, model: Option<&str>, allow_install: bool) -> io::Result<Value> {
    let mut cmd = Command::new(bin());
    cmd.args(["que", "--json", "-q"]);
    if let Some(m) = model {
        cmd.args(["-m", m]);
    }
    if allow_install {
        cmd.arg("--allow-install");
    }
    let out = cmd.arg(question).stderr(Stdio::inherit()).output()?;
    if !out.status.success() {
        return Err(other("pacwiz que failed"));
    }
    serde_json::from_slice(&out.stdout).map_err(other)
}
