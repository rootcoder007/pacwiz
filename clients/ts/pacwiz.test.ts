// Conformance checks shared by every client. Run: node --test --experimental-strip-types pacwiz.test.ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { Pacwiz, aye } from "./pacwiz.ts";

process.env.PACWIZ_HOME = mkdtempSync(join(tmpdir(), "jz-"));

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
