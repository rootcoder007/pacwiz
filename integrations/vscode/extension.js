// pacwiz for VS Code: offers `pacwiz serve` as an MCP server, so Copilot's agent mode (and any
// agent that uses VS Code's MCP servers) has pacwiz's tools.
const vscode = require("vscode");

const fs = require("node:fs");
const path = require("node:path");
// The bare name, found as a shell would but only in absolute PATH entries outside the open
// folders: a relative or empty entry is the folder VS Code runs in, and a workspace can carry a
// pacwiz of its own. On Windows only pacwiz.exe or .com: a .cmd or .bat runs through cmd.exe.
function onPath(env = process.env, win = process.platform === "win32") {
  const low = (s) => (win ? s.toLowerCase() : s);
  const folders = (vscode.workspace.workspaceFolders || []).map((f) => low(path.resolve(f.uri.fsPath)));
  const names = win ? ["pacwiz.exe", "pacwiz.com"] : ["pacwiz"];
  for (let d of (env.PATH || env.Path || "").split(path.delimiter)) {
    d = d.trim().replace(/^"(.*)"$/, "$1");
    if (!(win ? /^([A-Za-z]:[\\/]|\\\\)/.test(d) : path.isAbsolute(d))) continue;
    const full = low(path.resolve(d));
    if (folders.some((f) => full === f || full.startsWith(f.endsWith(path.sep) ? f : f + path.sep))) continue;
    for (const n of names) {
      const p = path.join(path.resolve(d), n);
      try {
        if (!fs.statSync(p).isFile()) continue;
        if (!win) fs.accessSync(p, fs.constants.X_OK);
        return p;
      } catch {
        // not there, or not executable: the next one
      }
    }
  }
  return null;
}
// The setting (machine scope: a workspace cannot set it), else pacwiz from PATH, else none.
function command() {
  const p = vscode.workspace.getConfiguration("pacwiz").get("path");
  return typeof p === "string" && p.trim() ? p.trim() : onPath();
}

function activate(context) {
  const changed = new vscode.EventEmitter();
  context.subscriptions.push(
    changed,
    vscode.workspace.onDidChangeConfiguration((e) => {
      if (e.affectsConfiguration("pacwiz.path")) changed.fire();
    }),
    vscode.lm.registerMcpServerDefinitionProvider("pacwiz", {
      onDidChangeMcpServerDefinitions: changed.event,
      provideMcpServerDefinitions: async () => {
        const c = command();
        return c ? [new vscode.McpStdioServerDefinition("pacwiz", c, ["serve"], {}, "0.1.0")] : [];
      },
    }),
  );
}

function deactivate() {}

module.exports = { activate, deactivate, command, onPath };
