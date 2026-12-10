//! How pacwiz output looks in a terminal: answers (Markdown) with headings, bold, inline code and
//! framed code blocks; tool steps as aligned lines; a status rule after each answer. Plain text
//! when the output is not a terminal or NO_COLOR is set, so pipes and logs stay clean.

use std::io::IsTerminal;

/// The colours: `theme` in the settings (PACWIZ_THEME). The Solarized Osaka palettes are from
/// craftzdog/solarized-osaka.nvim (Apache-2.0), Kanagawa Dragon from rebelot/kanagawa.nvim (MIT).
pub struct Theme {
    pub name: &'static str,
    accent: &'static str,
    code: &'static str,
    ok: &'static str,
    /// the status line: text on its background
    bar: &'static str,
    /// its first segment
    mode: &'static str,
}

pub const THEMES: [Theme; 4] = [
    Theme {
        name: "pacwiz",
        accent: "\x1b[38;2;224;83;58m",
        code: "\x1b[38;2;232;214;170m",
        ok: "\x1b[38;2;126;198;124m",
        bar: "\x1b[38;2;232;214;170m\x1b[48;2;42;36;32m",
        mode: "\x1b[38;2;26;20;18m\x1b[48;2;224;83;58m",
    },
    Theme {
        name: "solarized-osaka",
        accent: "\x1b[38;2;39;139;211m",
        code: "\x1b[38;2;42;162;152m",
        ok: "\x1b[38;2;133;153;0m",
        bar: "\x1b[38;2;173;184;184m\x1b[48;2;7;53;65m",
        mode: "\x1b[38;2;0;45;56m\x1b[48;2;39;139;211m",
    },
    Theme {
        name: "solarized-osaka-light",
        accent: "\x1b[38;2;39;139;211m",
        code: "\x1b[38;2;202;76;22m",
        ok: "\x1b[38;2;133;153;0m",
        bar: "\x1b[38;2;100;122;130m\x1b[48;2;237;231;212m",
        mode: "\x1b[38;2;253;246;226m\x1b[48;2;211;54;130m",
    },
    Theme {
        name: "kanagawa-dragon",
        accent: "\x1b[38;2;139;164;176m",
        code: "\x1b[38;2;196;178;138m",
        ok: "\x1b[38;2;135;169;135m",
        bar: "\x1b[38;2;197;201;197m\x1b[48;2;40;39;39m",
        mode: "\x1b[38;2;24;22;22m\x1b[48;2;139;164;176m",
    },
];

fn theme() -> &'static Theme {
    static T: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    let i = *T.get_or_init(|| {
        let want = std::env::var("PACWIZ_THEME").unwrap_or_default();
        THEMES
            .iter()
            .position(|t| t.name == want.trim())
            .unwrap_or(0)
    });
    &THEMES[i]
}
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
            out.push_str(if code { theme().code } else { OFF });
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
            out.push(format!(
                "{} {}",
                paint(c, DIM, "  │"),
                paint(c, theme().code, l)
            ));
            continue;
        }
        let h = t.trim_start_matches('#');
        if t.starts_with('#') && h.starts_with(' ') {
            out.push(paint(c, &format!("{BOLD}{}", theme().accent), h.trim()));
        } else if let Some(b) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")) {
            let ind = " ".repeat(l.len() - t.len());
            out.push(format!(
                "{ind}  {} {}",
                paint(c, theme().accent, "•"),
                inline(c, b)
            ));
        } else {
            out.push(inline(c, l));
        }
    }
    out.join("\n")
}

/// One tool step: ✓ or ✗, the tool, its time, what it was given.
pub fn step(ok: bool, tool: &str, secs: f64, brief: &str, c: bool) -> String {
    // the tool name and its arguments are as the model wrote them: printable only (CWE-150)
    let (tool, brief) = (crate::guard::term(tool), crate::guard::term(brief));
    let brief = brief.as_str();
    let mark = if ok {
        paint(c, theme().ok, "✓")
    } else {
        paint(c, theme().accent, "✗")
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
    paint(c, &format!("{BOLD}{}", theme().accent), s)
}

/// A side note under the head line: dim, indented.
pub fn note(s: &str, c: bool) -> String {
    paint(c, DIM, &format!("  {s}"))
}

/// The rule after an answer: steps, tokens, time, then the rest (model, lab, switches).
pub fn status(steps: usize, tin: u64, tout: u64, secs: f64, rest: &str, c: bool) -> String {
    let parts = format!("{steps} steps · {tin} in / {tout} out tokens · {secs:.1}s · {rest}");
    if !c {
        return format!("  ── {parts}");
    }
    // a status line in segments, as Neovim's are: the first in the theme's mode colour
    let t = theme();
    let segs: Vec<String> = [
        format!("{steps} steps"),
        format!("{tin} in / {tout} out"),
        format!("{secs:.1}s"),
    ]
    .into_iter()
    .chain(rest.split(" · ").map(String::from))
    .collect();
    let mut s = format!("  {}{BOLD} pacwiz {OFF}", t.mode);
    for (i, g) in segs.iter().enumerate() {
        s += &format!("{}{} {g} {OFF}", t.bar, if i % 2 == 1 { DIM } else { "" });
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_theme_has_whole_colour_codes() {
        let mut names = std::collections::BTreeSet::new();
        for t in &THEMES {
            assert!(names.insert(t.name), "{} twice", t.name);
            for c in [t.accent, t.code, t.ok] {
                assert!(
                    c.starts_with("\x1b[38;2;") && c.ends_with('m'),
                    "{}",
                    t.name
                );
            }
            for c in [t.bar, t.mode] {
                assert!(
                    c.contains("\x1b[38;2;") && c.contains("\x1b[48;2;"),
                    "{}",
                    t.name
                );
            }
        }
        assert_eq!(THEMES[0].name, "pacwiz");
        let plain = status(2, 10, 5, 1.0, "model m · lab l", false);
        assert_eq!(
            plain,
            "  ── 2 steps · 10 in / 5 out tokens · 1.0s · model m · lab l"
        );
    }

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
        assert!(c.contains(BOLD) && c.contains(theme().code));
        assert!(step(true, "run", 0.2, "{}", false).starts_with("  ✓ run"));
    }
}
