// node editors/obsidian/test.js: the parts of the plugin that do not need Obsidian
const Module = require("module");
const orig = Module._load;
Module._load = function (req, ...r) {
  if (req === "obsidian") return { Plugin: class {}, Modal: class {}, PluginSettingTab: class {}, Notice: class {}, Setting: class {}, MarkdownView: class {}, FileSystemAdapter: class {} };
  return orig.call(this, req, ...r);
};
const assert = require("assert");
const p = require("./main.js");
assert.deepStrictEqual(p.askArgs("why?", "", ""), ["aye", "--json", "-q", "why?"]);
assert.deepStrictEqual(p.askArgs("why?", "ctx", "ollama:x"), ["aye", "--json", "-q", "-m", "ollama:x", "why?\n\n---\nctx"]);
const c = p.callout("Q line\nmore", { answer: "a\nb", lab: "L", model: "m", steps: 2, secs: 1.25 });
assert.ok(c.includes("> [!note]- pacwiz: Q line\n> a\n> b\n"), c);
assert.ok(c.includes("lab L · m · 2 steps · 1.3 s"), c);
const lines = ["text", "```python", "print(1)", "x = 2", "```", "after"];
assert.deepStrictEqual(p.blockAt(lines, 2), { lang: "python", code: "print(1)\nx = 2", end: 4 });
assert.strictEqual(p.blockAt(lines, 0), null);
assert.strictEqual(p.blockAt(["```r", "1"], 1), null, "an unclosed block is not a block");
console.log("obsidian plugin: all passed");
