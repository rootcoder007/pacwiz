package pacwiz

import (
	"bufio"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"os"
	"os/exec"
	"sync"
)

// Result is what a tool returned.
type Result struct {
	// Text is the tool's output: for [Client.Run], what the R code printed, then its
	// messages, warnings and errors.
	Text string
	// IsError is true when the tool reported a failure, such as an R error or an install
	// that was not allowed.
	IsError bool
}

// Client is a running `pacwiz serve`, with a lab of its own. Every call runs in that lab, so
// packages added with [Client.Install] are there for later [Client.Run] calls. A Client is
// safe for use by several goroutines; calls are serialised. Close it when done.
type Client struct {
	cmd *exec.Cmd
	in  io.WriteCloser
	out *bufio.Reader
	id  int
	mu  sync.Mutex
}

// Bin returns the pacwiz program the client starts: the environment variable PACWIZ_CORE when
// it is set, else "pacwiz", found on PATH. exec refuses a pacwiz found in the current folder or
// through a relative PATH entry (exec.ErrDot, Go 1.19+), so a pacwiz.exe left in the folder
// this runs from is never started on Windows.
func Bin() string {
	if b := os.Getenv("PACWIZ_CORE"); b != "" {
		return b
	}
	return "pacwiz"
}

// Start runs `pacwiz serve` and completes the MCP handshake. With allowInstall,
// [Client.Install] may add packages to the lab's own library; your own libraries are never
// changed. It fails when the program cannot be started; see [Bin].
func Start(allowInstall bool) (*Client, error) {
	args := []string{"serve"}
	if allowInstall {
		args = append(args, "--allow-install")
	}
	cmd := exec.Command(Bin(), args...)
	cmd.Stderr = os.Stderr
	in, err := cmd.StdinPipe()
	if err != nil {
		return nil, err
	}
	out, err := cmd.StdoutPipe()
	if err != nil {
		return nil, err
	}
	if err := cmd.Start(); err != nil {
		return nil, fmt.Errorf("cannot start %s: %w", Bin(), err)
	}
	c := &Client{cmd: cmd, in: in, out: bufio.NewReaderSize(out, 1<<20)}
	if _, err := c.rpc("initialize", map[string]any{"protocolVersion": "2025-06-18"}); err != nil {
		c.Close()
		return nil, err
	}
	return c, nil
}

func (c *Client) rpc(method string, params any) (json.RawMessage, error) {
	c.mu.Lock()
	defer c.mu.Unlock()
	c.id++
	b, _ := json.Marshal(map[string]any{"jsonrpc": "2.0", "id": c.id, "method": method, "params": params})
	if _, err := c.in.Write(append(b, '\n')); err != nil {
		return nil, err
	}
	line, err := c.out.ReadBytes('\n')
	if err != nil {
		return nil, fmt.Errorf("pacwiz closed: %w", err)
	}
	var r struct {
		Result json.RawMessage `json:"result"`
		Error  *struct {
			Message string `json:"message"`
		} `json:"error"`
	}
	if err := json.Unmarshal(line, &r); err != nil {
		return nil, err
	}
	if r.Error != nil {
		return nil, errors.New(r.Error.Message)
	}
	return r.Result, nil
}

// Tools returns the names of the tools this pacwiz offers, such as "run", "find" and "help".
func (c *Client) Tools() ([]string, error) {
	raw, err := c.rpc("tools/list", map[string]any{})
	if err != nil {
		return nil, err
	}
	var r struct {
		Tools []struct{ Name string } `json:"tools"`
	}
	if err := json.Unmarshal(raw, &r); err != nil {
		return nil, err
	}
	names := make([]string, len(r.Tools))
	for i, t := range r.Tools {
		names[i] = t.Name
	}
	return names, nil
}

// Call calls any tool by name, with the arguments its schema gives. It returns an error when
// pacwiz refuses the call (an unknown tool, for one) or has closed; a failure inside the tool
// comes back as a Result with IsError set.
func (c *Client) Call(tool string, args map[string]any) (Result, error) {
	raw, err := c.rpc("tools/call", map[string]any{"name": tool, "arguments": args})
	if err != nil {
		return Result{}, err
	}
	var r struct {
		Content []struct{ Text string } `json:"content"`
		IsError bool                    `json:"isError"`
	}
	if err := json.Unmarshal(raw, &r); err != nil {
		return Result{}, err
	}
	res := Result{IsError: r.IsError}
	if len(r.Content) > 0 {
		res.Text = r.Content[0].Text
	}
	return res, nil
}

// Run runs R code in a new R process inside the lab (--vanilla, the lab's library first). An
// R error is not a Go error: it comes back with IsError set.
func (c *Client) Run(code string) (Result, error) { return c.Call("run", map[string]any{"code": code}) }

// Find searches CRAN, r-universe and GitHub for R packages, such as
// "negative binomial mixed model".
func (c *Client) Find(query string) (Result, error) {
	return c.Call("find", map[string]any{"query": query})
}

// Help reads a package's help: one topic, such as a function name, or with topic "" the
// package's index.
func (c *Client) Help(pkg, topic string) (Result, error) {
	return c.Call("help", map[string]any{"pkg": pkg, "topic": topic})
}

// Install installs packages into the lab's own library: "pkg" (CRAN), "user/pkg"
// (r-universe) or "github:owner/repo". Without allowInstall at [Start] it is refused, with
// IsError set.
func (c *Client) Install(pkgs ...string) (Result, error) {
	return c.Call("install", map[string]any{"pkgs": pkgs})
}

// Close stops the pacwiz process and waits for it to exit. The lab is kept.
func (c *Client) Close() error {
	c.in.Close()
	return c.cmd.Wait()
}

// Answer is a model's answer, from [Aye].
type Answer struct {
	Answer    string   `json:"answer"`     // the answer, in plain words
	Model     string   `json:"model"`      // the model that answered, as provider:model
	Lab       string   `json:"lab"`        // the lab that keeps every step; `pacwiz replay LAB` runs it again
	Steps     int      `json:"steps"`      // model turns taken
	TokensIn  int      `json:"tokens_in"`  // tokens sent to the model, over all turns
	TokensOut int      `json:"tokens_out"` // tokens the model wrote
	CostUSD   *float64 `json:"cost_usd"`   // the cost, when the provider reports it; else nil
	Secs      float64  `json:"secs"`       // seconds from start to answer
}

// Aye asks a model a research question; it answers by running code. It runs
// `pacwiz aye --json`: the model writes and runs code in a new lab, in the operating system's
// sandbox, and every step is kept there.
//
// model is provider:model, such as "ollama:qwen3.5:4b", "anthropic", "openai:gpt-5",
// "gemini", "deepseek", "openrouter" or "claude". With "" pacwiz uses its model setting, else
// the first API key in the environment, Claude Code, then a local Ollama model. allowInstall
// lets the model install packages into the lab's own library.
func Aye(question, model string, allowInstall bool) (Answer, error) {
	args := []string{"aye", "--json", "-q"}
	if model != "" {
		args = append(args, "-m", model)
	}
	if allowInstall {
		args = append(args, "--allow-install")
	}
	// "--": a question that starts with "-" is the question, not an option
	cmd := exec.Command(Bin(), append(args, "--", question)...)
	cmd.Stderr = os.Stderr
	b, err := cmd.Output()
	if err != nil {
		return Answer{}, fmt.Errorf("pacwiz aye: %w", err)
	}
	var a Answer
	return a, json.Unmarshal(b, &a)
}
