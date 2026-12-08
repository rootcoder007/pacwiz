"""Acceptance test 1: jarviz rebuilds crimlab's reference values with no hand edits.

Drives `jarviz serve` over MCP (no model): install every package the generators in
dev/ref need into a fresh lab, run dev/ref/all.R, compare with dev/ref/cmp.R.
Pass = cmp.R exits 0 (every value within the tolerance its test uses).

usage: python3 -I bench/crimlab_ref.py JARVIZ_BIN CRIMLAB_ROOT OUT_JSON
"""
import json, re, subprocess, sys, time, pathlib

jz, root, out = sys.argv[1], pathlib.Path(sys.argv[2]).resolve(), sys.argv[3]
need = set()
for f in (root / "dev" / "ref").glob("*.R"):
    for line in f.read_text().splitlines():
        if line.startswith("need <- "):
            need.update(re.findall(r'"([A-Za-z][A-Za-z0-9.]*)"', line))
own = {"rmorie", "rmoriebricklayer"}  # not on CRAN: from the author's r-universe
pkgs = sorted(f"rootcoder007/{p}" if p in own else p for p in need)

p = subprocess.Popen([jz, "serve", "--allow-install"], stdin=subprocess.PIPE,
                     stdout=subprocess.PIPE, text=True, bufsize=1)
n = 0
def call(method, params=None):
    global n
    n += 1
    p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": n, "method": method, "params": params or {}}) + "\n")
    p.stdin.flush()
    return json.loads(p.stdout.readline())

def tool(name, **args):
    t0 = time.time()
    r = call("tools/call", {"name": name, "arguments": args})["result"]
    return r["content"][0]["text"], not r["isError"], round(time.time() - t0, 1)

call("initialize", {"protocolVersion": "2025-06-18"})
res = {"packages": pkgs}
res["install"] = tool("install", pkgs=pkgs)
code = f"""setwd({json.dumps(str(root))})
new <- file.path(tempdir(), "ref-new")
s1 <- system2(file.path(R.home("bin"), "Rscript"), c("dev/ref/all.R", new))
st <- read.csv(file.path(new, "status.csv"))
print(table(st$status))
print(st[st$status != "ok", c("name", "status", "detail")], row.names = FALSE)
s2 <- system2(file.path(R.home("bin"), "Rscript"), c("dev/ref/cmp.R", "tests/testthat/ref", new))
cat("all.R exit", s1, "| cmp.R exit", s2, "\\n")
if (s2 != 0) quit(status = 1)
"""
res["rebuild"] = tool("run", code=code)
p.stdin.close()
p.wait()
res["pass"] = res["install"][1] and res["rebuild"][1]
pathlib.Path(out).write_text(json.dumps(res, indent=1))
print(res["rebuild"][0][-3000:])
print("PASS" if res["pass"] else "FAIL", "| install", res["install"][2], "s | rebuild", res["rebuild"][2], "s")
sys.exit(0 if res["pass"] else 1)
