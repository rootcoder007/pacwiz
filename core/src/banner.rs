//! The banner: a flask whose bubbles rise for about a second, then the name and how to start.
//! Animated only on a terminal; plain text for pipes, NO_COLOR and JARVIZ_NO_ANIM.

use std::io::{IsTerminal, Write};
use std::time::Duration;

const FLASK: [&str; 11] = [
    "        ╭──────╮        ",
    "        ╰┬────┬╯        ",
    "         │    │         ",
    "         │    │         ",
    "        ╱      ╲        ",
    "       ╱        ╲       ",
    "      ╱          ╲      ",
    "     ╱~~~~~~~~~~~~╲     ",
    "    ╱              ╲    ",
    "   ╱                ╲   ",
    "   ╰────────────────╯   ",
];

const WORD: [&str; 6] = [
    "     ██╗ █████╗ ██████╗ ██╗   ██╗██╗███████╗",
    "     ██║██╔══██╗██╔══██╗██║   ██║██║╚══███╔╝",
    "     ██║███████║██████╔╝██║   ██║██║  ███╔╝ ",
    "██   ██║██╔══██║██╔══██╗╚██╗ ██╔╝██║ ███╔╝  ",
    "╚█████╔╝██║  ██║██║  ██║ ╚████╔╝ ██║███████╗",
    " ╚════╝ ╚═╝  ╚═╝╚═╝  ╚═╝  ╚═══╝  ╚═╝╚══════╝",
];

const ACC: &str = "\x1b[38;5;203m"; // the site's red-orange
const INK: &str = "\x1b[38;5;230m"; // cream
const DIM: &str = "\x1b[2m";
const OFF: &str = "\x1b[0m";

/// Inside of the flask on a row: the columns between its two walls.
fn inside(row: usize) -> Option<(usize, usize)> {
    let r: Vec<char> = FLASK.get(row)?.chars().collect();
    let l = r.iter().position(|c| "│╱╲".contains(*c))?;
    let rr = r.iter().rposition(|c| "│╱╲".contains(*c))?;
    (rr > l + 1).then_some((l + 1, rr - 1))
}

/// One frame: liquid below the surface line, bubbles rising from the bottom.
pub fn frame(t: usize, color: bool) -> Vec<String> {
    // cells switch to their colour and back to the glass colour; each line ends with a reset
    let (a, i, o) = if color { (ACC, INK, INK) } else { ("", "", "") };
    // bubbles: (start column offset, speed, phase); rows count up from the bottom of the liquid
    const B: [(usize, usize, usize); 6] = [
        (3, 1, 0),
        (9, 2, 3),
        (6, 1, 5),
        (12, 1, 2),
        (4, 2, 7),
        (10, 1, 9),
    ];
    let mut out = vec![];
    for (row, line) in FLASK.iter().enumerate() {
        let mut ch: Vec<String> = line.chars().map(|c| c.to_string()).collect();
        if let Some((l, r)) = inside(row) {
            for (col, cell) in ch.iter_mut().enumerate().take(r + 1).skip(l) {
                let liquid = row >= 8;
                let surface = row == 7;
                if surface {
                    let wave = if (col + t) % 4 < 2 { "~" } else { "≈" };
                    *cell = format!("{a}{wave}{o}");
                } else if liquid {
                    *cell = format!("{a}░{o}");
                }
            }
            for (k, (c0, sp, ph)) in B.iter().enumerate() {
                let h = (t * sp + ph) % 10; // 0 = bottom
                let br = 9usize.checked_sub(h);
                if br == Some(row) {
                    let col = (l + (c0 + k) % (r - l + 1).max(1)).min(r);
                    let glyph = if row >= 8 {
                        "o"
                    } else if row >= 5 {
                        "°"
                    } else {
                        "·"
                    };
                    ch[col] = format!("{i}{glyph}{o}");
                }
            }
        }
        let s: String = ch.concat();
        out.push(if color { format!("{INK}{s}{OFF}") } else { s });
    }
    out
}

/// The words under the animation.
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
    s.push_str(&format!(
        "\n{i}JARVIZ{o} {d}{}{o}  ask a research question; real code answers it.\n\n\
         Check what jarviz can use on this machine:\n  {a}${o} jarviz doctor\n\n\
         Ask your first question:\n  {a}${o} jarviz que \"Do lm() and glm() agree on mpg ~ wt in mtcars?\"\n\n\
         Explore every command:\n  {a}${o} jarviz help\n\n\
         {i}PRIVACY{o}\n  jarviz collects no telemetry. Nothing leaves your machine except\n  what you send to the model you choose.\n",
        env!("CARGO_PKG_VERSION")
    ));
    s
}

/// Play the animation (on a terminal) and print the words.
pub fn show() {
    let mut so = std::io::stdout();
    let color = so.is_terminal() && std::env::var_os("NO_COLOR").is_none();
    let anim = color && std::env::var_os("JARVIZ_NO_ANIM").is_none();
    if anim {
        let n = FLASK.len();
        let _ = write!(so, "\x1b[?25l"); // hide the cursor
        for t in 0..22 {
            if t > 0 {
                let _ = write!(so, "\x1b[{n}A");
            }
            for l in frame(t, true) {
                let _ = writeln!(so, "\x1b[2K{l}");
            }
            let _ = so.flush();
            std::thread::sleep(Duration::from_millis(70));
        }
        let _ = write!(so, "\x1b[?25h");
    } else {
        for l in frame(3, color) {
            let _ = writeln!(so, "{l}");
        }
    }
    let _ = writeln!(so);
    let _ = write!(so, "{}", text(color));
    let _ = so.flush();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_keep_their_shape() {
        for t in 0..40 {
            let f = frame(t, false);
            assert_eq!(f.len(), FLASK.len());
            for (a, b) in f.iter().zip(FLASK.iter()) {
                assert_eq!(a.chars().count(), b.chars().count(), "frame {t}");
            }
        }
        assert!(text(false).contains("no telemetry") && !text(false).contains('\x1b'));
    }
}
