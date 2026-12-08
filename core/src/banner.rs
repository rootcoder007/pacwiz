//! The banner: the jarwiz mark, an engraved Hermes Trismegistus raising a sealed flask, drawn
//! in braille dots. On a terminal the plate is cut in row by row from the top, like a burin on
//! copper, then the red work rises in the flask; then the name and how to start. Plain text for
//! pipes, NO_COLOR and JARWIZ_NO_ANIM. The plate is traced from Johann Theodor de Bry's 1615
//! engraving (public domain); PLATE and REDS are generated from the trace (36 x 20 cells).

use std::io::{IsTerminal, Write};
use std::time::Duration;
const WORD: [&str; 6] = [
    "     ██╗ █████╗ ██████╗ ██╗    ██╗██╗███████╗",
    "     ██║██╔══██╗██╔══██╗██║    ██║██║╚══███╔╝",
    "     ██║███████║██████╔╝██║ █╗ ██║██║  ███╔╝ ",
    "██   ██║██╔══██║██╔══██╗██║███╗██║██║ ███╔╝  ",
    "╚█████╔╝██║  ██║██║  ██║╚███╔███╔╝██║███████╗",
    " ╚════╝ ╚═╝  ╚═╝╚═╝  ╚═╝ ╚══╝╚══╝ ╚═╝╚══════╝",
];

const RED: &str = "\x1b[38;2;224;83;58m"; // #e0533a, the work in the flask
const CREAM: &str = "\x1b[38;2;232;214;170m"; // the figure, like the Siena inlay
const DIM: &str = "\x1b[2m";
const OFF: &str = "\x1b[0m";

const PLATE: [&str; 20] = [
    "                                    ",
    "     ⣀⢀                             ",
    "  ⣠⣶⣿⣿⣟⣯⢖⡄                     ⢀⡀   ",
    " ⢠⣿⣿⣿⣿⣟⡾⣝⡎⡆                 ⣠⢴⠺⣉⡧⡀  ",
    " ⢸⣿⣿⣿⣿⢯⣟⢞⣎⠆               ⢀⢔⡗⣹⢾⡻⡐⢄  ",
    " ⠈⢿⣿⣿⣿⣿⣿⣿⡿⠁             ⣀⡠⡾⢱⣒⢼⣿⢱⢁⠢⡀ ",
    "   ⠉⠛⢿⡿⠛⠉             ⢀⠞⣹⡇⡝⢎⡦⣷⠪⡌⡂⡂⡂ ",
    "     ⢽⣏               ⡐⣜⢷⠇⣾⣗⠝⠣⡃⡙⣦⠂⡂ ",
    "   ⢀⣾⣑⢧⢂⢀            ⢀⢢⣷⣿⣷⣯⡓⢝⢕⢌⢂⢪⠂⡂ ",
    "   ⡴⢯⠦⢑⡊⡘            ⡐⡘⣼⡏⢍⢙⣕⢴⡈⠢⡂⢌⠆⡂ ",
    "    ⢸⢉⣞⠡⠈           ⠠⡨⠿⡿⡳⣷⣷⡏⣼⡘⡐⡈⠢⡃⠔ ",
    "  ⢀⡄⡇⠼⠏⠌            ⣓⢟⣿⣳⢾⣈⣋⢼⠘⢴⠌⠜⠨⡢⠁ ",
    "⠠⢐⢨⢶⣳⠗⢅⠁           ⡂⠹⣽⡻⡿⠟⢌⢃⠚⢧⢘⢙⡈⡂⡣⢑ ",
    "⡼⠪⡽⡋⠢⠪⢆⠂        ⢀⢤⢡⠢⢱⡪⣭⢰⣕⣐⣔⣾⣷⢂⠊⡎⡆⡘⡐⠄",
    "⠠⢑⠴⣮⣧⡣⢑      ⣀⢠⢚⠗⣯⣧⡚⣌⣽⠲⣕⡿⣿⣾⣿⣟⢔⡵⣙⣎⡞⣔⠕",
    " ⢘⢸⢿⣿⢎⢐⢐⡀⢀⡠⣖⢼⠜⢷⣻⢯⣍⣎⣞⠶⣷⣫⣳⡽⡹⣹⣂⠣⡹⠾⠏⡼⢪⠣⢈",
    "  ⡎⣿⣯⡏⢔⠄⡣⢥⢣⡫⣓⢝⣷⢻⡽⣧⢿⣶⢝⢽⣽⡐⡘⡕⣵⡸⢔⢙⠡⠨⡏⡝⠌⠔",
    "  ⢯⠇⣿⣯⡪⠐⠄⠕⠌⣷⣳⣿⢶⣳⡿⡄⣟⡿⣕⢳⣓⡥⢹⡄⡹⡌⡎⡆⢌⢊⠇⡇⡕⢡",
    "   ⠁⠙⠳⠅⠅⠅⢿⡈⠲⢹⣲⢟⣾⣣⣝⣞⣗⣵⢇⠯⢽⠸⢎⢪⢊⠇⡇⠡⢂⡏⡇⡪⠢",
    "       ⠁⠡⢡⢪⢈⠢⣙⢞⢏⣷⣿⡊⡷⣍⢞⢎⢳⠩⡪⢢⠃⢷⡕⡁⡂⡇⢇⠪⠨",
];
const REDS: [&str; 20] = [
    "....................................",
    "....................................",
    "....................................",
    "....................................",
    "....................................",
    ".rrrrrrrrrr.........................",
    "...rrrrrr...........................",
    "....................................",
    "....................................",
    "....................................",
    "....................................",
    "....................................",
    "....................................",
    "....................................",
    "....................................",
    "....................................",
    "....................................",
    "....................................",
    "....................................",
    "....................................",
];

const ROWS: usize = PLATE.len();
/// Frames spent engraving, then filling; the last frame is the finished plate.
const CUT: usize = 16;
const FILL: usize = 12;
const LAST: usize = CUT + FILL;

/// The rows of the flask that hold red, top and bottom.
fn red_rows() -> (usize, usize) {
    let rows: Vec<usize> = (0..ROWS).filter(|&r| REDS[r].contains('r')).collect();
    (rows[0], rows[rows.len() - 1])
}

fn width(s: &str) -> usize {
    s.chars().count()
}

/// One frame: the rows cut so far, the red risen so far, centred over the name.
pub fn frame(t: usize, color: bool) -> Vec<String> {
    let pad = " ".repeat((width(WORD[0]) - width(PLATE[0])) / 2);
    let cut = ROWS * t.min(CUT) / CUT;
    let (top, bot) = red_rows();
    // the red fills from the bottom row of the flask to its top row
    let k = t.saturating_sub(CUT).min(FILL);
    let level = bot + 1 - (bot + 1 - top) * k / FILL;
    let mut out = Vec::with_capacity(ROWS);
    for (r, (row, reds)) in PLATE.iter().zip(REDS.iter()).enumerate() {
        let mut line = pad.clone();
        if r >= cut {
            out.push(line);
            continue;
        }
        let mut last = "";
        for (c, m) in row.chars().zip(reds.chars()) {
            if color && c != ' ' {
                let want = if m == 'r' && r >= level { RED } else { CREAM };
                if want != last {
                    line.push_str(want);
                    last = want;
                }
            }
            line.push(c);
        }
        if color {
            line.push_str(OFF);
        }
        out.push(line);
    }
    out
}

/// The name and the words under the plate.
pub fn text(color: bool) -> String {
    let (a, i, d, o) = if color {
        (RED, CREAM, DIM, OFF)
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
        "{}{d}{tag}{o}\n\n",
        " ".repeat(w.saturating_sub(width(tag)) / 2)
    ));
    s.push_str(&format!(
        "  {i}jarwiz {}{o}  {d}installed · no telemetry{o}\n\n",
        env!("CARGO_PKG_VERSION")
    ));
    for (what, cmd) in [
        ("what it can use", "jarwiz doctor"),
        (
            "ask a question",
            "jarwiz que \"Do lm() and glm() agree on mpg ~ wt in mtcars?\"",
        ),
        ("settings", "jarwiz config"),
        ("every command", "jarwiz help"),
    ] {
        s.push_str(&format!("  {d}{what:<17}{o}{a}${o} {cmd}\n"));
    }
    s
}

/// Play the animation (on a terminal) and print the words.
pub fn show() {
    let mut so = std::io::stdout();
    let color = so.is_terminal() && std::env::var_os("NO_COLOR").is_none();
    let anim = color && std::env::var_os("JARWIZ_NO_ANIM").is_none();
    if anim {
        let _ = write!(so, "\x1b[?25l"); // hide the cursor
        for t in 0..=LAST {
            if t > 0 {
                let _ = write!(so, "\x1b[{ROWS}A");
            }
            for l in frame(t, true) {
                let _ = writeln!(so, "\x1b[2K{l}");
            }
            let _ = so.flush();
            std::thread::sleep(Duration::from_millis(if t < CUT { 45 } else { 60 }));
        }
        let _ = write!(so, "\x1b[?25h");
    } else {
        for l in frame(LAST, color) {
            let _ = writeln!(so, "{}", l.trim_end());
        }
    }
    let _ = write!(so, "{}", text(color));
    let _ = so.flush();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_are_braille_the_same_size_and_centred() {
        let pad = (width(WORD[0]) - width(PLATE[0])) / 2;
        assert!(PLATE.iter().all(|l| width(l) == width(PLATE[0])));
        assert!(REDS
            .iter()
            .zip(PLATE.iter())
            .all(|(m, l)| width(m) == width(l)));
        for t in 0..=LAST + 5 {
            let f = frame(t, false);
            assert_eq!(f.len(), ROWS);
            for l in &f {
                assert!(
                    width(l) == pad || width(l) == pad + width(PLATE[0]),
                    "frame {t}"
                );
                assert!(l
                    .chars()
                    .all(|c| c == ' ' || ('\u{2800}'..='\u{28ff}').contains(&c)));
            }
        }
        // engraved from the top: nothing at first, everything at the end
        assert!(frame(0, false).iter().all(|l| l.trim().is_empty()));
        assert_eq!(
            frame(LAST, false)
                .iter()
                .map(|l| l.trim())
                .collect::<Vec<_>>(),
            PLATE.iter().map(|l| l.trim()).collect::<Vec<_>>()
        );
        // the red rises: none before the fill, some at the end
        assert!(!frame(CUT, true).concat().contains(RED));
        assert!(frame(LAST, true).concat().contains(RED));
        assert!(text(false).contains("no telemetry") && !text(false).contains('\x1b'));
    }
}
