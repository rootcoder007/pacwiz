/**
 * TypeScript client for the pacwiz program: it starts `pacwiz serve` and talks MCP over stdio.
 * Node 22.6+ runs this .ts file directly; any TypeScript build works too. No dependencies.
 *
 * @packageDocumentation
 */
import { spawn, execFile, type ChildProcessByStdio } from "node:child_process";
import type { Readable, Writable } from "node:stream";
import { createInterface, type Interface } from "node:readline";
import { accessSync, constants, statSync } from "node:fs";
import { delimiter, isAbsolute, join } from "node:path";

/** What a tool returned. */
export interface Result {
  /** The tool's output: for {@link Pacwiz.run}, what the R code printed, then its messages, warnings and errors. */
  text: string;
  /** True when the tool reported a failure, such as an R error or an install that was not allowed. */
  isError: boolean;
}

/** A model's answer, from {@link aye}. */
export interface Answer {
  /** The answer, in plain words. */
  answer: string;
  /** The model that answered, as `provider:model`. */
  model: string;
  /** The id of the lab that keeps every step (`pacwiz replay LAB` runs it again). */
  lab: string;
  /** How many model turns it took. */
  steps: number;
  /** Tokens sent to the model, over all turns. */
  tokens_in: number;
  /** Tokens the model wrote. */
  tokens_out: number;
  /** The cost in US dollars, when the provider reports it. */
  cost_usd: number | null;
  /** Seconds from start to answer. */
  secs: number;
}

/**
 * The pacwiz program this client starts: `PACWIZ_CORE`, else `pacwiz` in an absolute `PATH`
 * entry (never the current folder).
 *
 * @throws Error when neither is there.
 */
export function bin(): string {
  if (process.env.PACWIZ_CORE) return process.env.PACWIZ_CORE;
  // Only absolute entries: Windows looks in the current folder before PATH, so a bare "pacwiz"
  // would run a pacwiz.exe left in whatever folder this runs from (CWE-427).
  // On Windows only .exe and .com: a .cmd or .bat earlier on PATH would run through cmd.exe,
  // which reads the arguments as commands of its own.
  const exts = process.platform === "win32" ? [".exe", ".com"] : [""];
  for (const d of (process.env.PATH || "").split(delimiter)) {
    if (!isAbsolute(d)) continue;
    for (const e of exts) {
      const f = join(d, "pacwiz" + e);
      try {
        if (statSync(f).isFile()) {
          accessSync(f, constants.X_OK);
          return f;
        }
      } catch {
        // not here, or not a program: the next entry
      }
    }
  }
  throw new Error("pacwiz is not on PATH; install it or set PACWIZ_CORE");
}

/**
 * A running `pacwiz serve`, with a lab of its own.
 *
 * Every call runs in that lab, so packages added with {@link Pacwiz.install} are there for
 * later {@link Pacwiz.run} calls. Create one with {@link Pacwiz.start}, and {@link Pacwiz.close}
 * it when done.
 *
 * @example
 * ```ts
 * import { Pacwiz } from "pacwiz";
 * const p = await Pacwiz.start();
 * console.log((await p.run("print(6 * 7)")).text);   // [1] 42
 * await p.close();
 * ```
 */
export class Pacwiz {
  private proc: ChildProcessByStdio<Writable, Readable, null>;
  private lines: Interface;
  private id = 0;
  private waiting = new Map<number, (v: any) => void>();

  private constructor(allowInstall: boolean) {
    this.proc = spawn(bin(), ["serve", ...(allowInstall ? ["--allow-install"] : [])], { stdio: ["pipe", "pipe", "inherit"] });
    this.lines = createInterface({ input: this.proc.stdout });
    this.lines.on("line", (l) => {
      const r = JSON.parse(l);
      this.waiting.get(r.id)?.(r);
      this.waiting.delete(r.id);
    });
  }

  /**
   * Start `pacwiz serve` and complete the MCP handshake.
   *
   * @param allowInstall - Let {@link Pacwiz.install} add packages to the lab's own library.
   *   Your own libraries are never changed.
   * @throws Error when the program cannot be started; see {@link bin}.
   */
  static async start(allowInstall = false): Promise<Pacwiz> {
    const j = new Pacwiz(allowInstall);
    await new Promise<void>((ok, bad) => {
      j.proc.once("error", (e) => bad(new Error(`cannot start ${bin()}: ${e.message}`)));
      j.proc.once("spawn", () => ok());
    });
    await j.rpc("initialize", { protocolVersion: "2025-06-18" });
    return j;
  }

  private rpc(method: string, params: object): Promise<any> {
    const id = ++this.id;
    return new Promise((ok, bad) => {
      this.waiting.set(id, (r) => (r.error ? bad(new Error(r.error.message)) : ok(r.result)));
      this.proc.stdin.write(JSON.stringify({ jsonrpc: "2.0", id, method, params }) + "\n");
    });
  }

  /** The names of the tools this pacwiz offers, such as `run`, `find` and `help`. */
  async tools(): Promise<string[]> {
    return (await this.rpc("tools/list", {})).tools.map((t: { name: string }) => t.name);
  }

  /**
   * Call any tool by name.
   *
   * @param tool - A name from {@link Pacwiz.tools}.
   * @param args - The tool's arguments, as its schema gives them.
   * @throws Error when pacwiz refuses the call, for example an unknown tool.
   */
  async call(tool: string, args: object): Promise<Result> {
    const r = await this.rpc("tools/call", { name: tool, arguments: args });
    return { text: r.content?.[0]?.text ?? "", isError: !!r.isError };
  }

  /**
   * Run R code in a new R process inside the lab (`--vanilla`, the lab's library first).
   * An R error does not throw: it comes back with `isError` set.
   *
   * @param code - R code, one or more lines.
   */
  run(code: string): Promise<Result> { return this.call("run", { code }); }

  /**
   * Search CRAN, r-universe and GitHub for R packages.
   *
   * @param query - Words to search for, such as `"negative binomial mixed model"`.
   */
  find(query: string): Promise<Result> { return this.call("find", { query }); }

  /**
   * Read a package's help: its index, or one topic.
   *
   * @param pkg - The package name.
   * @param topic - A help topic, such as a function name; empty for the index.
   */
  help(pkg: string, topic = ""): Promise<Result> { return this.call("help", { pkg, topic }); }

  /**
   * Install packages into the lab's own library. Refused, with `isError` set, unless the
   * instance was started with `allowInstall`.
   *
   * @param pkgs - `"pkg"` (CRAN), `"user/pkg"` (r-universe) or `"github:owner/repo"`.
   */
  install(...pkgs: string[]): Promise<Result> { return this.call("install", { pkgs }); }

  /** Stop the pacwiz process and wait for it to exit. The lab is kept. */
  close(): Promise<void> {
    return new Promise((ok) => { this.proc.once("exit", () => ok()); this.proc.stdin.end(); });
  }
}

/**
 * Ask a model a research question; it answers by running code.
 *
 * Runs `pacwiz aye --json`. The model writes and runs code in a new lab, in the operating
 * system's sandbox, and every step is kept there.
 *
 * @param question - The question, in plain words.
 * @param model - `provider:model`, such as `"ollama:qwen3.5:4b"`, `"anthropic"`,
 *   `"openai:gpt-5"`, `"gemini"`, `"deepseek"`, `"openrouter"` or `"claude"`. Left out,
 *   pacwiz uses its `model` setting, else the first API key in the environment, Claude Code,
 *   then a local Ollama model.
 * @param allowInstall - Let the model install packages into the lab's own library.
 * @throws Error when pacwiz fails, for example with no model available.
 */
export function aye(question: string, model?: string, allowInstall = false): Promise<Answer> {
  const args = ["aye", "--json", "-q", ...(model ? ["-m", model] : []), ...(allowInstall ? ["--allow-install"] : []), "--", question];
  return new Promise((ok, bad) =>
    execFile(bin(), args, { maxBuffer: 64 << 20 }, (e, out) => (e ? bad(e) : ok(JSON.parse(out)))));
}
