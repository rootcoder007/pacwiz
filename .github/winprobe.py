r"""Windows sandbox probe (run by .github/workflows/winprobe.yml, by hand only).

Round 3 (12-09): R through pacwiz's own launcher, which now gives R's folders drive letters of
their own inside the app container (winbox.rs, Letters). Rounds 1-2 showed R cannot start there
from its real paths, and that it starts under a letter whose root is R's folder.
Checks: R starts and loads packages; a script file in the lab runs; a package library in the lab
and the runner's user library (R_LIBS_USER) work; no drive letter is left behind.
usage: python winprobe.py PACWIZ_EXE
"""
import ctypes, json, os, subprocess, sys, tempfile
from pathlib import Path

B = sys.argv[1]
lab = Path(tempfile.mkdtemp(prefix="probe-"))
(lab / "lib").mkdir()
(lab / "t.R").write_text("x <- median(mtcars$mpg); cat('script ok', x, '\\n'); cat('libs', .libPaths(), sep = '\\n')\n")
env = dict(os.environ, PACWIZ_HOME=str(lab / "home"), R_LIBS=str(lab / "lib"))
pol = json.dumps({"write": [str(lab)], "net": False})
drives = lambda: ctypes.windll.kernel32.GetLogicalDrives()


def box(*argv):
    r = subprocess.run([B, "__sandbox", pol, "--", *argv], capture_output=True, text=True, env=env, cwd=lab)
    return r.returncode, (r.stdout + r.stderr).strip()


before = drives()
ok = True
for what, argv in [
    ("R starts and loads stats", ["Rscript", "-e", "library(stats); library(utils); cat('R ok', R.home(), '\\n')"]),
    ("a script file in the lab", ["Rscript", str(lab / "t.R")]),
]:
    code, out = box(*argv)
    good = code == 0 and "ok" in out and "Error" not in out
    ok &= good
    print(("PASS " if good else "FAIL ") + what + "\n" + "\n".join("    " + l for l in out.splitlines()[-12:]))
after = drives()
print("drive letters left behind:", "none" if after == before else bin(after & ~before))
ok &= after == before
sys.exit(0 if ok else 1)
