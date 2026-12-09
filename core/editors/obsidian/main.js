// pacwiz for Obsidian: ask about a note or a selection, run a code block in a sandboxed lab, and
// keep the answer in the note. Installed by `pacwiz editor install obsidian VAULT`. Desktop only:
// it starts the pacwiz program.
"use strict";
const { Plugin, Notice, Modal, Setting, PluginSettingTab, MarkdownView, FileSystemAdapter } = require("obsidian");
const { execFile } = require("child_process");

const DEFAULTS = { cmd: "pacwiz", model: "" };

// the pacwiz arguments for a question (exported for the test)
function askArgs(question, context, model) {
  let q = question;
  if (context) q += "\n\n---\n" + context;
  const a = ["aye", "--json", "-q"];
  if (model) a.push("-m", model);
  a.push(q);
  return a;
}

// an answer as an Obsidian callout, quoted line by line
function callout(question, j) {
  const head = `> [!note]- pacwiz: ${question.split("\n")[0].slice(0, 80)}`;
  const body = String(j.answer || "").split("\n").map((l) => "> " + l).join("\n");
  const foot = `> \n> *lab ${j.lab || "?"} · ${j.model || "?"} · ${j.steps || 0} steps · ${(j.secs || 0).toFixed(1)} s*`;
  return `\n${head}\n${body}\n${foot}\n`;
}

// the fenced code block around the cursor line: {lang, code} or null
function blockAt(lines, at) {
  let s = at;
  while (s >= 0 && !/^```/.test(lines[s])) s--;
  if (s < 0) return null;
  let e = s + 1;
  while (e < lines.length && !/^```/.test(lines[e])) e++;
  if (e >= lines.length || at > e) return null;
  const lang = lines[s].slice(3).trim().toLowerCase() || "r";
  return { lang, code: lines.slice(s + 1, e).join("\n"), end: e };
}

const LANGS = { r: "r", python: "python", py: "python", js: "node", javascript: "node", ts: "typescript",
  typescript: "typescript", rust: "rust", go: "go", ruby: "ruby", java: "java" };

class Ask extends Modal {
  constructor(app, done) { super(app); this.done = done; }
  onOpen() {
    this.titleEl.setText("Ask pacwiz");
    const t = this.contentEl.createEl("textarea", { attr: { rows: 4, style: "width:100%" } });
    t.focus();
    new Setting(this.contentEl).addButton((b) => b.setButtonText("Ask").setCta().onClick(() => {
      this.close();
      if (t.value.trim()) this.done(t.value.trim());
    }));
  }
  onClose() { this.contentEl.empty(); }
}

module.exports = class PacwizPlugin extends Plugin {
  async onload() {
    this.settings = Object.assign({}, DEFAULTS, await this.loadData());
    this.addSettingTab(new Settings(this.app, this));
    this.addCommand({ id: "ask", name: "Ask about this note (or the selection)",
      editorCallback: (ed, view) => this.ask(ed, view) });
    this.addCommand({ id: "run-block", name: "Run the code block at the cursor in a sandboxed lab",
      editorCallback: (ed) => this.runBlock(ed) });
    this.addRibbonIcon("wand", "Ask pacwiz", () => {
      const v = this.app.workspace.getActiveViewOfType(MarkdownView);
      if (v) this.ask(v.editor, v);
    });
  }

  cwd() {
    const a = this.app.vault.adapter;
    return a instanceof FileSystemAdapter ? a.getBasePath() : undefined;
  }

  pacwiz(args) {
    return new Promise((ok, bad) => {
      execFile(this.settings.cmd, args, { cwd: this.cwd(), maxBuffer: 32 << 20, timeout: 30 * 60 * 1000 },
        (err, out, errOut) => (err && !out ? bad(new Error(errOut || err.message)) : ok(out)));
    });
  }

  ask(ed, view) {
    const sel = ed.getSelection();
    const context = sel || `Note "${view.file ? view.file.basename : ""}":\n\n${ed.getValue()}`;
    new Ask(this.app, async (q) => {
      const n = new Notice("pacwiz is working ...", 0);
      try {
        const j = JSON.parse(await this.pacwiz(askArgs(q, context, this.settings.model)));
        const at = sel ? ed.getCursor("to") : { line: ed.lastLine(), ch: ed.getLine(ed.lastLine()).length };
        ed.replaceRange(callout(q, j), at);
      } catch (e) {
        new Notice("pacwiz: " + e.message, 10000);
      } finally {
        n.hide();
      }
    }).open();
  }

  async runBlock(ed) {
    const lines = ed.getValue().split("\n");
    const b = blockAt(lines, ed.getCursor().line);
    if (!b) return new Notice("pacwiz: put the cursor inside a fenced code block");
    const lang = LANGS[b.lang] || "r";
    try {
      const j = JSON.parse(await this.pacwiz(["call", "run", JSON.stringify({ lang, code: b.code })]));
      const out = "\n```text\n" + String(j.text || "").trimEnd() + "\n```\n";
      ed.replaceRange(out, { line: b.end, ch: lines[b.end].length });
    } catch (e) {
      new Notice("pacwiz: " + e.message, 10000);
    }
  }
};

class Settings extends PluginSettingTab {
  constructor(app, plugin) { super(app, plugin); this.plugin = plugin; }
  display() {
    const el = this.containerEl;
    el.empty();
    new Setting(el).setName("pacwiz program").setDesc("the command, or its full path")
      .addText((t) => t.setValue(this.plugin.settings.cmd).onChange(async (v) => {
        this.plugin.settings.cmd = v || "pacwiz"; await this.plugin.saveData(this.plugin.settings);
      }));
    new Setting(el).setName("Model").setDesc("e.g. ollama:qwen3.5:4b; empty uses pacwiz's own setting")
      .addText((t) => t.setValue(this.plugin.settings.model).onChange(async (v) => {
        this.plugin.settings.model = v.trim(); await this.plugin.saveData(this.plugin.settings);
      }));
  }
}

module.exports.askArgs = askArgs;
module.exports.callout = callout;
module.exports.blockAt = blockAt;
