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
fn term_size() -> Option<(usize, usize)> {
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
