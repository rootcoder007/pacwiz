//! The banner: the flask from the jarwiz logo drawn in braille dots (smooth diagonals in any
//! terminal font), its liquid moving and bubbles rising for about two seconds, centred over the
//! name; then how to start. Animated only on a terminal; plain text for pipes, NO_COLOR and
//! JARWIZ_NO_ANIM. The flask is rasterised from the logo's own geometry (site logo.svg, 64 units).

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

const RED: &str = "\x1b[38;2;224;83;58m"; // #e0533a, the logo's liquid
const CREAM: &str = "\x1b[38;2;233;227;211m"; // #e9e3d3, the logo's glass
const DIM: &str = "\x1b[2m";
const OFF: &str = "\x1b[0m";

/// Canvas in braille cells (each cell is 2 x 4 dots).
const COLS: usize = 18;
const ROWS: usize = 12;
/// Logo units (64-unit square) to dots, and where the logo's origin lands: the neck walls
/// (x = 27 and 37) fall on dot centres, so both are one dot wide, and the flask is centred.
const SCALE: f64 = 0.9;
const OX: f64 = -10.8;
const OY: f64 = -5.7;

/// The flask outline in logo units: lip, neck, shoulders, sides, rounded foot.
const SEGS: [((f64, f64), (f64, f64)); 10] = [
    ((24.0, 8.0), (40.0, 8.0)),
    ((27.0, 8.0), (27.0, 23.0)),
    ((37.0, 8.0), (37.0, 23.0)),
    ((27.0, 23.0), (13.0, 50.0)),
    ((37.0, 23.0), (51.0, 50.0)),
    ((13.0, 50.0), (14.2, 53.6)),
    ((14.2, 53.6), (16.6, 56.0)),
    ((16.6, 56.0), (47.4, 56.0)),
    ((47.4, 56.0), (49.8, 53.6)),
    ((49.8, 53.6), (51.0, 50.0)),
];
/// The inside of the flask, for the liquid.
const BODY: [(f64, f64); 8] = [
    (27.0, 8.0),
    (37.0, 8.0),
    (37.0, 23.0),
    (51.0, 50.0),
    (47.4, 56.0),
    (16.6, 56.0),
    (13.0, 50.0),
    (27.0, 23.0),
];

fn seg_dist(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    ((p.0 - a.0 - t * dx).powi(2) + (p.1 - a.1 - t * dy).powi(2)).sqrt()
}

fn inside(p: (f64, f64)) -> bool {
    let mut c = false;
    let n = BODY.len();
    for i in 0..n {
        let (a, b) = (BODY[i], BODY[(i + n - 1) % n]);
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0 {
            c = !c;
        }
    }
    c
}

#[derive(Clone, Copy, PartialEq)]
enum Ink {
    None,
    Glass,
    Liquid,
    Bubble,
}

/// What one dot shows at time t (t counts frames).
fn dot(x: usize, y: usize, t: usize) -> Ink {
    // the dot's centre in logo units
    let p = (
        (x as f64 + 0.5) / SCALE - OX / SCALE,
        (y as f64 + 0.5) / SCALE - OY / SCALE,
    );
    if SEGS.iter().any(|&(a, b)| seg_dist(p, a, b) < 0.8) {
        return Ink::Glass;
    }
    if !inside(p) {
        return Ink::None;
    }
    let tf = t as f64;
    let surface = 39.0 + 0.9 * (p.0 * 0.45 + tf * 0.55).sin();
    // bubbles: (x in logo units, speed, phase); they rise from the foot to the neck
    for (bx, sp, ph) in [
        (22.0, 0.9, 0.0),
        (31.0, 1.2, 9.0),
        (40.0, 0.8, 4.0),
        (35.0, 1.0, 15.0),
        (27.0, 1.1, 21.0),
    ] {
        let by = 55.0 - ((tf * sp + ph) % 44.0);
        let wob = bx + 0.8 * (tf * 0.3 + ph).sin();
        let d = ((p.0 - wob).powi(2) + (p.1 - by).powi(2)).sqrt();
        if p.1 > surface && d < 1.7 {
            return Ink::None; // a bubble in the liquid: a hole
        }
        if p.1 <= surface && d < 0.9 && by > 10.0 {
            return Ink::Bubble; // above the surface: a dot
        }
    }
    if p.1 > surface {
        Ink::Liquid
    } else {
        Ink::None
    }
}

fn width(s: &str) -> usize {
    s.chars().count()
}

/// One frame: ROWS lines of braille, each centred over the name.
pub fn frame(t: usize, color: bool) -> Vec<String> {
    // braille dot bits, by (column, row) inside a cell
    const BIT: [[u32; 4]; 2] = [[0x01, 0x02, 0x04, 0x40], [0x08, 0x10, 0x20, 0x80]];
    let pad = " ".repeat((width(WORD[0]) - COLS) / 2);
    let mut out = Vec::with_capacity(ROWS);
    for cy in 0..ROWS {
        let mut line = pad.clone();
        let mut last = "";
        for cx in 0..COLS {
            let (mut bits, mut glass, mut liquid, mut bubble) = (0u32, 0, 0, 0);
            for (dx, col) in BIT.iter().enumerate() {
                for (dy, b) in col.iter().enumerate() {
                    match dot(cx * 2 + dx, cy * 4 + dy, t) {
                        Ink::None => {}
                        Ink::Glass => {
                            bits |= b;
                            glass += 1;
                        }
                        Ink::Liquid => {
                            bits |= b;
                            liquid += 1;
                        }
                        Ink::Bubble => {
                            bits |= b;
                            bubble += 1;
                        }
                    }
                }
            }
            let c = if bits == 0 {
                ' '
            } else {
                char::from_u32(0x2800 + bits).unwrap_or(' ')
            };
            if color && bits != 0 {
                let want = if glass > 0 || (bubble > 0 && liquid == 0) {
                    CREAM
                } else {
                    RED
                };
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

/// The name and the words under the flask.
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
        for t in 0..34 {
            if t > 0 {
                let _ = write!(so, "\x1b[{ROWS}A");
            }
            for l in frame(t, true) {
                let _ = writeln!(so, "\x1b[2K{l}");
            }
            let _ = so.flush();
            std::thread::sleep(Duration::from_millis(60));
        }
        let _ = write!(so, "\x1b[?25h");
    } else {
        for l in frame(6, color) {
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
        let pad = (width(WORD[0]) - COLS) / 2;
        for t in 0..60 {
            let f = frame(t, false);
            assert_eq!(f.len(), ROWS);
            for l in &f {
                assert_eq!(width(l), pad + COLS, "frame {t}");
                assert!(l
                    .chars()
                    .all(|c| c == ' ' || ('\u{2800}'..='\u{28ff}').contains(&c)));
            }
        }
        // the glass is drawn: the lip on the top rows, the foot on the bottom rows
        let f = frame(0, false);
        assert!(f[0].trim().chars().count() + f[1].trim().chars().count() > 4);
        assert!(f[ROWS - 2].trim().chars().count() + f[ROWS - 1].trim().chars().count() > 10);
        // it moves
        assert_ne!(frame(0, false), frame(7, false));
        assert!(text(false).contains("no telemetry") && !text(false).contains('\x1b'));
    }
}
