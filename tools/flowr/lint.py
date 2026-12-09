"""flowR's linter over the R code, against the findings already reviewed.

  python3 -I tools/flowr/lint.py FLOWR_DIR [R_DIR...]      (default R_DIR: r/R)

FLOWR_DIR holds node_modules/@eagleoutice/flowr (npm ci in tools/flowr). Each finding of the rules
below is compared with tools/flowr/reviewed.tsv: rule, file, the exact source line (trimmed), and why
it is not a problem. A finding not listed fails the run, so a new one is looked at before it lands.
Matching on the line's text, not its number, keeps the list right when other lines move.
"""
import json, pathlib, subprocess, sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
# security and correctness; flowR's unused-definitions, network-functions and roxygen rules are
# left out: in a package, exported functions look unused and file.exists counts as network
RULES = ["unescaped-arguments", "secret-exfiltration", "problematic-inputs", "undefined-symbol",
         "deprecated-functions", "file-path-validity", "absolute-file-paths", "seeded-randomness",
         "dataframe-access-validation", "naming-convention"]


def reviewed():
    out = set()
    p = ROOT / "tools" / "flowr" / "reviewed.tsv"
    for line in p.read_text().splitlines() if p.exists() else []:
        if line.strip() and not line.startswith("#"):
            rule, f, src, _why = line.split("\t", 3)
            out.add((rule, f, src))
    return out


def lint(flowr, f):
    cli = pathlib.Path(flowr) / "node_modules" / "@eagleoutice" / "flowr" / "cli" / "flowr.js"
    r = subprocess.run(["node", str(cli), "--no-ansi", "-e", f":query* @linter file://{f}"],
                       capture_output=True, text=True, timeout=900)
    t = r.stdout
    if "{" not in t:
        raise SystemExit(f"flowR gave no result for {f}: {r.stderr[-500:]}")
    return json.loads(t[t.index("{"): t.rindex("}") + 1])["linter"]["results"]


def main():
    flowr, dirs = sys.argv[1], sys.argv[2:] or ["r/R"]
    ok = reviewed()
    new, seen = [], 0
    for d in dirs:
        for f in sorted((ROOT / d).glob("*.R")):
            src = f.read_text().splitlines()
            rel = str(f.relative_to(ROOT))
            res = lint(flowr, f)
            for rule in RULES:
                for x in res.get(rule, {}).get("results", []):
                    line = x.get("loc", [0])[0]
                    text = src[line - 1].strip() if 0 < line <= len(src) else ""
                    seen += 1
                    if (rule, rel, text) not in ok:
                        new.append(f"{rule}\t{rel}\t{text}\t(line {line}, {x.get('certainty', '?')}): "
                                   + json.dumps({k: v for k, v in x.items() if k not in ('loc', 'quickFix', 'involvedId')})[:200])
    print(f"flowR: {seen} findings in the checked rules, {len(new)} not reviewed")
    for n in new:
        print("NEW", n)
    sys.exit(1 if new else 0)


if __name__ == "__main__":
    main()
