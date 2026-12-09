"""Acceptance test 1: pacwiz rebuilds crimlab's reference values with no hand edits.

Drives `pacwiz serve` over MCP (no model): install every package the generators in
dev/ref need into a fresh lab, run dev/ref/all.R, compare with dev/ref/cmp.R.
Pass = cmp.R exits 0 (every value within the tolerance its test uses).

usage: python3 -I bench/crimlab_ref.py PACWIZ_BIN CRIMLAB_ROOT OUT_JSON
"""
import json, re, subprocess, sys, time, pathlib

jz, root, out = sys.argv[1], pathlib.Path(sys.argv[2]).resolve(), sys.argv[3]
need = set()
for f in (root / "dev" / "ref").glob("*.R"):
    for line in f.read_text().splitlines():
        if line.startswith("need <- "):
            need.update(re.findall(r'"([A-Za-z][A-Za-z0-9.]*)"', line))
# not on CRAN: the author's r-universe, or GitHub
where = {"rmorie": "rootcoder007/rmorie", "rmoriebricklayer": "rootcoder007/rmoriebricklayer",
         "euroformix": "github:oyvble/euroformix@master"}
# crimlab itself (sp.R and tst.R load it) needs its own dependencies first; tst.R needs testthat
desc = (root / "DESCRIPTION").read_text()
for field in ("Depends", "Imports", "LinkingTo"):
    m = re.search(rf"^{field}:(.*?)(?=^\S|\Z)", desc, re.M | re.S)
    if m:
        need.update(x.split("(")[0].strip() for x in m.group(1).split(",") if x.strip())
need.discard("R")
need.add("testthat")
base = {"stats", "utils", "methods", "graphics", "grDevices", "tools", "parallel", "splines", "grid", "stats4", "tcltk", "compiler", "datasets"}
pkgs = sorted(where.get(p, p) for p in need - base)

# a script, not a model, makes these calls, and on CI nobody is there to approve a step
# nosemgrep: python.lang.security.audit.dangerous-subprocess-use-tainted-env-args.dangerous-subprocess-use-tainted-env-args -- the benchmark's own pacwiz build and environment, set by bench.yml
p = subprocess.Popen([jz, "serve", "--allow-install"], stdin=subprocess.PIPE,
                     stdout=subprocess.PIPE, text=True, bufsize=1,
                     env={**__import__("os").environ, "PACWIZ_APPROVALS": "off"})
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
# which did not install, and why each does not load: the install log is clipped in the middle
names = [x.split("/")[-1].split("@")[0] for x in pkgs]
res["missing"] = tool("run", code=f"""w <- c({", ".join(json.dumps(x) for x in names)})
for (p in w) {{ r <- tryCatch({{ loadNamespace(p); NULL }}, error = function(e) conditionMessage(e)); if (!is.null(r)) cat(p, ": ", substr(r, 1, 300), "\\n", sep = "") }}""")
print("did not load:\n" + (res["missing"][0].strip() or "none"), flush=True)
# from a copy in the lab: R compiles in the source folder, and lab code may write only to its lab
res["crimlab"] = tool("run", code=f"file.copy({json.dumps(str(root))}, tempdir(), recursive = TRUE)\ninstall.packages(file.path(tempdir(), {json.dumps(root.name)}), repos = NULL, type = 'source', lib = .libPaths()[1], quiet = TRUE)\ncat(format(packageVersion('crimlab', lib.loc = .libPaths()[1])))")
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
res["pass"] = res["rebuild"][1]  # pass = every fixture rebuilt within tolerance; install notes stay in the record
pathlib.Path(out).write_text(json.dumps(res, indent=1))
print(res["rebuild"][0][-3000:])
print("crimlab install:", "ok" if res["crimlab"][1] else "FAILED", res["crimlab"][0][-300 if res["crimlab"][1] else -3000:])
print("PASS" if res["pass"] else "FAIL", "| install", res["install"][2], "s | crimlab", res["crimlab"][2], "s | rebuild", res["rebuild"][2], "s")
sys.exit(0 if res["pass"] else 1)
