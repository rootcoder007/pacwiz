r"""Windows sandbox probe (run by .github/workflows/winprobe.yml, by hand only).

Why R fails in the app container and what would let it start there. R turns a path into its
full form with GetFinalPathNameByHandleW (VOLUME_NAME_DOS) and falls back to GetLongPathNameW,
which looks at every folder above the path, from the drive root down.

Round 1 (12-08) showed both fail inside the container (error 5), and that listing C:\ stays
refused even after icacls grants the container list access there. This round asks:
- do the other GetFinalPathNameByHandleW forms (GUID, NT) work, so only the drive-letter
  mapping is refused?
- does a drive letter whose root is R's own folder (subst) let R start, since then no folder
  above R's needs to be listed?
usage: python winprobe.py PACWIZ_EXE
"""
import json, os, re, string, subprocess, sys, tempfile
from pathlib import Path

B = sys.argv[1]
lab = Path(tempfile.mkdtemp(prefix="probe-"))
rhome = subprocess.run(["Rscript", "-e", "cat(R.home())"], capture_output=True, text=True).stdout.strip()
env = dict(os.environ, PACWIZ_HOME=str(lab / "home"))
pol = json.dumps({"write": [str(lab)], "net": False})

INNER = r'''
import ctypes, os, sys
from ctypes import wintypes as w
k = ctypes.WinDLL("kernel32", use_last_error=True)
k.CreateFileW.restype = w.HANDLE
BAD = w.HANDLE(-1).value
def final(p):
    h = k.CreateFileW(p, 0, 7, None, 3, 0x02000000, None)
    if h in (None, BAD):
        return "CreateFileW error %d" % ctypes.get_last_error()
    out = []
    for name, flag in [("DOS", 0), ("GUID", 1), ("NT", 2)]:
        buf = ctypes.create_unicode_buffer(1024)
        n = k.GetFinalPathNameByHandleW(h, buf, 1024, flag)
        out.append("%s=%s" % (name, buf.value if n else "error %d" % ctypes.get_last_error()))
    k.CloseHandle(h)
    return " ".join(out)
def long(p):
    buf = ctypes.create_unicode_buffer(1024)
    n = k.GetLongPathNameW(p, buf, 1024)
    return buf.value if n else "error %d" % ctypes.get_last_error()
for p in sys.argv[1:]:
    print(p, "| final:", final(p), "| long:", long(p))
    try:
        os.listdir(os.path.splitdrive(p)[0] + "\\"); print("  list root of", p, "ok")
    except OSError as e:
        print("  list root of", p, "error", e.winerror)
'''


def box(*argv):
    r = subprocess.run([B, "__sandbox", pol, "--", *argv], capture_output=True, text=True, env=env, cwd=lab)
    return (r.stdout + r.stderr).strip()


def r_ok(rscript="Rscript"):
    out = box(rscript, "-e", "library(stats); cat('R ok', R.home())")
    print("R in the sandbox via", rscript, ":", "works " + out[out.find("R ok"):] if "R ok" in out else "fails\n" + out[-500:])
    return "R ok" in out


(lab / "inner.py").write_text(INNER)
print("== R_HOME", rhome, "lab", lab)
r_ok()  # grants R's own folder (tree) to the container, as pacwiz does
print("== icacls C:\\")
print(subprocess.run(["icacls", "C:\\"], capture_output=True, text=True).stdout)
print("== the three path forms, inside")
print(box(sys.executable, str(lab / "inner.py"), str(Path(rhome) / "library"), str(lab)))

# a drive letter whose root is R's folder
free = next(d for d in reversed(string.ascii_uppercase) if not Path(f"{d}:\\").exists())
r = subprocess.run(["subst", f"{free}:", rhome], capture_output=True, text=True)
print(f"== subst {free}: {rhome}", "ok" if r.returncode == 0 else r.stdout + r.stderr)
print(box(sys.executable, str(lab / "inner.py"), f"{free}:\\library", f"{free}:\\library\\compiler"))
ok = r_ok(f"{free}:\\bin\\Rscript.exe")
subprocess.run(["subst", f"{free}:", "/d"])
sys.exit(0 if ok else 1)
