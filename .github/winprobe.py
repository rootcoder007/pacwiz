r"""Windows sandbox probe (run by .github/workflows/winprobe.yml, by hand only).

Round 4 (12-09): R through a lab (pacwiz call run), as the R client does. The R client's replay
found the sandboxed run of cat(median(mtcars$mpg)) printed nothing, though it exited 0, while
R run straight through the launcher (round 3) prints. A lab run differs in three ways: --vanilla,
a wrapper that source()s the code file by its C:\ path (not rewritten to a drive letter), and
output without a final newline. Each is tried on its own here, with everything R returns shown.
usage: python winprobe.py PACWIZ_EXE
"""
import json, os, subprocess, sys, tempfile
from pathlib import Path

B = sys.argv[1]
home = Path(tempfile.mkdtemp(prefix="probe-"))
env = dict(os.environ, PACWIZ_HOME=str(home / "pw"), PACWIZ_APPROVALS="off")
ok = True


def call(code):
    r = subprocess.run([B, "call", "run", json.dumps({"lang": "r", "code": code})], capture_output=True, text=True, env=env)
    try:
        return json.loads(r.stdout)
    except ValueError:
        return {"text": r.stdout + r.stderr, "error": True}


for what, code, want in [
    ("cat, no newline (the R client's step)", "cat(median(mtcars$mpg))", "19.2"),
    ("cat with a newline", "cat(median(mtcars$mpg), '\\n')", "19.2"),
    ("print", "print(6 * 7)", "42"),
    ("message (stderr)", "message('to stderr')", "to stderr"),
]:
    j = call(code)
    good = want in j.get("text", "") and not j.get("error")
    ok &= good
    print(("PASS " if good else "FAIL ") + what)
    print("    " + json.dumps(j.get("text", ""))[:600])
# the same lab files, run straight through the launcher, with and without --vanilla
lab = next((home / "pw" / "labs").iterdir(), None)
if lab:
    wrap = sorted(lab.glob("*-run.run.R"))[0]
    pol = json.dumps({"write": [str(lab)], "net": False})
    for args in (["--vanilla", str(wrap)], [str(wrap)]):
        r = subprocess.run([B, "__sandbox", pol, "--", "Rscript", *args], capture_output=True, text=True, env=env, cwd=lab)
        print("launcher", args[0], "| exit", r.returncode, "| out", json.dumps(r.stdout)[:300], "| err", json.dumps(r.stderr)[-400:])
    print("wrapper:", wrap.read_text()[:300])
sys.exit(0 if ok else 1)
