//! The banner: a jar whose bubbles rise for about a second, centred over the name, then how to
//! start. The jar uses only box-drawing characters that join in every terminal font (no diagonals).
//! Animated only on a terminal; plain text for pipes, NO_COLOR and JARWIZ_NO_ANIM.

use std::io::{IsTerminal, Write};
use std::time::Duration;

/// The jar, 20 columns wide. Rows 3-8 are its body; the liquid's surface is row 5.
const JAR: [&str; 10] = [
    "   ╭────────────╮   ",
    "   ╰─┬────────┬─╯   ",
    " ╭───┘        └───╮ ",
    " │                │ ",
    " │                │ ",
    " │                │ ",
    " │                │ ",
    " │                │ ",
    " │                │ ",
    " ╰────────────────╯ ",
];
const SURFACE: usize = 5;
const BOTTOM: usize = 8;

const WORD: [&str; 6] = [
    "     ██╗ █████╗ ██████╗ ██╗    ██╗██╗███████╗",
    "     ██║██╔══██╗██╔══██╗██║    ██║██║╚══███╔╝",
    "     ██║███████║██████╔╝██║ █╗ ██║██║  ███╔╝ ",
    "██   ██║██╔══██║██╔══██╗██║███╗██║██║ ███╔╝  ",
    "╚█████╔╝██║  ██║██║  ██║╚███╔███╔╝██║███████╗",
    " ╚════╝ ╚═╝  ╚═╝╚═╝  ╚═╝ ╚══╝╚══╝ ╚═╝╚══════╝",
];

const ACC: &str = "\x1b[38;5;203m"; // the site's red-orange
const INK: &str = "\x1b[38;5;230m"; // cream
const DIM: &str = "\x1b[2m";
const OFF: &str = "\x1b[0m";

fn width(s: &str) -> usize {
    s.chars().count()
}

/// Spaces that centre the jar over the name.
fn pad() -> String {
    " ".repeat((width(WORD[0]) - width(JAR[0])) / 2)
}

/// One frame of the jar: liquid below the surface, a moving surface, bubbles rising.
pub fn frame(t: usize, color: bool) -> Vec<String> {
    // cells switch to their colour and back to the glass colour; each line ends with a reset
    let (a, i, o) = if color { (ACC, INK, INK) } else { ("", "", "") };
    // bubbles: (column inside the jar, speed, phase)
    const B: [(usize, usize, usize); 5] = [(3, 1, 0), (11, 1, 3), (7, 2, 1), (14, 1, 5), (5, 2, 4)];
    let p = pad();
    let mut out = vec![];
    for (row, line) in JAR.iter().enumerate() {
        let mut ch: Vec<String> = line.chars().map(|c| c.to_string()).collect();
        if (3..=BOTTOM).contains(&row) {
            let (l, r) = (2, width(line) - 3); // inside the two walls
            for (col, cell) in ch.iter_mut().enumerate().take(r + 1).skip(l) {
                if row == SURFACE {
                    let wave = if (col + t) % 4 < 2 { "~" } else { "≈" };
                    *cell = format!("{a}{wave}{o}");
                } else if row > SURFACE {
                    *cell = format!("{a}░{o}");
                }
            }
            for (c, sp, ph) in B {
                let h = (t * sp + ph) % 7; // 0 = the bottom row, 6 = gone (popped)
                if h < 6 && BOTTOM - h == row {
                    let glyph = if row > SURFACE {
                        "o"
                    } else if row == SURFACE {
                        "°"
                    } else {
                        "·"
                    };
                    ch[l + c.min(r - l)] = format!("{i}{glyph}{o}");
                }
            }
        }
        let s: String = ch.concat();
        out.push(if color {
            format!("{p}{INK}{s}{OFF}")
        } else {
            format!("{p}{s}")
        });
    }
    out
}

/// The name and the words under the animation.
pub fn text(color: bool) -> String {
    let (a, i, d, o) = if color {
        (ACC, INK, DIM, OFF)
    } else {
        ("", "", "", "")
    };
    let mut s = String::new();
    for w in WORD {
        s.push_str(&format!("{a}{w}{o}\n"));
    }
    let tag = "ask a research question; real code answers it";
    let w = width(WORD[0]);
    s.push_str(&format!(
        "{}{d}{tag}{o}\n",
        " ".repeat(w.saturating_sub(width(tag)) / 2)
    ));
    s.push_str(&format!(
        "\n{i}JARWIZ{o} {d}{}{o}\n\n\
         Check what jarwiz can use on this machine:\n  {a}${o} jarwiz doctor\n\n\
         Ask your first question:\n  {a}${o} jarwiz que \"Do lm() and glm() agree on mpg ~ wt in mtcars?\"\n\n\
         Explore every command:\n  {a}${o} jarwiz help\n\n\
         {i}PRIVACY{o}\n  jarwiz collects no telemetry. Nothing leaves your machine except\n  what you send to the model you choose.\n",
        env!("CARGO_PKG_VERSION")
    ));
    s
}

/// Play the animation (on a terminal) and print the words.
pub fn show() {
    let mut so = std::io::stdout();
    let color = so.is_terminal() && std::env::var_os("NO_COLOR").is_none();
    let anim = color && std::env::var_os("JARWIZ_NO_ANIM").is_none();
    if anim {
        let n = JAR.len();
        let _ = write!(so, "\x1b[?25l"); // hide the cursor
        for t in 0..24 {
            if t > 0 {
                let _ = write!(so, "\x1b[{n}A");
            }
            for l in frame(t, true) {
                let _ = writeln!(so, "\x1b[2K{l}");
            }
            let _ = so.flush();
            std::thread::sleep(Duration::from_millis(65));
        }
        let _ = write!(so, "\x1b[?25h");
    } else {
        for l in frame(2, color) {
            let _ = writeln!(so, "{l}");
        }
    }
    let _ = write!(so, "{}", text(color));
    let _ = so.flush();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_keep_their_shape_and_stay_centred() {
        let p = pad().len();
        assert_eq!(
            p * 2 + width(JAR[0]),
            width(WORD[0]) - (width(WORD[0]) - width(JAR[0])) % 2
        );
        for t in 0..40 {
            let f = frame(t, false);
            assert_eq!(f.len(), JAR.len());
            for (a, b) in f.iter().zip(JAR.iter()) {
                assert_eq!(width(a), p + width(b), "frame {t}");
                // the walls never move
                assert_eq!(a.chars().nth(p + 1), b.chars().nth(1), "frame {t}");
            }
        }
        // only joining box characters: no diagonals
        assert!(JAR.iter().all(|l| !l.contains(['╱', '╲', '/', '\\'])));
        assert!(text(false).contains("no telemetry") && !text(false).contains('\x1b'));
    }
}
