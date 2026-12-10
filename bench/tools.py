"""pacwiz against the tools people use instead of it, on the same machine and the same task, with
the statistics to say whether a difference is real (bench/stats.py). Writes bench/out/tools.md
(bench.yml adds it to BENCH.md). Every number is measured here; a tool that cannot be installed or
fails gets a row that says so, never a guess.

  python3 -I bench/tools.py PATH/TO/pacwiz [ROUNDS_FAST] [ROUNDS_SLOW]

1. Starting one sandboxed process (python3 -c pass): bare, bubblewrap, Anthropic's sandbox-runtime
   (srt, what Claude Code uses), and a whole pacwiz run (sandbox, a new lab and its record) under
   Landlock and under bubblewrap.
2. Installing one package into an empty library: R (praise) with install.packages, pak and pacwiz;
   Python (requests) with pip, uv and pacwiz; each run starts with empty caches.
3. Finding updates: pacwiz up against the managers' own commands run one after another.
"""
import json, os, shutil, subprocess, sys, tempfile, time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import stats  # noqa: E402

B = str(Path(sys.argv[1]).resolve())
FAST = int(sys.argv[2]) if len(sys.argv) > 2 else 30
SLOW = int(sys.argv[3]) if len(sys.argv) > 3 else 8
OUT = Path("bench/out/tools.md")
OUT.parent.mkdir(parents=True, exist_ok=True)
L = []
MADE = []


def tmp():
    """A new empty folder, deleted after the run that used it (the runs would fill /tmp)."""
    d = tempfile.mkdtemp()
    MADE.append(d)
    return d


def clean():
    while MADE:
        shutil.rmtree(MADE.pop(), ignore_errors=True)


def table(title, res, note="", hidden=()):
    L.extend([f"### {title}", ""] + ([note, ""] if note else []))
    L.extend(["| case | n | wall time, median [95% CI] | CPU time [95% CI] | peak memory | energy |",
              "|---|---|---|---|---|---|"])
    for k, v in res.items():
        if v["error"] or not v["wall"]:
            L.append(f"| {k} | 0 | failed: {(v['error'] or 'no run')[:90].replace('|', '/')} | | | |")
            continue
        w, c = stats.describe(v["wall"]), stats.describe(v["cpu"])
        slow = w["median"] >= 1
        wall = stats.fmt_ci(w, 1, "s", 2) if slow else stats.fmt_ci(w)
        cpu = stats.fmt_ci(c, 1, "s", 2) if c["median"] >= 1 else stats.fmt_ci(c, 1000, "ms", 1)
        if k in hidden:
            cpu = "not countable: the PID namespace hides it"
        rss = f"{sorted(v['rss'])[len(v['rss']) // 2]:.0f} MiB"
        j = f"{stats.describe(v['joules'])['median']:.2f} J" if v["joules"] else "n/a"
        L.append(f"| {k} | {w['n']} | {wall} | {cpu} | {rss} | {j} |")
    L.append("")


def compare(res, pairs):
    """pairs: (a, b): is a faster than b? One table, Holm-corrected."""
    rows = []
    for a, b in pairs:
        if a in res and b in res and res[a]["wall"] and res[b]["wall"]:
            u, p = stats.mann_whitney(res[a]["wall"], res[b]["wall"])
            r, (lo, hi) = stats.ratio_ci(res[a]["wall"], res[b]["wall"])
            rows.append([a, b, r, lo, hi, p, stats.cliffs_delta(res[a]["wall"], res[b]["wall"])])
    if not rows:
        return
    for row, ph in zip(rows, stats.holm([r[5] for r in rows])):
        row[5] = ph
    L.extend(["| comparison | time ratio [95% CI] | p (Mann-Whitney, Holm) | Cliff's delta | reading |",
              "|---|---|---|---|---|"])
    for a, b, r, lo, hi, p, d in rows:
        if stats.min_p(len(res[a]["wall"]), len(res[b]["wall"])) * len(rows) >= 0.05:
            say = "too few runs to test"
        elif p >= 0.05:
            say = "no clear difference"
        elif hi < 1:
            say = f"{a} faster, {1 / r:.1f} times"
        elif lo > 1:
            say = f"{a} slower, {r:.1f} times"
        else:
            say = "differs; ratio uncertain"
        L.append(f"| {a} against {b} | {r:.2f} [{lo:.2f}, {hi:.2f}] | {p:.2g} | {d:+.2f} | {say} |")
    L.append("")


m = stats.machine()
L += ["## Against other tools (bench/tools.py, bench/stats.py)", "",
      f"Measured {time.strftime('%Y-%m-%d')} on: " + "; ".join(f"{k} {v}" for k, v in m.items()) + ".", "",
      ("**Method.** Each case runs n times, the cases interleaved round by round in a shuffled order, so "
       "drift in the machine falls on all of them alike. Wall time is measured around the process; CPU time "
       "(user + system) and peak memory (max RSS) come from the kernel's accounting of that process alone "
       "(wait4); energy from RAPL where the CPU lets this user read it. Medians carry a bootstrap 95% "
       "interval (4000 resamples, fixed seed). Two cases are compared by the ratio of their medians (with a "
       "bootstrap 95% interval), a two-sided Mann-Whitney test (exact for small samples), Holm-corrected "
       "across a table, and Cliff's delta (-1: every run of the first faster than every run of the second). "
       "Peak memory includes some 14 MiB the launcher holds before the program starts: compare cases, "
       "not the absolute small numbers."), ""]

# 1. sandbox start-up
home = tmp()
env = {"PACWIZ_HOME": home, "PACWIZ_APPROVALS": "off"}
run_code = [B, "call", "run", json.dumps({"lang": "python", "code": "pass"})]
# nosemgrep: python.lang.security.audit.dangerous-subprocess-use-tainted-env-args.dangerous-subprocess-use-tainted-env-args -- the benchmark's own pacwiz build and environment, set by bench.yml
subprocess.run(run_code, env={**os.environ, **env}, capture_output=True)  # the first run makes the environment
cases = {"no sandbox": ["python3", "-c", "pass"]}
if shutil.which("bwrap"):
    cases["bubblewrap"] = ["bwrap", "--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc",
                           "--unshare-pid", "--unshare-net", "--die-with-parent", "python3", "-c", "pass"]
if shutil.which("npm"):
    pre = Path(tmp())
    # an exact version: the newest at run time would be code nobody looked at, run on CI
    subprocess.run(["npm", "install", "--silent", "--prefix", str(pre), "@anthropic-ai/sandbox-runtime@0.0.83"],
                   capture_output=True, timeout=600)
    srt = pre / "node_modules/.bin/srt"
    if srt.exists():
        cases["sandbox-runtime (Claude Code's)"] = [str(srt), "--", "python3", "-c", "pass"]
pz = {}
for kind in ("landlock", "bubblewrap"):
    k = f"pacwiz run ({kind})"
    cases[k] = (lambda kind=kind: (run_code, {**env, "PACWIZ_LINUX_SANDBOX": kind}))
res = stats.measure(cases, FAST)
table("Starting one sandboxed process (`python3 -c pass`)", res,
      "A pacwiz run also makes a lab and records the step, so it does more than the bare sandboxes. "
      "bubblewrap's new PID namespace hides its children from the kernel's CPU accounting, so CPU time "
      "is shown only where it can be counted.",
      hidden={"bubblewrap", "pacwiz run (bubblewrap)", "sandbox-runtime (Claude Code's)"})
compare(res, [("pacwiz run (landlock)", "pacwiz run (bubblewrap)"),
              ("pacwiz run (landlock)", "sandbox-runtime (Claude Code's)"),
              ("bubblewrap", "no sandbox")])

# 2. installing one package into an empty library, empty caches every run
cran = os.environ.get("BENCH_CRAN", "https://cloud.r-project.org")
inst = {}
if shutil.which("Rscript"):
    def rcase(code=None, pacwiz=False, extra=None):
        def f():
            lib = tmp()
            e = {"R_LIBS_USER": lib, "R_ENVIRON_USER": "/dev/null", "PACWIZ_HOME": tmp(), **(extra or {})}
            argv = [B, "add", "praise"] if pacwiz else ["Rscript", "-e", code.replace("CRAN", cran).replace("LIB", lib)]
            return argv, e
        return f
    inst["R: install.packages"] = rcase('install.packages("praise", lib = "LIB", repos = "CRAN", quiet = TRUE)')
    paklib = tempfile.mkdtemp()  # kept: every pak run needs it
    subprocess.run(["Rscript", "-e", f'install.packages("pak", lib = "{paklib}", repos = sprintf("https://r-lib.github.io/p/pak/stable/%s/%s/%s", .Platform$pkgType, R.Version()$os, R.Version()$arch), quiet = TRUE)'],
                   capture_output=True, timeout=600)
    if Path(paklib, "pak").exists():
        inst["R: pak"] = rcase('pak::pkg_install("praise", lib = "LIB", ask = FALSE)', extra={"R_LIBS": paklib})
    inst["R: pacwiz add"] = rcase(pacwiz=True)


def pycase(kind):
    def f():
        d = tmp()
        subprocess.run([sys.executable, "-m", "venv", d], capture_output=True)
        py = str(Path(d, "bin", "python"))
        e = {"VIRTUAL_ENV": d, "PATH": f"{d}/bin:" + os.environ["PATH"], "PACWIZ_HOME": tmp(),
             "UV_CACHE_DIR": tmp(), "PIP_CACHE_DIR": tmp()}
        argv = {"pip": [py, "-m", "pip", "install", "-q", "requests"],
                "uv": ["uv", "pip", "install", "-q", "--python", py, "requests"],
                "pacwiz": [B, "add", "pypi:requests"]}[kind]
        return argv, e
    return f


inst["Python: pip"] = pycase("pip")
if shutil.which("uv"):
    inst["Python: uv"] = pycase("uv")
inst["Python: pacwiz add"] = pycase("pacwiz")
res2 = stats.measure(inst, SLOW, after=clean)
table("Installing one package into an empty library, empty caches (R praise, Python requests)", res2,
      "Network time is part of every install, so these intervals are wider than the ones above.")
compare(res2, [("R: pacwiz add", "R: install.packages"), ("R: pacwiz add", "R: pak"),
               ("Python: pacwiz add", "Python: pip"), ("Python: pacwiz add", "Python: uv")])

# 3. finding updates: the same managers on both sides (R and npm), and pacwiz over all it finds
native = {"r": "Rscript -e 'invisible(old.packages(repos = \"https://cloud.r-project.org\"))'",
          "npm": "npm outdated -g"}
native = {k: v for k, v in native.items() if shutil.which(v.split()[0])}
up = {}
if native:
    up[f"pacwiz up {' '.join(native)}"] = (lambda: ([B, "up", *native], {"PACWIZ_HOME": tmp()}))
    up[f"the same managers' own commands ({', '.join(native)}), one after another"] = \
        ["sh", "-c", "; ".join(c + " >/dev/null 2>&1" for c in native.values()) + "; true"]
up["pacwiz up (every manager it finds)"] = (lambda: ([B, "up", "--json"], {"PACWIZ_HOME": tmp()}))
res3 = stats.measure(up, max(5, SLOW // 2), after=clean)
# nosemgrep: python.lang.security.audit.dangerous-subprocess-use-tainted-env-args.dangerous-subprocess-use-tainted-env-args -- the benchmark's own pacwiz build and environment, set by bench.yml
out = subprocess.run([B, "up", "--json"], env={**os.environ, "PACWIZ_HOME": tmp()}, capture_output=True, text=True).stdout
clean()
try:
    nm = len(json.loads(out[out.index("{"):])["managers"])
except (ValueError, KeyError):
    nm = "?"
table("Finding updates", res3,
      f"pacwiz asks the managers in parallel; their own commands run one after another. The last row asks every "
      f"manager pacwiz finds ({nm} here), so it is not compared: it shows the cost of the whole machine.")
if native:
    compare(res3, [(list(up)[0], list(up)[1])])

L.append("Answer accuracy against other agents needs paid model calls, so it is not run on every push; "
         "its statistics, from the recorded results, are below.")
OUT.write_text("\n".join(L) + "\n")
print(OUT.read_text())
