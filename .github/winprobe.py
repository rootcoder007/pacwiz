r"""Windows sandbox probe (run by .github/workflows/winprobe.yml, by hand only).

Round 5 (12-09): the R client's failure. Under R CMD check, pacwiz's home is a path with mixed
slashes (R's tempdir() writes C:\Users\x\Temp\RtmpA/working_dir\RtmpB/jz), and a lab run there
printed nothing. The drive-letter targets now take backslashes only. This runs the R client's own
steps in such a home: a scripted question, then replay; and the R client's test file itself.
usage: python winprobe.py PACWIZ_EXE
"""
import json, os, subprocess, sys, tempfile
from pathlib import Path

B = os.path.abspath(sys.argv[1])
tmp = Path(tempfile.mkdtemp(prefix="probe-"))
home = str(tmp) + "/working_dir\\Rtmp/jz"  # the mixed form R hands on
os.makedirs(home, exist_ok=True)
mock = tmp / "mock.json"
mock.write_text('[{"calls":[{"name":"run","args":{"code":"cat(median(mtcars$mpg))"}}]},{"text":"19.2"}]')
env = dict(os.environ, PACWIZ_HOME=home, PACWIZ_MOCK=str(mock))
ok = True

# nosemgrep: python.lang.security.audit.dangerous-subprocess-use-tainted-env-args.dangerous-subprocess-use-tainted-env-args -- the program and its environment are this CI job's own, not input from anyone else
r = subprocess.run([B, "aye", "-m", "mock", "--json", "median mpg?"], capture_output=True, text=True, env=env)
print("aye exit", r.returncode, "|", r.stdout[-300:], "|", r.stderr[-400:])
lab = json.loads(r.stdout).get("lab", "") if r.stdout.strip().startswith("{") else ""
if not lab:
    labs = sorted(Path(home.replace("\\", "/")).glob("labs/*"))
    lab = str(labs[-1]) if labs else ""
log = Path(lab) / "log.jsonl" if lab else None
if log and log.exists():
    rec = [json.loads(l) for l in log.read_text().splitlines() if l.strip()]
    print("recorded stdout of the run step:", json.dumps(rec[0].get("stdout", "")))
    ok &= "19.2" in rec[0].get("stdout", "")
# nosemgrep: python.lang.security.audit.dangerous-subprocess-use-tainted-env-args.dangerous-subprocess-use-tainted-env-args -- the program and its environment are this CI job's own, not input from anyone else
rp = subprocess.run([B, "replay", lab], capture_output=True, text=True, env=env)
print("replay exit", rp.returncode, "|", rp.stdout[-400:], rp.stderr[-300:])
ok &= rp.returncode == 0 and "DIFFERENT" not in rp.stdout

# the R client's test file, as R CMD check runs it (without the check itself)
rlib = tmp / "rlib"
rlib.mkdir()
inst = subprocess.run(["R", "CMD", "INSTALL", "-l", str(rlib), "r"], capture_output=True, text=True)
print("R client install:", "ok" if inst.returncode == 0 else inst.stderr[-300:])
t = subprocess.run(["Rscript", "r/tests/test-pacwiz.R"], capture_output=True, text=True,
                   env=dict(os.environ, PACWIZ_CORE=B, PACWIZ_REQUIRE_CORE="1", R_LIBS=str(rlib)))
print("R client tests exit", t.returncode, "|", (t.stdout + t.stderr)[-700:])
ok &= t.returncode == 0
sys.exit(0 if ok else 1)
