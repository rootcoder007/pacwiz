"""The accuracy results with their uncertainty: each agent's share right with a Wilson 95% interval,
pacwiz against each other agent on the same questions (exact McNemar test for right/wrong,
Wilcoxon signed-rank for time per question, Holm-corrected), and time per question as a median with
a bootstrap 95% CI. From the recorded results only: no model is called.

  python3 -I bench/accuracy/summary.py > bench/out/accuracy.md
"""
import glob, json, os, sys

# bench/stats.py, the methods every benchmark shares
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import stats  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
NAMES = {"pw": "pacwiz", "cc": "Claude Code", "hm": "Hermes", "cx": "Codex"}


def main():

    rows = []
    for f in sorted(glob.glob(os.path.join(HERE, "results*.jsonl"))):
        rnd = os.path.basename(f).removeprefix("results").removesuffix(".jsonl")
        with open(f) as fh:
            rows += [dict(json.loads(l), round=rnd) for l in fh if l.strip()]

    by = {}  # (round, id) -> {agent: row}
    for r in rows:
        by.setdefault((r["round"], r["id"]), {})[r["agent"]] = r
    qs = sorted(k for k, v in by.items() if all(a in v for a in NAMES))
    agents = list(NAMES)

    out = ["## Answer accuracy, with its uncertainty (bench/accuracy, bench/accuracy/summary.py)", "",
           f"{len(qs)} questions answered by all four agents on the same model, one try each. Intervals are 95%: "
           "Wilson for shares, bootstrap (4000 resamples) for medians. pacwiz is compared with each agent on the same "
           "questions: an exact McNemar test for right and wrong, a Wilcoxon signed-rank test for time; p values "
           "are Holm-corrected across the three comparisons of each column.", "",
           "| agent | right | share [95% CI] | median time per question [95% CI] |", "|---|---|---|---|"]
    for a in agents:
        k = sum(by[q][a]["ok"] for q in qs)
        lo, hi = stats.wilson(k, len(qs))
        t = stats.describe([by[q][a]["secs"] for q in qs])
        out.append(f"| {NAMES[a]} | {k} of {len(qs)} | {k / len(qs):.0%} [{lo:.0%}, {hi:.0%}] | "
                   f"{t['median']:.1f} s [{t['ci'][0]:.1f}, {t['ci'][1]:.1f}] |")

    others = [a for a in agents if a != "pw"]
    pm, pt, lines = [], [], []
    for a in others:
        b = sum(by[q]["pw"]["ok"] and not by[q][a]["ok"] for q in qs)   # pacwiz right, other wrong
        c = sum(by[q][a]["ok"] and not by[q]["pw"]["ok"] for q in qs)
        pm.append(stats.mcnemar_exact(b, c))
        pt.append(stats.wilcoxon([by[q]["pw"]["secs"] for q in qs], [by[q][a]["secs"] for q in qs]))
        r, (lo, hi) = stats.ratio_ci([by[q]["pw"]["secs"] for q in qs], [by[q][a]["secs"] for q in qs])
        lines.append((a, b, c, r, lo, hi))
    hm, ht = stats.holm(pm), stats.holm(pt)
    out += ["", "| pacwiz against | only pacwiz right | only the other right | McNemar p (Holm) | "
            + "pacwiz time / its time [95% CI] | Wilcoxon p (Holm) |", "|---|---|---|---|---|---|"]
    for (a, b, c, r, lo, hi), p1, p2 in zip(lines, hm, ht):
        out.append(f"| {NAMES[a]} | {b} | {c} | {p1:.3g} | {r:.2f} [{lo:.2f}, {hi:.2f}] | {p2:.3g} |")
    out += ["", "Reading it: a p value above 0.05 means these questions cannot tell the two apart; it is "
            + "not evidence that they are equal. With every leader right on every question, accuracy here "
            + "has reached its ceiling, and harder questions are needed to separate them.", ""]
    # the nightly CI run: pacwiz alone, on Ollama's cloud API (bench.yml)
    ci = [r for r in rows if r["round"] == "-ci" and r["agent"] == "pw"]
    if ci:
        k = sum(r["ok"] for r in ci)
        lo, hi = stats.wilson(k, len(ci))
        t = stats.describe([r["secs"] for r in ci])
        out += ["### Tonight's run on CI (pacwiz only, Ollama's cloud API)", "",
                f"{k} of {len(ci)} right, {k / len(ci):.0%} [{lo:.0%}, {hi:.0%}]; median time per question "
                + f"{t['median']:.1f} s [{t['ci'][0]:.1f}, {t['ci'][1]:.1f}].", ""]
        wrong = [r for r in ci if not r["ok"]]
        if wrong:
            out += ["Wrong: " + ", ".join(f"{r['id']} (got {r['got']!s}, right {r['truth']})" for r in wrong), ""]
    print("\n".join(out))


if __name__ == "__main__":
    main()
