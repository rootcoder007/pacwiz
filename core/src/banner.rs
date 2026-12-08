//! The banner: the pacwiz mark, an engraved Hermes Trismegistus raising a neural network held in
//! an armillary ring, drawn in braille dots. On a terminal the plate is cut in row by row from the
//! top, like a burin on copper, then one path through the network lights red from left to right;
//! then the name and how to start. Plain text for pipes, NO_COLOR and PACWIZ_NO_ANIM. The figure
//! is traced from Johann Theodor de Bry's 1615 engraving (public domain); PLATE and REDS are
//! generated from the trace (36 x 20 cells).

use std::io::{IsTerminal, Write};
use std::time::Duration;
const WORD: [&str; 6] = [
    "██████╗  █████╗  ██████╗██╗    ██╗██╗███████╗",
    "██╔══██╗██╔══██╗██╔════╝██║    ██║██║╚══███╔╝",
    "██████╔╝███████║██║     ██║ █╗ ██║██║  ███╔╝ ",
    "██╔═══╝ ██╔══██║██║     ██║███╗██║██║ ███╔╝  ",
    "██║     ██║  ██║╚██████╗╚███╔███╔╝██║███████╗",
    "╚═╝     ╚═╝  ╚═╝ ╚═════╝ ╚══╝╚══╝ ╚═╝╚══════╝",
];

const RED: &str = "\x1b[38;2;224;83;58m"; // #e0533a, the lit path through the network
const CREAM: &str = "\x1b[38;2;232;214;170m"; // the figure, like the Siena inlay
const DIM: &str = "\x1b[2m";
const OFF: &str = "\x1b[0m";

const PLATE: [&str; 20] = [
    "  ⢀⠤⠒⠉⣏⣙⠍⠒⠤⡀                        ",
    " ⣠⢳⣶⠔⣺⠟⠻⣗⢐⣴⡟⢄                       ",
    "⢀⡧⢰⣚⣿⣽⠻⢿⣻⣽⣓⡒⢼⠄                      ",
    " ⡗⠜⣫⣿⣺⣷⣶⣟⣿⣛⠭⢲⠃              ⢀⣠⠲⡂    ",
    " ⠱⡼⠿⠌⢽⣦⣴⡯⠡⠿⢧⠎             ⢠⢜⢏⣮⡾⡑    ",
    "  ⠈⠲⣄⣀⣏⣩⣂⣠⠖⠁             ⣠⢷⡑⣝⣿⢘⠨⠠   ",
    "      ⠙⠋⠁             ⢠⢚⢿⠸⠖⡥⡯⢎⡪⠨⠨   ",
    "       ⢀              ⢔⢕⡿⢡⣿⢩⠛⣂⠹⡆⢅   ",
    "     ⢰⣗⢕⢆⢠           ⠐⢼⣾⣿⣯⣏⠪⡓⡔⡁⢭⠐   ",
    "     ⠛⣖⢅⡇⢌           ⢌⣅⣿⡡⡩⣱⢼⢐⠰⠨⡰⠨   ",
    "     ⢀⠇⣮⠆⠅          ⣨⣸⣝⣛⠾⣿⠗⡼⡕⡈⣂⢪⠨   ",
    "    ⢔⢎⣊⡭⢈          ⢀⢮⢾⣽⣾⡳⡴⠺⡅⢺⢰⠐⡨⡢   ",
    " ⠠⣨⠬⣺⡝⡋⣄⠅         ⡐⡐⣈⢟⡝⡩⠨⠠⣡⣽⢐⠰⡅⡂⠥⠡  ",
    " ⠈⠅⡑⣭⣰⡨⡐⠆      ⢠⢴⢝⣎⠬⡸⢎⢇⢻⣿⣯⣿⣿⢂⡥⡳⡱⡅⣅⠆ ",
    "   ⠸⢸⣿⣟⠄⠅⡀ ⢀⣄⡴⢻⣼⣶⣙⡏⣗⡭⡿⡝⣯⡫⡟⡍⠗⡹⡾⡝⡮⢽⠐⡈⡊",
    "   ⠈⣎⣿⣾⠡⡡⢱⢨⢣⡳⣓⣳⡽⣞⣯⣽⣦⡝⣿⣝⠅⡫⣪⢝⢆⢛⢐⢨⢇⠗⠨⡐⠨",
    "   ⠈⢮⢣⣿⣎⠢⠂⠕⠜⢷⣵⡯⡶⣿⢆⢼⡿⣕⢕⣗⡅⣧⠨⡇⡇⣅⠢⢸⢢⢣⢑⠔⠡",
    "     ⠈⠙⠪⠨⡈⠾⡁⠇⢷⣞⣽⣯⣼⢯⣳⣵⢣⠗⡇⡳⠱⡡⡣⡣⠨⢸⢸⠨⡂⡣⠡",
    "         ⠈⢰⡩⠨⠠⡕⣏⡾⣾⣣⣳⢧⣣⠫⡕⢜⢪⢪⢸⢮⢈⠰⡱⢅⢃⠥⡁",
    "          ⢅⡪⠨⣮⢶⢎⡳⡟⣭⢾⣇⡽⣧⠏⣼⢜⢼⡂⣯⢢⢈⢾⠁⡆⢕⠔",
];
const REDS: [&str; 20] = [
    "....................................",
    "....................................",
    "..rr......rr........................",
    "..rrrrrrrrrr........................",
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
    "....................................",
    "....................................",
    "....................................",
];

const BIG: [&str; 40] = [
    "                                                            ",
    "        ⢀⣠⠤⡤⢤⡤⣄⣀                                            ",
    "     ⢀⠴⠚⠉ ⢰⢡⣄⡱⡀⠈⠙⠲⣄                                         ",
    "    ⣠⢫⣶⣄⠤⠔⣗⡿⠿⣗⡧⠤⢄⣴⣬⡣⡀                                       ",
    "   ⢰⠃⠈⣛⣯⣒⢴⡧⣥⣤⡵⣵⢖⣸⣟⢋ ⢳⡀                                      ",
    "   ⡿⠘⢩⣴⣜⢭⢾⣒⠟⠟⢇⣳⢮⢯⣤⣥⠙⠸⡆                                      ",
    "   ⡷⠤⣙⡛⢻⣟⢷⢭⣦⣦⡮⣵⢟⡿⢛⢛⡡⠴⡇                        ⠤⢴            ",
    "   ⠸⡄⢠⣬⣟⠭⠺⣗⡛⠛⡹⡳⠫⢝⣯⣤ ⡼                     ⠰⡤⣚⠙⢂⡅⠇           ",
    "    ⠹⣜⠟⠋⠒⠢⢯⣳⣶⡯⡗⠒⠊⠻⢛⡵⠁                    ⠴⡚⠄⢧⣺⡝⡇⠈           ",
    "     ⠈⢓⣤⣀ ⠸⡈⠋⡸ ⢀⣠⠔⠋                    ⢀⢺⠴⡁⠅⢻⢼⡃⡊⠈           ",
    "        ⠙⠛⠓⣻⣺⣗⠟⠋⠁                   ⣠⢶⡄⢋⡇⢱⠡⠊⡟⠽⢀⡂            ",
    "                                   ⠔⡁⡢⣯⠠⠋⢁⣔⡻⡓⠲⢄             ",
    "                                   ⠠⠢⢏⡗⢀⡾⣱⢈⠚⡱ ⠈⢳⡀           ",
    "          ⢠⡤⣠⡃                     ⣘⣊⡿⣤⡼⣹⢣⠅⡆⡀⠡⡀⠈⢇           ",
    "          ⣯⠖⠆⠜⠂⠆⢄                 ⢀⠛⣿⣿⣷⣿⣶⡀⠈⠂⢃⢂  ⠰           ",
    "         ⠞⠣⠞⠁⢈⡁ ⡀                 ⡀⣑⣹⠃ ⠄⢀⣇⢔⢆  ⠄ ⢨           ",
    "          ⠠⡏⠉⡪⠅                   ⡿⣵⡿⣣⣳⣾⣲⡅⢩⢔⠂  ⠐⢨           ",
    "          ⠦⠁⣸⠯⠠                ⢀⢴⢶⡶⡦⣅⣄⠙⠻⠋⢨⢸⠑⣀ ⠢ ⢐           ",
    "        ⢸⠈⢃⢀⢈⡂                 ⠐⡆⣵⣯⣵⣎⢿⠡⣴⠂⢻⡀ ⢵⢀⡀  ⠇          ",
    "       ⢀⡠⣗⡯⠟⠃                   ⠘⣦⡽⡫⠻⠋⠂⠁ ⠈⠳⠂ ⢁⢀  ⢣          ",
    "    ⢀⣤⠞⠁⣧⠋ ⠂⣄⠆              ⡀⡀ ⠄⢄⠎⣬ ⣂⣂⢀ ⣄⣶⣿⠄⠂ ⢕⢄⢀ ⠂         ",
    "       ⢊⣁⣀⡦ ⠄⠰           ⣠⣂⡵⣹⢀⠡⠄⠎⢧⠩⡠⢹⣿⣿⣪⣿⣿⡻⡅⢀⢄⢜⠔⡅⡢⠄⣀⡀       ",
    "       ⣘⢐⣿⡽⣞⠠         ⢤⣔⢠⢆⣤⠰⣏⡯⢱⡰⢒⣚⣇⢹⠦⢭⡻⡿⣛⠝⡏⣢⢞⠼⡼⠔⣕⢣⢲⠁ ⢀      ",
    "       ⠂⡸⣚⣿⢏⡆  ⣀ ⢀⢠⠲⣡⡺⠂⡙⢷⡹⡧⣥⣆⣆⢧⠪⡫⣻⣸⡨⡷⠷⢨⢁⡭⢄⠁⠠⡘⠳⠓⢨⠇⢪⠃   ⢀     ",
    "        ⠇⣿⣻⣺⠁⠠⠁⠈⡢⢈⡢⠜⠮⠂⡋⢗⡮⢻⡜⣷⣤⣻⡴⡴⢸⢩⣥⢇ ⠚⢡⢸⢠⢱⠠⠈⠋  ⢸⠁⢝    ⠠⠂    ",
    "       ⢨⢱⠫⡪⣷⡅⣘   ⣈ ⢻⢔⣋⣾⣏⣡⢤⡻⡄⠈⣜⣾⢯⠡⡣⠵⢝ ⣱ ⠈⣲⠃⡂⡃  ⡀⢝⠈⡆⠠ ⠂ ⢀ ⠄   ",
    "       ⠈⠳⠅⢼⣻⢗⡂   ⢀⡈ ⠟⣼⠟⢃⡵⣋⡷⠹⣄⢳⣋⢳⠃⡜⠾⢞⡄⢸⢑⠄⡌⡁⡎⢸   ⢼ ⡇⠸ ⡐⢀ ⢁⠠ ⢈⠁",
    "           ⠙⠊⠄  ⢀⢻⢀⠈⠃⠰⣇⢟⢡⣿⣃⣥⣜⢧⢻⢨⡧⡃⡓⠃⡇⢘⢊⠐⠌⡄⡣⠰ ⠁ ⢸⠄⡃⢘ ⠨  ⠠⠂ ⠈ ",
    "                  ⡰   ⠘⠣⠞⢏⣱⣎⣿⠈⠳⣕⠁⠮⢸⠁⢇⢈⠤⡄⡅⠂⢸⣜⡀  ⢘⠄⡣ ⠅⠘⡀ ⢐  ⠈⠂",
    "                 ⠡⡑⡂ ⢀⢘⠃⠫⣚⠋⣼⣧⡶⢳⢯⠛⢵⡸ ⡗ ⢥⢀⢪⡂⠈⢮⡢  ⠐⠅⡊ ⡂⠐⡄  ⠁  ⠁",
    "                 ⡀⡄⠁ ⣶⡱⡼⣃⠈⡣⢟⠉⣰⠇⣿⢁⡴⢜⣧⠇⠰⡵⡰⠄⣏⠆⢹⢔⠐⡀ ⢽⠁ ⡅⠐⡠  ⡄⠐  ",
    "                ⢀⠸⠪⡀⢢⢈⠐⣋⣴⠏⠁⢈⡙⣋⡐⣿⡾⢋⡇⠷⠂⢸⠁⡃⢫⠨⡇⠨⡊⢇⠂ ⣛⡀ ⡂⡸⣘  ⠅   ",
    "                 ⢆⠇⠁⣵⠃⠆⣻⡟  ⢐⣮⠈⣑⢫⡴⢼⢁⢛⠃⡈⢔⠔⢨⡊⣇ ⢱⢪⠐ ⢨⡅ ⠰⢕⡲  ⡁ ⢀ ",
    "                 ⠕⠅⣸⣷  ⣽  ⢐⢸⠏⢄⡉ ⠨⠉⠓⠎⠡⠨⣏⢃⣤⠘⡨⣣ ⠭⠆⠄ ⠄ ⣑⢎⢜  ⠄   ",
    "                 ⢀⠴⢸⣿⡤ ⡡ ⠄⠐⡈⠤  ⠑⣑⠄⡀ ⢀ ⠐    ⠂ ⠙ ⠈   ⢰⠱⡑⡀ ⠅   ",
    "                 ⡀⣄⡌⠻⢳⠨⡊⢀ ⡸⠄⡢⢀⠑⢔⢎⡣⡘⡂⠕⠠⢰⡰⠑⠔⡀  ⠂     ⢘⢎⢍  ⡂⠈  ",
    "                 ⣯⠺⠁⠐⠐⠊⠄ ⡀⠈⣧ ⢴⡔⢱⢱⢣⡹⡀⢀⠸⠢⡡⠉⠐⢀⠩ ⠈     ⠨⢌⢔      ",
    "                  ⢹⣶ ⢀⠁⠂⠁⡄⠈⢮⣷⡨⣁⠴ ⢣⠁⠡ ⠨⠡⠕⠂ ⠂⡀⠠  ⡀  ⡰ ⢁⢡ ⠐    ",
    "                  ⠠⣇ ⠁⢔⡆⢰⠸⣄⣕⣿⣷⡈⢷⡄ ⠁ ⠁⢀ ⠂     ⢀ ⠤⢊⡄  ⡃⠅ ⠐    ",
    "                  ⠠⣿⡟ ⢑⠈⠈⠁⢹⣿⠺⣿⣷ ⢻⣆⡘⠶⣶⣐⡞⠟⢿⣦⡀⠐⢢⡔⠶⣦⣵⠖⠊⠁⠊⡂ ⢲  ⡀ ",
];
const BIG_REDS: [&str; 40] = [
    "............................................................",
    "............................................................",
    "............................................................",
    "............................................................",
    "............................................................",
    ".....rrr.........rr.........................................",
    ".....rrrrrrrrrrrrrr.........................................",
    "...........rr...............................................",
    "............................................................",
    "............................................................",
    "............................................................",
    "............................................................",
    "............................................................",
    "............................................................",
    "............................................................",
    "............................................................",
    "............................................................",
    "............................................................",
    "............................................................",
    "............................................................",
    "............................................................",
    "............................................................",
    "............................................................",
    "............................................................",
    "............................................................",
    "............................................................",
    "............................................................",
    "............................................................",
    "............................................................",
    "............................................................",
    "............................................................",
    "............................................................",
    "............................................................",
    "............................................................",
    "............................................................",
    "............................................................",
    "............................................................",
    "............................................................",
    "............................................................",
    "............................................................",
];

/// Frames spent engraving, then filling; the last frame is the finished plate.
const CUT: usize = 16;
const FILL: usize = 12;
const LAST: usize = CUT + FILL;

/// The columns that hold red, first and last: the lit path runs from one to the other.
fn red_cols(reds: &[&str]) -> (usize, usize) {
    let cols: Vec<usize> = reds
        .iter()
        .flat_map(|m| {
            m.chars()
                .enumerate()
                .filter(|&(_, c)| c == 'r')
                .map(|(i, _)| i)
        })
        .collect();
    (*cols.iter().min().unwrap(), *cols.iter().max().unwrap())
}

fn width(s: &str) -> usize {
    s.chars().count()
}

/// One frame of a plate: the rows cut so far, the path lit so far, each row its full width.
fn cut(plate: &[&str], reds: &[&str], t: usize, color: bool) -> Vec<String> {
    let done = plate.len() * t.min(CUT) / CUT;
    let (first, last) = red_cols(reds);
    // the path lights from its first column to its last, one step per frame
    let k = t.saturating_sub(CUT).min(FILL);
    let reach = first + (last + 1 - first) * k / FILL;
    let blank = " ".repeat(width(plate[0]));
    let mut out = Vec::with_capacity(plate.len());
    for (r, (row, m)) in plate.iter().zip(reds.iter()).enumerate() {
        if r >= done {
            out.push(blank.clone());
            continue;
        }
        let mut line = String::new();
        let mut last = "";
        for (i, (c, m)) in row.chars().zip(m.chars()).enumerate() {
            if color && c != ' ' {
                let want = if m == 'r' && i < reach { RED } else { CREAM };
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

/// One frame of the small plate, centred over the name (for terminals too small for the big one).
pub fn frame(t: usize, color: bool) -> Vec<String> {
    let pad = " ".repeat((width(WORD[0]) - width(PLATE[0])) / 2);
    cut(&PLATE, &REDS, t, color)
        .into_iter()
        .map(|l| format!("{pad}{l}"))
        .collect()
}

/// The terminal's size, from the terminal itself (none when there is no terminal).
pub fn term_size() -> Option<(usize, usize)> {
    let tty = std::fs::File::open("/dev/tty").ok()?;
    let out = std::process::Command::new("stty")
        .arg("size")
        .stdin(tty)
        .output()
        .ok()?;
    let s = String::from_utf8(out.stdout).ok()?;
    let mut it = s.split_whitespace().filter_map(|x| x.parse().ok());
    let (rows, cols) = (it.next()?, it.next()?);
    Some((cols, rows))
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
        "  {i}pacwiz {}{o}  {d}installed · no telemetry{o}\n\n",
        env!("CARGO_PKG_VERSION")
    ));
    for (what, cmd) in [
        ("set up a model", "pacwiz setup"),
        ("what it can use", "pacwiz doctor"),
        (
            "ask a question",
            "pacwiz que \"Do lm() and glm() agree on mpg ~ wt in mtcars?\"",
        ),
        ("settings", "pacwiz config"),
        ("every command", "pacwiz help"),
    ] {
        s.push_str(&format!("  {d}{what:<17}{o}{a}${o} {cmd}\n"));
    }
    s
}

/// The big plate with the words beside it, line by line (the words centred on the plate).
fn beside(t: usize, color: bool, words: &[String]) -> Vec<String> {
    let plate = cut(&BIG, &BIG_REDS, t, color);
    let top = plate.len().saturating_sub(words.len()) / 2;
    plate
        .into_iter()
        .enumerate()
        .map(|(r, p)| {
            let w = r
                .checked_sub(top)
                .and_then(|i| words.get(i))
                .map_or("", |s| s.as_str());
            format!("{p}   {w}").trim_end().to_string()
        })
        .collect()
}

/// Play the animation (on a terminal) and print the words. A terminal of at least 140 columns
/// and the plate's height gets the big plate with the words beside it; a smaller one gets the
/// small plate above them.
/// Visible width of a line that may hold colour codes.
fn shown(s: &str) -> usize {
    let mut n = 0;
    let mut esc = false;
    for c in s.chars() {
        if esc {
            esc = c != 'm';
        } else if c == '\x1b' {
            esc = true;
        } else {
            n += 1;
        }
    }
    n
}

/// The wordmark, each row a step from red to cream.
fn wordmark(color: bool) -> Vec<String> {
    const RAMP: [&str; 6] = [
        "\x1b[38;2;224;83;58m",
        "\x1b[38;2;228;110;74m",
        "\x1b[38;2;232;140;96m",
        "\x1b[38;2;234;168;124m",
        "\x1b[38;2;234;192;150m",
        "\x1b[38;2;232;214;170m",
    ];
    WORD.iter()
        .zip(RAMP)
        .map(|(w, c)| {
            if color {
                format!("{c}{w}{OFF}")
            } else {
                w.to_string()
            }
        })
        .collect()
}

/// The opening of the interactive screen: the wordmark, then one framed panel with the plate on
/// the left and `facts` on the right (label, value). `title` sits in the top border, `hint` in
/// the bottom one. Narrow terminals get the facts without the plate.
pub fn welcome(
    title: &str,
    facts: &[(String, String)],
    hint: &str,
    cols: usize,
    color: bool,
) -> Vec<String> {
    let (b, d, o, c, r) = if color {
        ("\x1b[38;2;150;70;52m", DIM, OFF, CREAM, RED)
    } else {
        ("", "", "", "", "")
    };
    let mut out = wordmark(color);
    out.push(String::new());
    let w = cols.clamp(60, 150) - 2;
    let plate: Vec<String> = if w >= 96 {
        cut(&PLATE, &REDS, LAST, color)
    } else {
        vec![]
    };
    let pw = plate.first().map_or(0, |l| shown(l));
    let label_w = facts
        .iter()
        .map(|(k, _)| k.chars().count())
        .max()
        .unwrap_or(0);
    // as wide as its content (and the title and hint), never wider than the terminal
    let content = facts
        .iter()
        .map(|(_, v)| v.chars().count())
        .max()
        .unwrap_or(0)
        + label_w
        + 2;
    let want = (2 + pw + if pw > 0 { 3 } else { 0 } + content + 3)
        .max(shown(title) + 6)
        .max(shown(hint) + 6);
    let w = w.min(want);
    let rows: Vec<String> = facts
        .iter()
        .map(|(k, v)| {
            let room = (w - 4 - pw - if pw > 0 { 3 } else { 0 }).saturating_sub(label_w + 2);
            let v: String = v.chars().take(room).collect();
            if k.is_empty() {
                format!("{}  {c}{v}{o}", " ".repeat(label_w))
            } else {
                format!("{r}{k:<label_w$}{o}  {c}{v}{o}")
            }
        })
        .collect();
    let n = plate.len().max(rows.len());
    let top = plate.len().saturating_sub(rows.len()) / 2;
    let t = format!(" {title} ");
    out.push(format!(
        "{b}╭─{o}{c}{t}{o}{b}{}╮{o}",
        "─".repeat(w.saturating_sub(shown(&t) + 1))
    ));
    for i in 0..n {
        let p = plate.get(i).cloned().unwrap_or_else(|| " ".repeat(pw));
        let f = i
            .checked_sub(top)
            .and_then(|j| rows.get(j))
            .cloned()
            .unwrap_or_default();
        let gap = if pw > 0 { "   " } else { "" };
        let used = 1 + pw + gap.len() + shown(&f);
        out.push(format!(
            "{b}│{o} {p}{gap}{f}{}{b}│{o}",
            " ".repeat(w.saturating_sub(used))
        ));
    }
    let h = format!(" {hint} ");
    out.push(format!(
        "{b}╰{}{o}{d}{h}{o}{b}─╯{o}",
        "─".repeat(w.saturating_sub(shown(&h) + 1))
    ));
    out
}

/// The words without the plate (the installer has just engraved it).
pub fn words() {
    let color = std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none();
    print!("{}", text(color));
}

pub fn show() {
    let mut so = std::io::stdout();
    let tty = so.is_terminal();
    let color = tty && std::env::var_os("NO_COLOR").is_none();
    let anim = color && std::env::var_os("PACWIZ_NO_ANIM").is_none();
    let big = tty && term_size().is_some_and(|(c, r)| c >= 140 && r >= BIG.len() + 4);
    let words: Vec<String> = text(color).lines().map(String::from).collect();
    let draw = |t: usize| -> Vec<String> {
        if big {
            beside(t, color, &words)
        } else {
            frame(t, color)
        }
    };
    let n = draw(0).len();
    if anim {
        let _ = write!(so, "\x1b[?25l"); // hide the cursor
        for t in 0..=LAST {
            if t > 0 {
                let _ = write!(so, "\x1b[{n}A");
            }
            for l in draw(t) {
                let _ = writeln!(so, "\x1b[2K{l}");
            }
            let _ = so.flush();
            std::thread::sleep(Duration::from_millis(if t < CUT { 45 } else { 60 }));
        }
        let _ = write!(so, "\x1b[?25h");
    } else {
        for l in draw(LAST) {
            let _ = writeln!(so, "{}", l.trim_end());
        }
    }
    if !big {
        let _ = write!(so, "{}", text(color));
    }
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
            assert_eq!(f.len(), PLATE.len());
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
        // the path lights: no red before, some at the end
        assert!(!frame(CUT, true).concat().contains(RED));
        assert!(frame(LAST, true).concat().contains(RED));
        assert!(text(false).contains("no telemetry") && !text(false).contains('\x1b'));
        // the big plate: the same shape rules, and the words sit beside it
        assert!(BIG.iter().all(|l| width(l) == width(BIG[0])));
        assert!(BIG_REDS
            .iter()
            .zip(BIG.iter())
            .all(|(m, l)| width(m) == width(l)));
        let words: Vec<String> = text(false).lines().map(String::from).collect();
        let b = beside(LAST, false, &words);
        assert_eq!(b.len(), BIG.len());
        assert!(b.iter().any(|l| l.contains("pacwiz doctor")));
        assert!(beside(LAST, true, &words).concat().contains(RED));
    }
}
