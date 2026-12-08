// Package jarwiz is the Go client for the jarwiz program. It starts `jarwiz serve` and talks
// to it over MCP (JSON-RPC on stdin/stdout). No cgo, no dependencies outside the standard library.
package jarwiz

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

// Result is the text a tool returned and whether it reported an error.
type Result struct {
	Text    string
	IsError bool
}

// Client is one running `jarwiz serve` with its own lab.
type Client struct {
	cmd *exec.Cmd
	in  io.WriteCloser
	out *bufio.Reader
	id  int
	mu  sync.Mutex
}

// Bin returns the jarwiz program to run: $JARWIZ_CORE, else "jarwiz" on PATH.
func Bin() string {
	if b := os.Getenv("JARWIZ_CORE"); b != "" {
		return b
	}
	return "jarwiz"
}

// Start runs `jarwiz serve` and completes the MCP handshake.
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
		return nil, fmt.Errorf("jarwiz closed: %w", err)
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

// Tools lists the tool names the server offers.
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

// Call runs one tool with JSON-able arguments.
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

// Run executes R code in a new R process inside the lab.
func (c *Client) Run(code string) (Result, error) { return c.Call("run", map[string]any{"code": code}) }

// Find searches for packages on a topic.
func (c *Client) Find(query string) (Result, error) {
	return c.Call("find", map[string]any{"query": query})
}

// Help reads a package's documentation; topic "" gives the overview.
func (c *Client) Help(pkg, topic string) (Result, error) {
	return c.Call("help", map[string]any{"pkg": pkg, "topic": topic})
}

// Install adds packages ("pkg" or "user/pkg") to the lab library (needs allowInstall).
func (c *Client) Install(pkgs ...string) (Result, error) {
	return c.Call("install", map[string]any{"pkgs": pkgs})
}

// Close stops the server.
func (c *Client) Close() error {
	c.in.Close()
	return c.cmd.Wait()
}

// Answer is what `jarwiz que --json` returns.
type Answer struct {
	Answer    string   `json:"answer"`
	Model     string   `json:"model"`
	Lab       string   `json:"lab"`
	Steps     int      `json:"steps"`
	TokensIn  int      `json:"tokens_in"`
	TokensOut int      `json:"tokens_out"`
	CostUSD   *float64 `json:"cost_usd"`
	Secs      float64  `json:"secs"`
}

// Que asks a model a question; model "" lets jarwiz choose.
func Que(question, model string, allowInstall bool) (Answer, error) {
	args := []string{"que", "--json", "-q"}
	if model != "" {
		args = append(args, "-m", model)
	}
	if allowInstall {
		args = append(args, "--allow-install")
	}
	cmd := exec.Command(Bin(), append(args, question)...)
	cmd.Stderr = os.Stderr
	b, err := cmd.Output()
	if err != nil {
		return Answer{}, fmt.Errorf("jarwiz que: %w", err)
	}
	var a Answer
	return a, json.Unmarshal(b, &a)
}
