// Conformance checks shared by every client. Run: node --test --experimental-strip-types pacwiz.test.ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { chmodSync, mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, join } from "node:path";
import { Pacwiz, aye, bin } from "./pacwiz.ts";

process.env.PACWIZ_HOME = mkdtempSync(join(tmpdir(), "jz-"));

test("a pacwiz in the current folder or a relative PATH entry is never the one started", () => {
  const t = mkdtempSync(join(tmpdir(), "jz-"));
  // the client names it pacwiz.exe; Windows finds the file under either spelling
  const name = process.platform === "win32" ? "pacwiz.exe" : "pacwiz";
  for (const d of ["here", "there"]) {
    mkdirSync(join(t, d));
    writeFileSync(join(t, d, name), "#!/bin/sh\n");
    chmodSync(join(t, d, name), 0o755);
  }
  const saved = { cwd: process.cwd(), path: process.env.PATH, core: process.env.PACWIZ_CORE, ext: process.env.PATHEXT };
  process.chdir(join(t, "here"));
  delete process.env.PACWIZ_CORE;
  process.env.PATHEXT = ".EXE";
  try {
    process.env.PATH = ["", ".", "here", join(t, "there")].join(delimiter);
    assert.equal(bin(), join(t, "there", name));
    process.env.PATH = ".";
    assert.throws(bin, /not on PATH/);
  } finally {
    process.chdir(saved.cwd);
    process.env.PATH = saved.path;
    if (saved.core === undefined) delete process.env.PACWIZ_CORE; else process.env.PACWIZ_CORE = saved.core;
    if (saved.ext === undefined) delete process.env.PATHEXT; else process.env.PATHEXT = saved.ext;
  }
});

test("conformance", async () => {
  const j = await Pacwiz.start();
  assert.deepEqual(await j.tools(), ["find", "help", "run", "names", "db", "licenses", "vulns", "skill", "updates", "repos", "remember", "permission"]);
  assert.deepEqual(await j.run("cat(6 * 7)"), { text: "42", isError: false });
  const e = await j.run("stop('boom')");
  assert.ok(e.isError && e.text.includes("boom"));
  assert.ok((await j.install("x")).isError);
  assert.equal((await j.run("cat('é ✓ \"q\" \\\\ \\n')")).text, 'é ✓ "q" \\');
  await j.close();
});

test("aye with the mock model", async () => {
  const f = join(mkdtempSync(join(tmpdir(), "jz-")), "mock.json");
  writeFileSync(f, '[{"calls":[{"name":"run","args":{"code":"cat(1)"}}]},{"text":"done"}]');
  process.env.PACWIZ_MOCK = f;
  const a = await aye("x", "mock");
  assert.equal(a.answer, "done");
  assert.equal(a.steps, 2);
});
