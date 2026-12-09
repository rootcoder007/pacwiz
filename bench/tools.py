"""pacwiz against the tools people use instead of it, on the same machine and the same task.
Writes bench/out/tools.md (bench.yml adds it to BENCH.md). Every number is measured here; a tool
that cannot be installed on the runner gets a row that says so, never a guess.

  python3 -I bench/tools.py PATH/TO/pacwiz

1. Sandbox start-up: the cost of starting one sandboxed process (python3 -c pass), bare, under
   bubblewrap, under Anthropic's sandbox-runtime (srt, what Claude Code uses), and as a full
   pacwiz run (sandbox, lab and record).
2. Installing one package: R (praise) with install.packages, pak and pacwiz add; Python
   (requests) with pip, uv and pacwiz add.
3. Finding updates: pacwiz up against the managers' own commands run one after another.
"""
import json, os, shutil, statistics, subprocess, sys, tempfile, time
from pathlib import Path

B = str(Path(sys.argv[1]).resolve())
OUT = Path("bench/out/tools.md")
OUT.parent.mkdir(parents=True, exist_ok=True)


def run(cmd, env=None, timeout=900, cwd=None):
    t = time.perf_counter()
    p = subprocess.run(cmd, env={**os.environ, **(env or {})}, cwd=cwd, timeout=timeout,
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    return time.perf_counter() - t, p.returncode, p.stdout


def med(n, cmd, env=None):
    ts = []
    for _ in range(n):
        s, rc, out = run(cmd, env)
        if rc != 0:
            return None, out[-300:]
        ts.append(s)
    return statistics.median(ts), ""


def ms(x):
    return "n/a" if x is None else f"{x * 1000:.0f} ms"


def secs(x):
    return "n/a" if x is None else f"{x:.1f} s"


rows = []
lines = ["## Against other tools (bench/tools.py)", "",
         f"Measured on the GitHub runner ({os.cpu_count()} CPUs), {time.strftime('%Y-%m-%d')}.", ""]

# 1. sandbox start-up
lines += ["### Starting one sandboxed process (`python3 -c pass`, median of 15)", "",
          "| how | time | what it adds |", "|---|---|---|"]
bare, _ = med(15, ["python3", "-c", "pass"])
lines.append(f"| no sandbox | {ms(bare)} | |")
if shutil.which("bwrap"):
    bw, err = med(15, ["bwrap", "--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc",
                       "--unshare-pid", "--unshare-net", "--die-with-parent", "python3", "-c", "pass"])
    lines.append(f"| bubblewrap, no network | {ms(bw)} | {'' if bw else 'did not start: ' + err.strip()[:80]} |")
srt = None
if shutil.which("npm"):
    pre = Path(tempfile.mkdtemp())
    _, rc, out = run(["npm", "install", "--silent", "--prefix", str(pre), "@anthropic-ai/sandbox-runtime"], timeout=600)
    srt_bin = pre / "node_modules/.bin/srt"
    if rc == 0 and srt_bin.exists():
        srt, err = med(15, [str(srt_bin), "python3 -c pass"])
        lines.append(f"| sandbox-runtime (srt, Claude Code's) | {ms(srt)} | {'' if srt else 'failed: ' + err.strip()[:80]} |")
    else:
        lines.append("| sandbox-runtime (srt, Claude Code's) | n/a | could not be installed here |")
home = tempfile.mkdtemp()
env = {"PACWIZ_HOME": home, "PACWIZ_APPROVALS": "off"}
run([B, "call", "run", json.dumps({"lang": "python", "code": "pass"})], env)  # first run makes the environment
pz, err = med(15, [B, "call", "run", json.dumps({"lang": "python", "code": "pass"})], env)
lines.append(f"| pacwiz run (sandbox + a new lab + its record) | {ms(pz)} | {'' if pz else err[:80]} |")
lines.append("")

# 2. installing one package
lines += ["### Installing one package into an empty library", "",
          "| package | tool | time |", "|---|---|---|"]
def rinstall(label, code=None, pacwiz=False, env=None):
    lib = tempfile.mkdtemp()
    e = {"R_LIBS_USER": lib, "R_ENVIRON_USER": "/dev/null", "PACWIZ_HOME": tempfile.mkdtemp(), **(env or {})}
    cran = os.environ.get("BENCH_CRAN", "https://cloud.r-project.org")
    cmd = [B, "add", "praise"] if pacwiz else ["Rscript", "-e", code.replace("CRAN", cran).replace("LIB", lib)]
    s, rc, out = run(cmd, e)
    ok = rc == 0 and Path(lib, "praise").exists()
    lines.append(f"| R praise | {label} | {secs(s) if ok else 'failed'} |")
if shutil.which("Rscript"):
    rinstall("install.packages", 'install.packages("praise", lib = "LIB", repos = "CRAN", quiet = TRUE)')
    # pak in a library of its own: each timed install sets R_LIBS_USER to an empty one
    paklib = tempfile.mkdtemp()
    _, rc, _ = run(["Rscript", "-e", f'install.packages("pak", lib = "{paklib}", repos = sprintf("https://r-lib.github.io/p/pak/stable/%s/%s/%s", .Platform$pkgType, R.Version()$os, R.Version()$arch), quiet = TRUE)'], timeout=600)
    if rc == 0 and Path(paklib, "pak").exists():
        # R_LIBS, not lib.loc: pak works in a second R process that must find pak too
        rinstall("pak", 'pak::pkg_install("praise", lib = "LIB", ask = FALSE)', env={"R_LIBS": paklib})
    else:
        lines.append("| R praise | pak | could not be installed here |")
    rinstall("pacwiz add", pacwiz=True)
def pyinstall(label, cmd_for):
    d = tempfile.mkdtemp()
    run([sys.executable, "-m", "venv", d])
    py = str(Path(d, "bin", "python"))
    # each tool starts with empty download caches, so none gains from another one before it
    caches = {"UV_CACHE_DIR": tempfile.mkdtemp(), "PIP_CACHE_DIR": tempfile.mkdtemp()}
    s, rc, out = run(cmd_for(d, py), {"VIRTUAL_ENV": d, "PATH": f"{d}/bin:" + os.environ["PATH"], "PACWIZ_HOME": tempfile.mkdtemp(), **caches})
    ok = rc == 0 and subprocess.run([py, "-c", "import requests"], capture_output=True).returncode == 0
    lines.append(f"| Python requests | {label} | {secs(s) if ok else 'failed: ' + out.strip()[-80:]} |")
pyinstall("pip", lambda d, py: [py, "-m", "pip", "install", "-q", "requests"])
if shutil.which("uv"):
    pyinstall("uv pip", lambda d, py: ["uv", "pip", "install", "-q", "--python", py, "requests"])
pyinstall("pacwiz add", lambda d, py: [B, "add", "pypi:requests"])
lines.append("")

# 3. finding updates
lines += ["### Finding updates on this machine", "",
          "| how | time | managers |", "|---|---|---|"]
s, rc, out = run([B, "up", "--json"], {"PACWIZ_HOME": tempfile.mkdtemp()}, timeout=1800)
try:
    n = len(json.loads(out[out.index("{"):])["managers"])
except (ValueError, KeyError):
    n = "?"
lines.append(f"| pacwiz up (every manager it finds) | {secs(s)} | {n} |")
native = [c for c in (["pip", "list", "--outdated"], ["npm", "outdated", "-g"],
                      ["Rscript", "-e", "invisible(old.packages())"]) if shutil.which(c[0])]
t = 0.0
for c in native:
    s2, _, _ = run(c, timeout=900)
    t += s2
lines.append(f"| the managers' own commands, one after another | {secs(t)} | {len(native)} ({', '.join(c[0] for c in native)}) |")
lines.append("")
lines.append("Answer accuracy against other agents (Claude Code, Codex, Hermes) needs paid model calls, so it is not run on every push: bench/accuracy/ holds the questions, the script and the recorded results.")
OUT.write_text("\n".join(lines) + "\n")
print(OUT.read_text())
