// The extension against a stand-in for VS Code's API: one stdio server, `pacwiz serve`, the
// command from the setting or PATH, and a change of the setting announced.
const assert = require("node:assert");
const Module = require("node:module");
let setting = "";
let fired = 0;
let provider;
const vscode = {
  EventEmitter: class { constructor() { this.event = () => {}; } fire() { fired++; } dispose() {} },
  workspace: {
    getConfiguration: () => ({ get: () => setting }),
    onDidChangeConfiguration: (f) => { vscode._cfg = f; return { dispose() {} }; },
  },
  lm: { registerMcpServerDefinitionProvider: (id, p) => { assert.equal(id, "pacwiz"); provider = p; return { dispose() {} }; } },
  McpStdioServerDefinition: class { constructor(label, command, args, env, version) { Object.assign(this, { label, command, args, env, version }); } },
};
const load = Module._load;
Module._load = (req, ...rest) => (req === "vscode" ? vscode : load(req, ...rest));
const ext = require("./extension.js");
const subs = [];
ext.activate({ subscriptions: subs });
(async () => {
  let [d] = await provider.provideMcpServerDefinitions();
  assert.deepEqual([d.label, d.command, d.args], ["pacwiz", "pacwiz", ["serve"]]);
  setting = "  /opt/pacwiz/bin/pacwiz ";
  [d] = await provider.provideMcpServerDefinitions();
  assert.equal(d.command, "/opt/pacwiz/bin/pacwiz");
  vscode._cfg({ affectsConfiguration: (k) => k === "pacwiz.path" });
  vscode._cfg({ affectsConfiguration: () => false });
  assert.equal(fired, 1);
  const pkg = require("./package.json");
  assert.equal(pkg.contributes.mcpServerDefinitionProviders[0].id, "pacwiz");
  console.log("vscode extension: ok");
})().catch((e) => { console.error(e); process.exit(1); });
