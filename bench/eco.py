"""Related packages in every ecosystem we can install from, measured the same way, plus every
pacwiz client. Writes bench/out/eco.json (BENCH.md is made from it by bench/bench.R).

  python3 -I bench/eco.py PACWIZ_BIN

PyPI and npm: each package in its own fresh environment; dependency count, installed size,
median time to import it in a new process (5 runs). crates.io and Go: dependency count of the
resolved graph (no build). pacwiz clients: median time to start the client, connect, run one R
call and stop (5 runs), and their own third-party dependency count.
"""
import json, os, shutil, statistics, subprocess, sys, tempfile, time, pathlib

JZ = os.path.abspath(sys.argv[1])
ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "bench" / "out" / "eco.json"
W = pathlib.Path(tempfile.mkdtemp(prefix="jz-eco-"))
env = dict(os.environ, PACWIZ_CORE=JZ, PACWIZ_HOME=str(W / "home"), PACWIZ_QUIET="1")

PYPI = {  # name -> import name
    "pacwiz (Python client)": (str(ROOT / "clients" / "python"), "pacwiz"),
    "mcp": ("mcp", "mcp"), "smolagents": ("smolagents", "smolagents"), "llm": ("llm", "llm"),
    "litellm": ("litellm", "litellm"), "pydantic-ai-slim": ("pydantic-ai-slim", "pydantic_ai"),
    "openai-agents": ("openai-agents", "agents"), "langchain-core": ("langchain-core", "langchain_core"),
    "ollama": ("ollama", "ollama"), "instructor": ("instructor", "instructor"),
}
NPM = {
    "pacwiz (TypeScript client)": None, "@modelcontextprotocol/sdk": "@modelcontextprotocol/sdk",
    "ai": "ai", "langchain": "langchain", "openai": "openai", "ollama": "ollama",
    "@mastra/core": "@mastra/core",
}
CRATES = ["rmcp", "rig-core", "async-openai", "ollama-rs"]
GOMODS = ["github.com/mark3labs/mcp-go", "github.com/tmc/langchaingo", "github.com/sashabaranov/go-openai"]
MAVEN = ["io.modelcontextprotocol.sdk:mcp", "dev.langchain4j:langchain4j", "com.openai:openai-java", "io.github.ollama4j:ollama4j"]
GEMS = ["ruby-openai", "langchainrb", "ollama-ai", "mcp"]


def run(cmd, cwd=None, timeout=1800, **kw):
    return subprocess.run(cmd, cwd=cwd, env=kw.pop("env", env), capture_output=True, text=True, timeout=timeout, **kw)


def med(n, f):
    xs = []
    for _ in range(n):
        t = time.perf_counter(); f(); xs.append(time.perf_counter() - t)
    return round(statistics.median(xs) * 1000, 1)


def du(p):
    return round(sum(f.stat().st_size for f in pathlib.Path(p).rglob("*") if f.is_file() and not f.is_symlink()) / 2**20, 1)


def pypi():
    rows = []
    for label, (spec, mod) in PYPI.items():
        v = W / ("py-" + mod)
        r = run(["uv", "venv", "-q", str(v)])
        if r.returncode != 0:
            rows.append({"package": label, "ok": False, "error": r.stderr.strip().splitlines()[-1:]}); continue
        py = v / ("Scripts/python.exe" if os.name == "nt" else "bin/python")
        base = set()  # a new uv environment starts empty
        r = run(["uv", "pip", "install", "-q", "--python", str(py), spec])
        if r.returncode != 0:
            rows.append({"package": label, "ok": False, "error": r.stderr.strip().splitlines()[-1:]}); continue
        names = [d["name"] for d in json.loads(run(["uv", "pip", "list", "--python", str(py), "--format=json"]).stdout)]
        deps = len(set(names) - base) - 1
        site = next(v.glob("lib/python*/site-packages"), v)
        t = med(5, lambda: run([str(py), "-c", f"import {mod}"]))
        bare = med(5, lambda: run([str(py), "-c", "pass"]))
        rows.append({"package": label, "ok": True, "deps": deps, "size_mb": du(site), "import_ms": t, "over_bare_ms": round(t - bare, 1)})
        print("pypi", rows[-1], flush=True)
    return rows


def npm():
    rows = []
    for label, spec in NPM.items():
        d = W / ("npm-" + label.replace("/", "_").replace("@", "").replace(" ", "_"))
        d.mkdir()
        (d / "package.json").write_text('{"name":"x","version":"0.0.0","private":true}')
        if spec is None:  # the pacwiz client has no runtime dependencies: measure its own file
            shutil.copy(ROOT / "clients" / "ts" / "pacwiz.ts", d / "pacwiz.ts")
            t = med(5, lambda: run(["node", "--experimental-strip-types", "--no-warnings", "-e", "await import('./pacwiz.ts')", "--input-type=module"], cwd=d))
            rows.append({"package": label, "ok": True, "deps": 0, "size_mb": du(d), "import_ms": t}); continue
        r = run(["npm", "install", "--silent", "--no-audit", "--no-fund", spec], cwd=d)
        if r.returncode != 0:
            rows.append({"package": label, "ok": False, "error": r.stderr.strip().splitlines()[-1:]}); continue
        lock = json.loads((d / "package-lock.json").read_text())
        deps = len([k for k in lock.get("packages", {}) if k.startswith("node_modules/")]) - 1
        t = med(5, lambda: run(["node", "--input-type=module", "-e", f"await import('{spec}')"], cwd=d))
        rows.append({"package": label, "ok": True, "deps": deps, "size_mb": du(d / "node_modules"), "import_ms": t})
        print("npm", rows[-1], flush=True)
    return rows


def crates():
    rows = []
    for c in ["pacwiz (Rust client)"] + CRATES:
        d = W / ("rs-" + c.split()[0])
        if c.startswith("pacwiz"):
            shutil.copytree(ROOT / "clients" / "rust", d, ignore=shutil.ignore_patterns("target"))
        else:
            run(["cargo", "new", "-q", "--lib", str(d)])
            run(["cargo", "add", "-q", c], cwd=d)
        r = run(["cargo", "tree", "-e", "normal", "--prefix", "none"], cwd=d)
        if r.returncode != 0:
            rows.append({"package": c, "ok": False, "error": r.stderr.strip().splitlines()[-1:]}); continue
        uniq = {l.split(" (")[0].strip() for l in r.stdout.splitlines()[1:] if l.strip()}
        rows.append({"package": c, "ok": True, "deps": len(uniq)})
        print("crates", rows[-1], flush=True)
    return rows


def gomods():
    rows = [{"package": "pacwiz (Go client)", "ok": True, "deps": 0}]
    for m in GOMODS:
        d = W / ("go-" + m.rsplit("/", 1)[-1]); d.mkdir()
        run(["go", "mod", "init", "x"], cwd=d)
        r = run(["go", "get", m + "@latest"], cwd=d)
        if r.returncode != 0:
            rows.append({"package": m, "ok": False, "error": r.stderr.strip().splitlines()[-1:]}); continue
        g = run(["go", "list", "-m", "all"], cwd=d)
        rows.append({"package": m, "ok": True, "deps": max(0, len(g.stdout.splitlines()) - 2)})
        print("go", rows[-1], flush=True)
    return rows


def maven():
    if not shutil.which("mvn"):
        return [{"package": "-", "ok": False, "error": ["mvn not installed on this machine"]}]
    rows = [{"package": "pacwiz (Java client)", "ok": True, "deps": 0}]
    for ga in MAVEN:
        g, a = ga.split(":")
        try:
            import urllib.request
            # the repository's own metadata: the search index misses new artifacts (the MCP SDK)
            q = f"https://repo1.maven.org/maven2/{g.replace('.', '/')}/{a}/maven-metadata.xml"
            for t in range(3):
                try:
                    # nosemgrep: dynamic-urllib-use-detected -- https://repo1.maven.org, names from MAVEN above
                    meta = urllib.request.urlopen(q, timeout=90).read().decode()
                    break
                except Exception:
                    if t == 2:
                        raise
                    __import__("time").sleep(20)
            import re as _re
            m = _re.search(r"<release>([^<]+)</release>", meta) or _re.search(r"<latest>([^<]+)</latest>", meta)
            if not m:
                raise LookupError(f"{ga}: no release in maven-metadata.xml")
            v = m.group(1)
        except Exception as e:
            rows.append({"package": ga, "ok": False, "error": [repr(e)]}); continue
        d = W / ("mvn-" + a); d.mkdir()
        (d / "pom.xml").write_text(f"<project xmlns='http://maven.apache.org/POM/4.0.0'><modelVersion>4.0.0</modelVersion><groupId>x</groupId><artifactId>x</artifactId><version>0</version><dependencies><dependency><groupId>{g}</groupId><artifactId>{a}</artifactId><version>{v}</version></dependency></dependencies></project>")
        r = run(["mvn", "-q", "-B", "dependency:list", "-DoutputFile=deps.txt", "-DincludeScope=runtime"], cwd=d)
        if r.returncode != 0:
            rows.append({"package": f"{ga}:{v}", "ok": False, "error": r.stdout.strip().splitlines()[-1:]}); continue
        n = sum(1 for l in (d / "deps.txt").read_text().splitlines() if l.strip().count(":") >= 3)
        rows.append({"package": f"{ga}:{v}", "ok": True, "deps": max(0, n - 1)})
        print("maven", rows[-1], flush=True)
    return rows


def gems():
    if not shutil.which("gem"):
        return [{"package": "-", "ok": False, "error": ["gem not installed on this machine"]}]
    rows = [{"package": "pacwiz (Ruby client)", "ok": True, "deps": 0}]
    for gname in GEMS:
        d = W / ("gem-" + gname)
        r = run(["gem", "install", "--no-document", "--install-dir", str(d), gname])
        if r.returncode != 0:
            rows.append({"package": gname, "ok": False, "error": r.stderr.strip().splitlines()[-1:]}); continue
        n = len(list((d / "gems").iterdir())) if (d / "gems").exists() else 0
        e2 = dict(env, GEM_HOME=str(d), GEM_PATH=str(d))
        lib = gname.replace("-", "/") if gname == "ruby-openai" else gname.replace("-", "_")
        t = med(5, lambda: run(["ruby", "-e", f"require '{'openai' if gname == 'ruby-openai' else 'langchain' if gname == 'langchainrb' else lib}'"], env=e2))
        rows.append({"package": gname, "ok": True, "deps": max(0, n - 1), "size_mb": du(d / "gems"), "import_ms": t})
        print("gems", rows[-1], flush=True)
    return rows


def clients():
    """Start, connect, run cat(1), stop: the same job in every language."""
    c = ROOT / "clients"
    job = {
        "Python": (["python3", "-c", "import sys; sys.path.insert(0,'src'); from pacwiz import Pacwiz\nwith Pacwiz() as j: j.run('cat(1)')"], c / "python"),
        "TypeScript": (["node", "--experimental-strip-types", "--no-warnings", "--input-type=module", "-e",
                        "import {Pacwiz} from './pacwiz.ts'; const j = await Pacwiz.start(); await j.run('cat(1)'); await j.close();"], c / "ts"),
        "R": (["Rscript", "-e", "pacwiz::run('cat(1)')"], ROOT),  # R_LIBS set below
    }
    build = {
        "C++": (["g++", "-std=c++17", "-O2", "-x", "c++", "-", "-o", str(W / "cppjz")], c / "cpp"),
        "Java": (["javac", "--release", "11", "-d", str(W / "jbuild"), "src/io/github/rootcoder007/pacwiz/Pacwiz.java"], c / "java"),
    }
    out = []
    (W / "rlib").mkdir()
    run(["R", "CMD", "INSTALL", "--no-test-load", "-l", str(W / "rlib"), str(ROOT / "r")])
    env["R_LIBS"] = str(W / "rlib")
    cpp_main = '#include "pacwiz.hpp"\nint main(){ pacwiz::Client c; return c.run("cat(1)").is_error; }\n'
    r = run(build["C++"][0], cwd=build["C++"][1], input=cpp_main)
    if r.returncode == 0:
        job["C++"] = ([str(W / "cppjz")], W)
    if run(build["Java"][0], cwd=build["Java"][1]).returncode == 0:
        (W / "jbuild" / "Main.java").write_text("public class Main { public static void main(String[] a) throws Exception { try (var j = new io.github.rootcoder007.pacwiz.Pacwiz(false)) { j.run(\"cat(1)\"); } } }")
        if run(["javac", "-cp", str(W / "jbuild"), "-d", str(W / "jbuild"), str(W / "jbuild" / "Main.java")]).returncode == 0:
            job["Java"] = (["java", "-cp", str(W / "jbuild"), "Main"], W)
    # Go: a small program using the client module from this checkout
    gd = W / "gomain"; gd.mkdir()
    (gd / "go.mod").write_text(f"module m\n\ngo 1.21\n\nrequire github.com/rootcoder007/pacwiz/clients/go v0.0.0\n\nreplace github.com/rootcoder007/pacwiz/clients/go => {c / 'go'}\n")
    (gd / "main.go").write_text('package main\n\nimport jz "github.com/rootcoder007/pacwiz/clients/go"\n\nfunc main() {\n\tc, err := jz.Start(false)\n\tif err != nil {\n\t\tpanic(err)\n\t}\n\tc.Run("cat(1)")\n\tc.Close()\n}\n')
    if run(["go", "build", "-o", str(W / "gojz"), "."], cwd=gd).returncode == 0:
        job["Go"] = ([str(W / "gojz")], W)
    # Rust: the client's own example
    rt = W / "rstarget"
    if run(["cargo", "build", "--release", "--example", "one", "--target-dir", str(rt)], cwd=c / "rust").returncode == 0:
        job["Rust"] = ([str(rt / "release" / "examples" / "one")], W)
    for name, (cmd, cwd) in job.items():
        ok = run(cmd, cwd=cwd).returncode == 0
        out.append({"client": name, "ok": ok, "ms": med(5, lambda: run(cmd, cwd=cwd)) if ok else None})
        print("client", out[-1], flush=True)
    rscript_bare = med(5, lambda: run(["Rscript", "--vanilla", "-e", "cat(1)"]))
    return out, rscript_bare


res = {"date": time.strftime("%Y-%m-%d %H:%M %Z"), "machine": f"{os.uname().sysname} {os.uname().machine}"}
for k, f in [("pypi", pypi), ("npm", npm), ("crates", crates), ("go", gomods), ("maven", maven), ("gems", gems)]:
    try:
        res[k] = f()
    except Exception as e:  # one ecosystem failing must not lose the others
        res[k] = [{"package": "-", "ok": False, "error": [repr(e)]}]
res["clients"], res["bare_rscript_ms"] = clients()
OUT.parent.mkdir(parents=True, exist_ok=True)
OUT.write_text(json.dumps(res, indent=1))
shutil.rmtree(W, ignore_errors=True)
print("wrote", OUT)
