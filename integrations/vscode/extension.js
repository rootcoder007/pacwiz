// pacwiz for VS Code: offers `pacwiz serve` as an MCP server, so Copilot's agent mode (and any
// agent that uses VS Code's MCP servers) has pacwiz's tools.
const vscode = require("vscode");

function command() {
  const p = vscode.workspace.getConfiguration("pacwiz").get("path");
  return typeof p === "string" && p.trim() ? p.trim() : "pacwiz";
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
      provideMcpServerDefinitions: async () => [
        new vscode.McpStdioServerDefinition("pacwiz", command(), ["serve"], {}, "0.1.0"),
      ],
    }),
  );
}

function deactivate() {}

module.exports = { activate, deactivate, command };
