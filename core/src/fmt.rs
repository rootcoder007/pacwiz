//! How pacwiz output looks in a terminal: answers (Markdown) with headings, bold, inline code and
//! framed code blocks; tool steps as aligned lines; a status rule after each answer. Plain text
//! when the output is not a terminal or NO_COLOR is set, so pipes and logs stay clean.

use std::io::IsTerminal;

const RED: &str = "\x1b[38;2;224;83;58m";
const CREAM: &str = "\x1b[38;2;232;214;170m";
const GREEN: &str = "\x1b[38;2;126;198;124m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const OFF: &str = "\x1b[0m";

/// Colour on stdout (for answers) or stderr (for everything else).
pub fn color(stdout: bool) -> bool {
    std::env::var_os("NO_COLOR").is_none()
        && if stdout {
            std::io::stdout().is_terminal()
        } else {
            std::io::stderr().is_terminal()
        }
}

fn paint(c: bool, code: &str, s: &str) -> String {
    if c {
        format!("{code}{s}{OFF}")
    } else {
        s.to_string()
    }
}

/// `**bold**` and `` `code` `` inside one line.
fn inline(c: bool, l: &str) -> String {
    if !c {
        return l.replace("**", "");
    }
    let mut out = String::new();
    let (mut bold, mut code) = (false, false);
    let mut it = l.chars().peekable();
    while let Some(ch) = it.next() {
        if ch == '`' {
            code = !code;
            out.push_str(if code { CREAM } else { OFF });
            if !code && bold {
                out.push_str(BOLD);
            }
        } else if ch == '*' && it.peek() == Some(&'*') && !code {
            it.next();
            bold = !bold;
            out.push_str(if bold { BOLD } else { OFF });
        } else {
            out.push(ch);
        }
    }
    if bold || code {
        out.push_str(OFF);
    }
    out
}

/// An answer for the terminal: headings, bullets, bold, inline code, code blocks in a frame.
pub fn answer(text: &str, c: bool) -> String {
    // no control characters from a model or a page reach the terminal
    let text = &crate::guard::term(text);
    let mut out = vec![];
    let mut fence: Option<String> = None;
    for l in text.trim().lines() {
        let t = l.trim_start();
        if let Some(lang) = t.strip_prefix("```") {
            if fence.is_some() {
                fence = None;
                out.push(paint(c, DIM, "  └────"));
            } else {
                let lang = lang.trim();
                fence = Some(lang.to_string());
                out.push(paint(
                    c,
                    DIM,
                    &format!("  ┌─ {}", if lang.is_empty() { "code" } else { lang }),
                ));
            }
            continue;
        }
        if fence.is_some() {
            out.push(format!("{} {}", paint(c, DIM, "  │"), paint(c, CREAM, l)));
            continue;
        }
        let h = t.trim_start_matches('#');
        if t.starts_with('#') && h.starts_with(' ') {
            out.push(paint(c, &format!("{BOLD}{RED}"), h.trim()));
        } else if let Some(b) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")) {
            let ind = " ".repeat(l.len() - t.len());
            out.push(format!("{ind}  {} {}", paint(c, RED, "•"), inline(c, b)));
        } else {
            out.push(inline(c, l));
        }
    }
    out.join("\n")
}

/// One tool step: ✓ or ✗, the tool, its time, what it was given.
pub fn step(ok: bool, tool: &str, secs: f64, brief: &str, c: bool) -> String {
    let mark = if ok {
        paint(c, GREEN, "✓")
    } else {
        paint(c, RED, "✗")
    };
    format!(
        "  {mark} {} {} {}",
        paint(c, BOLD, &format!("{tool:<10}")),
        paint(c, DIM, &format!("{secs:>6.1}s")),
        paint(c, DIM, brief)
    )
}

/// The first line of a run: bold in the brand red.
pub fn head(s: &str, c: bool) -> String {
    paint(c, &format!("{BOLD}{RED}"), s)
}

/// A side note under the head line: dim, indented.
pub fn note(s: &str, c: bool) -> String {
    paint(c, DIM, &format!("  {s}"))
}

/// The rule after an answer: steps, tokens, time, then the rest (model, lab, switches).
pub fn status(steps: usize, tin: u64, tout: u64, secs: f64, rest: &str, c: bool) -> String {
    let parts = format!("{steps} steps · {tin} in / {tout} out tokens · {secs:.1}s · {rest}");
    paint(c, DIM, &format!("  ── {parts}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn odd_markdown_never_panics_or_leaks_codes() {
        for t in [
            "```r
unclosed fence",
            "**bold `code** still`",
            "*",
            "**",
            "#nospace",
            "# ",
            "- ",
            "  - nested",
            "é **ü** `ß` 中文",
            "```
```
```",
        ] {
            let c = answer(t, true);
            assert!(c.matches("\x1b[0m").count() <= c.matches('\x1b').count());
            assert!(!answer(t, false).contains('\x1b'), "{t:?}");
        }
        assert!(
            answer("**open", true).ends_with(OFF),
            "an open bold is closed"
        );
    }

    #[test]
    fn plain_output_has_no_codes() {
        let a = "## Result\nThe median is **19.2**.\n- one\n```r\nmedian(x)\n```";
        let p = answer(a, false);
        assert!(!p.contains('\x1b'));
        assert!(p.contains("Result") && p.contains("The median is 19.2.") && p.contains("• one"));
        assert!(p.contains("┌─ r") && p.contains("│ median(x)") && p.contains("└"));
        let c = answer(a, true);
        assert!(c.contains(BOLD) && c.contains(CREAM));
        assert!(step(true, "run", 0.2, "{}", false).starts_with("  ✓ run"));
    }
}
