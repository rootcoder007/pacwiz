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
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
(async () => {
  // the bare name: an absolute, executable pacwiz on PATH, never one in the workspace or a
  // relative entry
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "pwvs-"));
  const [ws, bin, noexec] = ["ws", "bin", "noexec"].map((n) => path.join(tmp, n));
  for (const d of [ws, bin, noexec]) {
    fs.mkdirSync(d);
    fs.writeFileSync(path.join(d, "pacwiz"), "#!/bin/sh\n", { mode: d === noexec ? 0o644 : 0o755 });
  }
  vscode.workspace.workspaceFolders = [{ uri: { fsPath: ws } }];
  const old = process.env.PATH;
  process.env.PATH = ["", ".", "ws", ws, noexec, bin].join(path.delimiter);
  let [d] = await provider.provideMcpServerDefinitions();
  assert.deepEqual([d.label, d.command, d.args], ["pacwiz", path.join(bin, "pacwiz"), ["serve"]]);
  process.env.PATH = [".", ws].join(path.delimiter);
  assert.deepEqual(await provider.provideMcpServerDefinitions(), [], "none found: no server");
  process.env.PATH = old;
  // Windows: only .exe and .com, never a .cmd first on PATH
  fs.writeFileSync(path.join(bin, "pacwiz.cmd"), "");
  fs.writeFileSync(path.join(noexec, "pacwiz.exe"), "");
  const w = ext.onPath({ PATH: [bin, noexec].join(path.delimiter) }, true);
  // elsewhere /tmp is not a Windows absolute path, so nothing is found
  assert.equal(w, process.platform === "win32" ? path.join(noexec, "pacwiz.exe") : null);
  fs.rmSync(tmp, { recursive: true });
  setting = "  /opt/pacwiz/bin/pacwiz ";
  [d] = await provider.provideMcpServerDefinitions();
  assert.equal(d.command, "/opt/pacwiz/bin/pacwiz");
  vscode._cfg({ affectsConfiguration: (k) => k === "pacwiz.path" });
  vscode._cfg({ affectsConfiguration: () => false });
  assert.equal(fired, 1);
  const pkg = require("./package.json");
  assert.equal(pkg.contributes.mcpServerDefinitionProviders[0].id, "pacwiz");
  // A workspace's settings must not pick the program that runs.
  assert.equal(pkg.contributes.configuration.properties["pacwiz.path"].scope, "machine");
  assert.deepEqual(pkg.capabilities.untrustedWorkspaces.restrictedConfigurations, ["pacwiz.path"]);
  console.log("vscode extension: ok");
})().catch((e) => { console.error(e); process.exit(1); });
