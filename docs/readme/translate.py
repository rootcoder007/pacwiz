"""The README in other languages, translated by a model and checked by this script.

  OLLAMA_HOST=zeus:11434 python3 -I docs/readme/translate.py [MODEL] [LANG...]
  python3 -I docs/readme/translate.py --check     # which translations are behind README.md

Code blocks, inline code, URLs and HTML never reach the model: they are swapped for markers and
put back after, and a translation that loses or repeats a marker is refused, so commands, links
and numbers stay exactly as in English. Each file says which README.md it came from (its SHA-256)
and which model; README.md is the reference.
"""
import concurrent.futures as cf, hashlib, json, os, re, sys, urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "docs" / "readme"
LANGS = [  # (code, name in its own language, name in English)
    ("zh", "简体中文", "Simplified Chinese"), ("zh-TW", "繁體中文", "Traditional Chinese"), ("ja", "日本語", "Japanese"),
    ("ko", "한국어", "Korean"), ("tr", "Türkçe", "Turkish"), ("ru", "Русский", "Russian"), ("vi", "Tiếng Việt", "Vietnamese"),
    ("th", "ไทย", "Thai"), ("de", "Deutsch", "German"), ("es", "Español", "Spanish"), ("fr", "Français", "French"),
    ("uk", "Українська", "Ukrainian"), ("pl", "Polski", "Polish"), ("pt-BR", "Português (Brasil)", "Brazilian Portuguese"),
    ("ar", "العربية", "Arabic"), ("fa", "فارسی", "Persian"), ("id", "Bahasa Indonesia", "Indonesian"),
    ("it", "Italiano", "Italian"), ("el", "Ελληνικά", "Greek"), ("ml", "മലയാളം", "Malayalam"),
    ("ur-Latn", "Roman Urdu", "Urdu written in the Latin alphabet (Roman Urdu)"), ("ro", "Română", "Romanian"),
    ("bg", "Български", "Bulgarian"),
]
BAR_START, BAR_END = "<!-- languages -->", "<!-- /languages -->"


def bar(here):
    """The language bar; `here` is the code of the page it goes on ("en" for README.md)."""
    pre = "" if here == "en" else "../../"
    items = ["**English**" if here == "en" else f"[English]({pre}README.md)"]
    for code, name, _ in LANGS:
        link = f"docs/readme/README_{code}.md" if here == "en" else f"README_{code}.md"
        items.append(f"**{name}**" if code == here else f"[{name}]({link})")
    # a blank line on each side: GitHub renders Markdown inside an HTML block only then
    # <sub>: a size smaller than the text, so the bar does not crowd the name above it
    return f"{BAR_START}\n<div align=\"center\">\n\n<sub>{' · '.join(items)}</sub>\n\n</div>\n{BAR_END}\n"


def english():
    t = (ROOT / "README.md").read_text()
    # the bar and the blank line it brings (inserted before a line of its own)
    return re.sub(re.escape(BAR_START) + r".*?" + re.escape(BAR_END) + r"\n\n?", "", t, flags=re.S)


def digest(t):
    return hashlib.sha256(t.encode()).hexdigest()[:16]


# what must reach the reader exactly as written
KEEP = re.compile(
    r"```.*?```"                       # code blocks
    r"|<[^>\n]+>"                      # HTML tags
    r"|`[^`\n]+`"                      # inline code
    r"|\]\([^)\s]+\)"                  # link targets
    r"|https?://[^\s)>\]]+",           # bare URLs
    re.S)


def protect(t):
    kept = []
    def k(m):
        kept.append(m.group(0))
        return f"⟦{len(kept) - 1}⟧"
    return KEEP.sub(k, t), kept


def relink(s):
    """A kept piece as it must read from docs/readme/: relative links two folders up."""
    def fix(target):
        if re.match(r"(https?:|mailto:|#)", target):
            return ("../../README.md" + target) if target.startswith("#") else target
        return "../../" + target
    if s.startswith("]("):
        return "](" + fix(s[2:-1]) + ")"
    return re.sub(r'((?:src|srcset|href)=")([^"]+)"', lambda m: m.group(1) + fix(m.group(2)) + '"', s)


def ask(model, lang, text):
    host = os.environ.get("OLLAMA_HOST", "localhost:11434")
    host = host if host.startswith(("http://", "https://")) else "http://" + host
    if not host.startswith(("http://", "https://")):
        sys.exit(f"OLLAMA_HOST must be an http(s) address, not {host!r}")
    sys_prompt = (f"Translate the user's Markdown into {lang}. Keep the Markdown structure (headings, lists, tables, bold) "
                  "exactly. Markers like ⟦12⟧ stand for code, links and HTML: copy every marker exactly once, unchanged, "
                  "in the place it belongs. Keep product, command and package names (pacwiz, Claude Code, R, Python, "
                  "npm, CRAN...) in English. Reply with the translation only.")
    body = json.dumps({"model": model, "stream": False, "options": {"temperature": 0.2},
                       "messages": [{"role": "system", "content": sys_prompt}, {"role": "user", "content": text}]}).encode()
    req = urllib.request.Request(host + "/api/chat", body, {"Content-Type": "application/json"})
    for attempt in range(5):  # a server on the tailnet can drop out for a moment
        try:
            # nosemgrep: dynamic-urllib-use-detected -- an http(s) address, checked above
            with urllib.request.urlopen(req, timeout=600) as r:
                return json.loads(r.read())["message"]["content"].strip()
        except (OSError, ValueError) as e:
            if attempt == 4:
                raise
            import time
            time.sleep(10 * (attempt + 1))
    raise RuntimeError("unreachable: the last attempt returns or raises")


def sections(t):
    """Split at level-2 headings, so each request is one section."""
    parts = re.split(r"(?m)^(?=## )", t)
    return [p for p in parts if p.strip()]


def translate(model, code, name, lang, src):
    out = []
    for sec in sections(src):
        masked, kept = protect(sec)
        if not re.search(r"[A-Za-z]{3}", re.sub(r"⟦\d+⟧", "", masked)):
            got = masked  # nothing to translate (the header of images and badges)
        else:
            for attempt in range(3):
                got = ask(model, lang, masked)
                found = re.findall(r"⟦(\d+)⟧", got)
                if sorted(map(int, found)) == list(range(len(kept))):
                    break
            else:
                raise SystemExit(f"{code}: markers lost in a section after 3 tries; nothing written")
        out.append(re.sub(r"⟦(\d+)⟧", lambda m: relink(kept[int(m.group(1))]), got).rstrip() + "\n")
    head = (f"{bar(code)}\n> {name}: translated from [README.md](../../README.md) by a model ({model}) and checked by "
            f"[translate.py](translate.py); README.md is the reference. <!-- source {digest(src)} -->\n\n")
    (OUT / f"README_{code}.md").write_text(head + "\n".join(out))
    return code


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    src = english()
    if "--check" in sys.argv:
        stale = [c for c, _, _ in LANGS if f"<!-- source {digest(src)} -->" not in
                 ((OUT / f"README_{c}.md").read_text() if (OUT / f"README_{c}.md").exists() else "")]
        print("behind README.md:", " ".join(stale) or "none")
        sys.exit(1 if stale else 0)
    model = args[0] if args else "gpt-oss:120b-cloud"
    want = set(args[1:])
    # named languages always; otherwise only those behind README.md
    current = lambda c: f"<!-- source {digest(src)} -->" in ((OUT / f"README_{c}.md").read_text() if (OUT / f"README_{c}.md").exists() else "")
    todo = [l for l in LANGS if (l[0] in want) if want] or [l for l in LANGS if not want and not current(l[0])]
    OUT.mkdir(parents=True, exist_ok=True)
    with cf.ThreadPoolExecutor(3) as ex:
        for f in cf.as_completed([ex.submit(translate, model, c, n, l, src) for c, n, l in todo]):
            print("done", f.result(), flush=True)
    # the bar on the English README, once
    readme = ROOT / "README.md"
    t = readme.read_text()
    if BAR_START not in t:
        lines = t.split("\n")
        i = next(k for k, l in enumerate(lines) if l.startswith("[![CI]"))
        lines.insert(i, bar("en"))
        readme.write_text("\n".join(lines))


if __name__ == "__main__":
    main()
