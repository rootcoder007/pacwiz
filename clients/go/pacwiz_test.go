package pacwiz

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// Conformance: the same checks every client runs (see clients/README.md).
func TestConformance(t *testing.T) {
	t.Setenv("PACWIZ_HOME", t.TempDir())
	c, err := Start(false)
	if err != nil {
		t.Skip("pacwiz not available:", err)
	}
	defer c.Close()
	tools, err := c.Tools()
	if err != nil || strings.Join(tools, ",") != "find,help,run,names,db,licenses,vulns,skill,updates,repos,remember,permission" {
		t.Fatalf("tools = %v, %v", tools, err)
	}
	r, err := c.Run("cat(6 * 7)")
	if err != nil || r.IsError || r.Text != "42" {
		t.Fatalf("run = %+v, %v", r, err)
	}
	r, _ = c.Run("stop('boom')")
	if !r.IsError || !strings.Contains(r.Text, "boom") {
		t.Fatalf("error run = %+v", r)
	}
	r, _ = c.Install("x")
	if !r.IsError {
		t.Fatal("install must be refused without allowInstall")
	}
	r, _ = c.Run("cat('é ✓ \"q\" \\\\ \\n')")
	if r.Text != "é ✓ \"q\" \\" {
		t.Fatalf("unicode/escapes = %q", r.Text)
	}
}

func TestQueMock(t *testing.T) {
	t.Setenv("PACWIZ_HOME", t.TempDir())
	f := filepath.Join(t.TempDir(), "mock.json")
	os.WriteFile(f, []byte(`[{"calls":[{"name":"run","args":{"code":"cat(1)"}}]},{"text":"done"}]`), 0o644)
	t.Setenv("PACWIZ_MOCK", f)
	a, err := Aye("x", "mock", false)
	if err != nil {
		t.Skip("pacwiz not available:", err)
	}
	if a.Answer != "done" || a.Steps != 2 {
		t.Fatalf("aye = %+v", a)
	}
}
