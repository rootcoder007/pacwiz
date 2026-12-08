// TypeScript client for the jarviz program: starts `jarviz serve` and talks MCP over stdio.
// Node 22.6+ runs this .ts file directly; any TypeScript build works too. No dependencies.
import { spawn, execFile, type ChildProcessByStdio } from "node:child_process";
import type { Readable, Writable } from "node:stream";
import { createInterface, type Interface } from "node:readline";

export interface Result { text: string; isError: boolean }
export interface Answer {
  answer: string; model: string; lab: string; steps: number;
  tokens_in: number; tokens_out: number; cost_usd: number | null; secs: number;
}

export const bin = (): string => process.env.JARVIZ_CORE || "jarviz";

export class Jarviz {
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

  /** Start `jarviz serve` and complete the MCP handshake. */
  static async start(allowInstall = false): Promise<Jarviz> {
    const j = new Jarviz(allowInstall);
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

  async tools(): Promise<string[]> {
    return (await this.rpc("tools/list", {})).tools.map((t: { name: string }) => t.name);
  }

  async call(tool: string, args: object): Promise<Result> {
    const r = await this.rpc("tools/call", { name: tool, arguments: args });
    return { text: r.content?.[0]?.text ?? "", isError: !!r.isError };
  }

  run(code: string) { return this.call("run", { code }); }
  find(query: string) { return this.call("find", { query }); }
  help(pkg: string, topic = "") { return this.call("help", { pkg, topic }); }
  install(...pkgs: string[]) { return this.call("install", { pkgs }); }

  close(): Promise<void> {
    return new Promise((ok) => { this.proc.once("exit", () => ok()); this.proc.stdin.end(); });
  }
}

/** Ask a model a question; model undefined lets jarviz choose. */
export function que(question: string, model?: string, allowInstall = false): Promise<Answer> {
  const args = ["que", "--json", "-q", ...(model ? ["-m", model] : []), ...(allowInstall ? ["--allow-install"] : []), question];
  return new Promise((ok, bad) =>
    execFile(bin(), args, { maxBuffer: 64 << 20 }, (e, out) => (e ? bad(e) : ok(JSON.parse(out)))));
}
