"""Statistics for the benchmarks, in plain Python so the method can be read: no SciPy.

- Timings: each case runs n times, interleaved round by round with the cases it is compared to
  (so drift in the machine falls on all of them alike). Per run: wall time, CPU time (user + system,
  from the kernel's rusage of the child) and peak memory (max RSS); energy from RAPL where the CPU
  exposes it to this user.
- Summaries: median with a 95% bootstrap confidence interval (percentile, 4000 resamples, fixed
  seed), and the interquartile range.
- Comparisons of two cases: the ratio of medians with a bootstrap 95% CI; a two-sided Mann-Whitney U
  test (exact by enumeration when the samples are small, normal approximation with tie correction
  otherwise); Cliff's delta as the effect size; Holm's correction across the comparisons of a table.
- Paired comparisons (the same question to two agents): the exact McNemar test for right/wrong, and
  the Wilcoxon signed-rank test for times.
- Proportions: Wilson 95% intervals.

  python3 -I bench/stats.py --test        checks every function against values worked out by hand
"""
import itertools, math, os, platform, random, statistics, subprocess, sys, time

SEED = 20261209
B = 4000


def boot_ci(xs, stat=statistics.median, b=B, seed=SEED):
    r = random.Random(seed)
    n = len(xs)
    reps = sorted(stat([xs[r.randrange(n)] for _ in range(n)]) for _ in range(b))
    return reps[int(0.025 * b)], reps[int(0.975 * b) - 1]


def describe(xs):
    xs = sorted(xs)
    q = statistics.quantiles(xs, n=4) if len(xs) >= 2 else [xs[0]] * 3
    lo, hi = boot_ci(xs) if len(xs) >= 3 else (xs[0], xs[-1])
    return {"n": len(xs), "median": statistics.median(xs), "ci": (lo, hi), "iqr": (q[0], q[2]),
            "mean": statistics.fmean(xs), "sd": statistics.stdev(xs) if len(xs) > 1 else 0.0}


def ratio_ci(a, b, seed=SEED):
    """Median of a over median of b, with a bootstrap 95% CI (a and b resampled independently)."""
    r = random.Random(seed)
    reps = []
    for _ in range(B):
        ra = statistics.median([a[r.randrange(len(a))] for _ in a])
        rb = statistics.median([b[r.randrange(len(b))] for _ in b])
        reps.append(ra / rb if rb else float("inf"))
    reps.sort()
    return statistics.median(a) / statistics.median(b), (reps[int(0.025 * B)], reps[int(0.975 * B) - 1])


def _ranks(v):
    order = sorted(range(len(v)), key=lambda i: v[i])
    r = [0.0] * len(v)
    i = 0
    while i < len(v):
        j = i
        while j + 1 < len(v) and v[order[j + 1]] == v[order[i]]:
            j += 1
        for k in range(i, j + 1):
            r[order[k]] = (i + j) / 2 + 1
        i = j + 1
    return r


def mann_whitney(a, b):
    """U for a, and the two-sided p: exact when the samples are small, else normal with ties."""
    n1, n2 = len(a), len(b)
    allv = list(a) + list(b)
    r = _ranks(allv)
    u = sum(r[:n1]) - n1 * (n1 + 1) / 2
    if math.comb(n1 + n2, n1) <= 200_000:
        obs = abs(u - n1 * n2 / 2)
        hits = tot = 0
        for idx in itertools.combinations(range(n1 + n2), n1):
            uu = sum(r[i] for i in idx) - n1 * (n1 + 1) / 2
            tot += 1
            hits += abs(uu - n1 * n2 / 2) >= obs - 1e-9
        return u, hits / tot
    from collections import Counter
    t = sum(c ** 3 - c for c in Counter(allv).values())
    n = n1 + n2
    sd = math.sqrt(n1 * n2 / 12 * ((n + 1) - t / (n * (n - 1))))
    if sd == 0:
        return u, 1.0
    z = (abs(u - n1 * n2 / 2) - 0.5) / sd
    return u, math.erfc(max(z, 0) / math.sqrt(2))


def min_p(n1, n2):
    """The smallest two-sided p a Mann-Whitney test of samples this size can give."""
    return 2 / math.comb(n1 + n2, n1)


def cliffs_delta(a, b):
    """P(a > b) - P(a < b): -1 when every a is below every b."""
    gt = sum(x > y for x in a for y in b)
    lt = sum(x < y for x in a for y in b)
    return (gt - lt) / (len(a) * len(b))


def holm(ps):
    """Holm-adjusted p values, in the order given."""
    m = len(ps)
    order = sorted(range(m), key=lambda i: ps[i])
    adj = [0.0] * m
    run = 0.0
    for k, i in enumerate(order):
        run = max(run, min(1.0, (m - k) * ps[i]))
        adj[i] = run
    return adj


def wilson(k, n, z=1.959963984540054):
    if n == 0:
        return (0.0, 1.0)
    p = k / n
    d = 1 + z * z / n
    c = (p + z * z / (2 * n)) / d
    h = z * math.sqrt(p * (1 - p) / n + z * z / (4 * n * n)) / d
    return (max(0.0, c - h), min(1.0, c + h))


def mcnemar_exact(b, c):
    """Two-sided exact McNemar p: b = right only for the first, c = right only for the second."""
    n = b + c
    if n == 0:
        return 1.0
    k = min(b, c)
    return min(1.0, 2 * sum(math.comb(n, i) for i in range(k + 1)) / 2 ** n)


def wilcoxon(a, b):
    """Two-sided signed-rank p for paired samples (zero differences dropped): exact for n <= 20."""
    d = [x - y for x, y in zip(a, b) if x != y]
    n = len(d)
    if n == 0:
        return 1.0
    r = _ranks([abs(x) for x in d])
    wplus = sum(ri for ri, x in zip(r, d) if x > 0)
    if n <= 20:
        tot = sum(r)
        mu = tot / 2
        obs = abs(wplus - mu)
        hits = 0
        for signs in itertools.product((0, 1), repeat=n):
            w = sum(ri for ri, s in zip(r, signs) if s)
            hits += abs(w - mu) >= obs - 1e-9
        return hits / 2 ** n
    mu = n * (n + 1) / 4
    sd = math.sqrt(n * (n + 1) * (2 * n + 1) / 24)
    z = (abs(wplus - mu) - 0.5) / sd
    return math.erfc(max(z, 0) / math.sqrt(2))


def _read(p):
    with open(p) as f:
        return f.read()


def _rapl():
    try:
        return int(_read("/sys/class/powercap/intel-rapl:0/energy_uj"))
    except (OSError, ValueError):
        return None


def run_once(cmd, env=None, cwd=None, timeout=900):
    """One run, measured from the kernel's accounting of that child alone (os.wait4): wall
    seconds, CPU seconds (user + system, the child and the descendants it waited for), peak RSS in
    MiB, joules (None where RAPL cannot be read), exit code, output."""
    import threading
    e0 = _rapl()
    t = time.perf_counter()
    p = subprocess.Popen(cmd, env={**os.environ, **(env or {})}, cwd=cwd,
                         stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    killer = threading.Timer(timeout, p.kill)
    killer.start()
    out = p.stdout.read().decode(errors="replace")
    _, status, ru = os.wait4(p.pid, 0)
    killer.cancel()
    p.returncode = os.waitstatus_to_exitcode(status)
    wall = time.perf_counter() - t
    e1 = _rapl()
    joules = (e1 - e0) / 1e6 if e0 is not None and e1 is not None and e1 >= e0 else None
    # ru_maxrss: KiB on Linux, bytes on macOS
    rss = ru.ru_maxrss / (1024 * 1024) if sys.platform == "darwin" else ru.ru_maxrss / 1024
    return {"wall": wall, "cpu": ru.ru_utime + ru.ru_stime, "rss": rss, "joules": joules,
            "rc": p.returncode, "out": out}


def measure(cases, n, env=None, cwd=None, after=None):
    """cases: {name: argv}. Each runs n times, round by round in a shuffled order (drift falls on
    all alike); after() runs after every run (to delete what the run made). Returns {name: {"wall": [...], "cpu": [...], "rss": [...], "joules": [...],
    "error": str or None}}; a case that fails once stops and says why."""
    res = {k: {"wall": [], "cpu": [], "rss": [], "joules": [], "error": None} for k in cases}
    rng = random.Random(SEED)
    for _ in range(n):
        order = list(cases)
        rng.shuffle(order)
        for k in order:
            if res[k]["error"]:
                continue
            c = cases[k]
            # a case may be a function giving (argv, env) afresh for each run (an empty library...)
            argv, e2 = c() if callable(c) else (c, None)
            r = run_once(argv, {**(env or {}), **(e2 or {})}, cwd)
            if after:
                after()
            if r["rc"] != 0:
                res[k]["error"] = r["out"].strip()[-200:] or f"exit {r['rc']}"
                continue
            for f in ("wall", "cpu", "rss"):
                res[k][f].append(r[f])
            if r["joules"] is not None:
                res[k]["joules"].append(r["joules"])
    return res


def machine():
    """What the numbers were measured on."""
    m = {"os": f"{platform.system()} {platform.release()}", "arch": platform.machine(),
         "logical CPUs": os.cpu_count(), "python": platform.python_version()}
    try:
        info = _read("/proc/cpuinfo")
        m["cpu"] = next((l.split(":", 1)[1].strip() for l in info.splitlines() if l.startswith("model name")), "?")
        mem = _read("/proc/meminfo").split("\n")[0].split()[1]
        m["memory"] = f"{int(mem) / 1048576:.1f} GiB"
        gov = "/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor"
        if os.path.exists(gov):
            m["frequency governor"] = _read(gov).strip()
    except OSError as e:
        # not Linux, or /proc not readable: the machine is described without these
        m["cpu details"] = f"not readable ({e.strerror})"
    if sys.platform == "darwin":
        for k, key in [("cpu", "machdep.cpu.brand_string"), ("memory", "hw.memsize")]:
            v = subprocess.run(["sysctl", "-n", key], capture_output=True, text=True).stdout.strip()
            m[k] = f"{int(v) / 2**30:.1f} GiB" if k == "memory" and v.isdigit() else v
    if os.environ.get("ImageOS"):
        m["runner image"] = f"{os.environ.get('ImageOS')} {os.environ.get('ImageVersion', '')}".strip()
    m["energy counter"] = "RAPL readable" if _rapl() is not None else "not readable here (joules not reported)"
    return m


def fmt_ci(d, scale=1000, unit="ms", digits=0):
    f = f"{{:.{digits}f}}"
    return f"{f.format(d['median'] * scale)} {unit} [{f.format(d['ci'][0] * scale)}, {f.format(d['ci'][1] * scale)}]"


def _test():
    # Wilson: 24 of 24 has lower bound 0.8621 (Wilson 1927 formula, worked by hand)
    lo, hi = wilson(24, 24)
    assert abs(lo - 0.8621) < 1e-3 and hi == 1.0, (lo, hi)
    lo, hi = wilson(8, 11)
    assert abs(lo - 0.4344) < 1e-3 and abs(hi - 0.9025) < 1e-3, (lo, hi)
    # McNemar exact: 0 vs 3 discordant pairs: 2 * (1/2)^3 = 0.25
    assert abs(mcnemar_exact(0, 3) - 0.25) < 1e-12
    assert abs(mcnemar_exact(0, 5) - 0.0625) < 1e-12
    assert mcnemar_exact(2, 2) == 1.0
    # Mann-Whitney exact: complete separation of 3 and 3 gives U = 0 and p = 2/20 = 0.1
    u, p = mann_whitney([1, 2, 3], [4, 5, 6])
    assert u == 0 and abs(p - 0.1) < 1e-12, (u, p)
    u, p = mann_whitney([1, 2, 3, 4, 5], [1, 2, 3, 4, 5])
    assert p == 1.0
    # Cliff's delta: complete separation is -1 and +1
    assert abs(min_p(3, 3) - 0.1) < 1e-12 and min_p(8, 8) < 0.001
    assert cliffs_delta([1, 2], [3, 4]) == -1 and cliffs_delta([3, 4], [1, 2]) == 1
    # Holm: (0.01, 0.04, 0.03) -> (0.03, 0.06, 0.06)
    assert [round(x, 10) for x in holm([0.01, 0.04, 0.03])] == [0.03, 0.06, 0.06]
    # Wilcoxon exact: 6 pairs all in one direction: p = 2 / 2^6 = 0.03125
    assert abs(wilcoxon([2, 3, 4, 5, 6, 7], [1, 1, 1, 1, 1, 1]) - 0.03125) < 1e-12
    # bootstrap CI holds the median of a tight sample
    d = describe([10.0, 10.1, 9.9, 10.05, 9.95, 10.0, 10.02])
    assert d["ci"][0] <= d["median"] <= d["ci"][1]
    r, (lo, hi) = ratio_ci([2.0] * 9, [1.0] * 9)
    assert r == 2.0 and lo == hi == 2.0
    print("stats self-test: all passed")


if __name__ == "__main__" and "--test" in sys.argv:
    _test()
