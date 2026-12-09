"""Windows sandbox probe (run by .github/workflows/winprobe.yml, by hand only).

Why R fails in the app container, and whether list access on the folders above its own fixes
it: R resolves paths with GetFinalPathNameByHandleW, then falls back to GetLongPathNameW, which
lists every parent folder from the drive root down.
usage: python winprobe.py PACWIZ_EXE
"""
import json, os, re, subprocess, sys, tempfile
from pathlib import Path

B = sys.argv[1]
lab = Path(tempfile.mkdtemp(prefix="probe-"))
rhome = subprocess.run(["Rscript", "-e", "cat(R.home())"], capture_output=True, text=True).stdout.strip()
rlib = str(Path(rhome) / "library")
env = dict(os.environ, PACWIZ_HOME=str(lab / "home"))
pol = json.dumps({"write": [str(lab)], "net": False})

INNER = r'''
import ctypes, os, sys
from ctypes import wintypes as w
k = ctypes.WinDLL("kernel32", use_last_error=True)
k.CreateFileW.restype = w.HANDLE
for p in sys.argv[1:]:
    h = k.CreateFileW(p, 0, 7, None, 3, 0x02000000, None)
    if h in (None, w.HANDLE(-1).value):
        print(p, "CreateFileW error", ctypes.get_last_error())
    else:
        buf = ctypes.create_unicode_buffer(1024)
        n = k.GetFinalPathNameByHandleW(h, buf, 1024, 0)
        print(p, "GetFinalPathNameByHandleW", buf.value if n else "error %d" % ctypes.get_last_error())
        k.CloseHandle(h)
    buf = ctypes.create_unicode_buffer(1024)
    n = k.GetLongPathNameW(p, buf, 1024)
    print(p, "GetLongPathNameW", buf.value if n else "error %d" % ctypes.get_last_error())
for d in ["C:\\", os.path.dirname(sys.argv[1])]:
    try:
        os.listdir(d); print("list", d, "ok")
    except OSError as e:
        print("list", d, "error", e)
'''


def box(*argv):
    r = subprocess.run([B, "__sandbox", pol, "--", *argv], capture_output=True, text=True, env=env, cwd=lab)
    return (r.stdout + r.stderr).strip()


def r_ok():
    out = box("Rscript", "-e", "library(stats); cat('R ok')")
    print("R in the sandbox:", "works" if "R ok" in out else "fails\n" + out[-600:])
    return "R ok" in out


(lab / "inner.py").write_text(INNER)
print("== R_HOME", rhome, "lab", lab)
print(box(sys.executable, str(lab / "inner.py"), rlib, str(lab)))
r_ok()
sid = re.search(r"S-1-15-2-[\d-]+", subprocess.run(["icacls", str(lab)], capture_output=True, text=True).stdout)
print("== container", sid and sid.group(0))
if sid:
    # list and read attributes on each folder above R's library and the lab, that folder only
    for top in [Path(rlib), lab]:
        for d in list(top.parents):
            r = subprocess.run(["icacls", str(d), "/grant", f"*{sid.group(0)}:(RD,RA,X)"], capture_output=True, text=True)
            print("grant", d, "ok" if r.returncode == 0 else r.stdout + r.stderr)
    print(box(sys.executable, str(lab / "inner.py"), rlib, str(lab)))
    sys.exit(0 if r_ok() else 1)
sys.exit(1)
