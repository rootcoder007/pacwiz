#!/usr/bin/env python3
"""Same questions, same model (Ollama cloud on zeus), four agent harnesses.
usage: run.py [--agents cc,cx,hm,pw] [--only id,id] [--out results.jsonl]
CI (bench.yml, nightly): PACWIZ_BIN=path OLLAMA_API_KEY=... run.py --agents pw --out results-ci.jsonl"""
import json, os, re, shutil, subprocess, sys, threading, time

E = os.path.dirname(os.path.abspath(__file__))
M = "deepseek-v4.1-flash:cloud"
TAIL = ("\n\nWork it out by running code; do not guess. "
        "End your reply with a final line of the form ANSWER: <value>")
URL = "http://127.0.0.1:11435"
SB = f"""(version 1)(allow default)
(deny file-write*)
(allow file-write* (subpath "{E}") (subpath "/private/tmp") (subpath "/private/var/folders")
  (literal "/dev/null") (literal "/dev/tty") (regex #"^/dev/ttys"))
(deny network-outbound)
(allow network-outbound (remote ip "localhost:*") (remote unix-socket))"""
HM = SB.replace('(subpath "/private/tmp")', '(subpath "/private/tmp") (subpath "%s")' % os.path.expanduser("~/.hermes"))


SRC, FILES, PWFLAG = E, ["data.csv"], "--data data.csv"


def wd(agent, qid):
    d = os.path.join(E, "w", agent, qid)
    shutil.rmtree(d, ignore_errors=True)
    os.makedirs(d)
    for f in FILES:
        shutil.copy(os.path.join(SRC, f), d)
    return d


def cmd(agent, q, d):
    p = q + TAIL
    env = dict(os.environ)
    env.pop("CLAUDE_CODE_MESSAGING_TOKEN", None)
    if agent == "cc":
        env.update(CLAUDE_CONFIG_DIR=f"{E}/home/cc", ANTHROPIC_BASE_URL=URL,
                   ANTHROPIC_AUTH_TOKEN="ollama", ANTHROPIC_API_KEY="")
        return ["claude", "-p", "--model", M, "--allowedTools", "Bash(Rscript:*)",
                "Bash(python3:*)", "Read", "Write", "--", p], env, d
    if agent == "cx":
        env.update(CODEX_HOME=f"{E}/home/cx", CODEX_OSS_BASE_URL=URL + "/v1")
        return ["codex", "exec", "--oss", "--local-provider", "ollama", "-m", M,
                "--skip-git-repo-check", "-s", "workspace-write", p], env, d
    if agent == "hm":
        # Hermes's own home and config: Mac Ollama, same cloud model (its configured default)
        return ["sandbox-exec", "-p", HM, "hermes", "-m", M, "-z", p], env, d
    if agent == "pw" and os.environ.get("PACWIZ_BIN"):
        # CI: this machine's pacwiz, against Ollama's cloud API (OLLAMA_API_KEY) and the same model
        env.update(PACWIZ_HOME=os.path.join(E, "home", "pw"), PACWIZ_APPROVALS="off")
        cloud = os.environ.get("BENCH_CLOUD_MODEL", M.removesuffix(":cloud"))
        return [os.environ["PACWIZ_BIN"], "aye", "-m", f"ollama-cloud:{cloud}", *PWFLAG.split(), "-q", p], env, d
    if agent == "pw":
        # pacwiz runs on zeus against the same Ollama; the remote dir gets the same data.csv
        rd = f"/tmp/pweval/{os.path.basename(d)}"
        sh = (f"rm -rf {rd} && mkdir -p {rd} && cp {' '.join('/tmp/evq/' + f for f in FILES)} {rd}/ && cd {rd} && "
              f"PACWIZ_HOME=/tmp/pweval/home /mnt/nvme/work/pacwiz/core/target/release/pacwiz "
              f"aye -m ollama:{M} {PWFLAG} -q \"$(cat)\"")
        return ["ssh", "zeus", sh], env, d
    raise ValueError(f"unknown agent {agent!r}")


def answer(out):
    m = re.findall(r"ANSWER:\s*\**\s*(.+)", out)
    return m[-1].strip().strip("*`. ") if m else None


def right(got, truth):
    if got is None:
        return False
    try:
        t = float(truth)
        n = re.findall(r"-?\d[\d,]*\.?\d*(?:[eE]-?\d+)?", got)
        if not n:
            return False
        g = float(n[0].replace(",", ""))
        k = len(truth.split(".")[1]) if "." in truth else 0
        return abs(g - t) <= 1.01 * 10 ** -k if k else g == t
    except ValueError:
        return truth.lower() in got.lower()


def one(agent, x, out, lock):
    d = wd(agent, x["id"])
    argv, env, cwd = cmd(agent, x["q"], d)
    t0 = time.time()
    try:
        r = subprocess.run(argv, env=env, cwd=cwd, capture_output=True, text=True, timeout=600,
                           input=(x["q"] + TAIL) if agent == "pw" and not os.environ.get("PACWIZ_BIN") else "")
        txt, code = r.stdout + "\n" + r.stderr[-2000:], r.returncode
    except subprocess.TimeoutExpired:
        txt, code = "TIMEOUT", -1
    s = round(time.time() - t0, 1)
    got = answer(txt)
    rec = dict(agent=agent, id=x["id"], truth=x["a"], got=got, ok=right(got, x["a"]),
               secs=s, code=code)
    with open(os.path.join(d, "out.txt"), "w") as f:
        f.write(txt)
    with lock:
        out.write(json.dumps(rec) + "\n")
        out.flush()
        print(agent, x["id"], "ok" if rec["ok"] else "WRONG", got, f"({x['a']})", s, flush=True)


def main():
    a = dict(zip(sys.argv[1::2], sys.argv[2::2]))
    agents = a.get("--agents", "cc,cx,hm,pw").split(",")
    global SRC, FILES, PWFLAG
    if "--files" in a:
        SRC = a["--files"]
        FILES = sorted(os.listdir(SRC))
        PWFLAG = "--here"
    with open(os.path.join(E, a.get("--qs", "qs.json"))) as f:
        qs = json.load(f)
    if "--only" in a:
        keep = a["--only"].split(",")
        qs = [x for x in qs if x["id"] in keep]
    lock = threading.Lock()
    with open(os.path.join(E, a.get("--out", "results.jsonl")), "a") as out:
        ts = [threading.Thread(target=lambda ag=ag: [one(ag, x, out, lock) for x in qs])
              for ag in agents]
        [t.start() for t in ts]
        [t.join() for t in ts]


if __name__ == "__main__":
    main()
