//! System packages: find the OS package manager, map missing C headers to its package names,
//! ask the user in the terminal, and run the install with sudo attached to that terminal.
//! pacwiz never reads or stores a password: sudo asks for it directly, hidden.

use std::io::{BufRead, IsTerminal, Write};
use std::process::Command;

use crate::prov::on_path;

pub struct Pm {
    pub name: &'static str,
    pub install: &'static [&'static str],
    pub root: bool,
}

/// The first system package manager found, in order of how common it is.
pub fn pm() -> Option<Pm> {
    let all = [
        Pm {
            name: "apt",
            install: &["apt-get", "install", "-y"],
            root: true,
        },
        Pm {
            name: "dnf",
            install: &["dnf", "install", "-y"],
            root: true,
        },
        Pm {
            name: "zypper",
            install: &["zypper", "install", "-y"],
            root: true,
        },
        Pm {
            name: "pacman",
            install: &["pacman", "-S", "--noconfirm", "--needed"],
            root: true,
        },
        Pm {
            name: "apk",
            install: &["apk", "add"],
            root: true,
        },
        Pm {
            name: "brew",
            install: &["brew", "install"],
            root: false,
        },
    ];
    let bin = |p: &Pm| {
        if p.name == "apt" {
            "apt-get"
        } else {
            p.install[0]
        }
    };
    all.into_iter().find(|p| on_path(bin(p)))
}

/// Missing C header -> package: (header fragment, Debian/Ubuntu, Fedora/openSUSE, Homebrew/Arch).
pub const HEADERS: &[(&str, &str, &str, &str)] = &[
    ("uv.h", "libuv1-dev", "libuv-devel", "libuv"),
    (
        "curl/curl.h",
        "libcurl4-openssl-dev",
        "libcurl-devel",
        "curl",
    ),
    ("openssl/", "libssl-dev", "openssl-devel", "openssl"),
    ("libxml/", "libxml2-dev", "libxml2-devel", "libxml2"),
    ("gdal", "libgdal-dev", "gdal-devel", "gdal"),
    ("geos_c.h", "libgeos-dev", "geos-devel", "geos"),
    ("proj.h", "libproj-dev", "proj-devel", "proj"),
    ("udunits2.h", "libudunits2-dev", "udunits2-devel", "udunits"),
    (
        "ft2build.h",
        "libfreetype6-dev",
        "freetype-devel",
        "freetype",
    ),
    (
        "fontconfig/",
        "libfontconfig1-dev",
        "fontconfig-devel",
        "fontconfig",
    ),
    ("harfbuzz", "libharfbuzz-dev", "harfbuzz-devel", "harfbuzz"),
    ("fribidi", "libfribidi-dev", "fribidi-devel", "fribidi"),
    ("png.h", "libpng-dev", "libpng-devel", "libpng"),
    ("jpeglib.h", "libjpeg-dev", "libjpeg-turbo-devel", "jpeg"),
    ("tiff", "libtiff-dev", "libtiff-devel", "libtiff"),
    ("sodium.h", "libsodium-dev", "libsodium-devel", "libsodium"),
    ("gmp.h", "libgmp-dev", "gmp-devel", "gmp"),
    ("mpfr.h", "libmpfr-dev", "mpfr-devel", "mpfr"),
    ("fftw3.h", "libfftw3-dev", "fftw-devel", "fftw"),
    ("glpk.h", "libglpk-dev", "glpk-devel", "glpk"),
    ("zmq.h", "libzmq3-dev", "zeromq-devel", "zeromq"),
    ("git2.h", "libgit2-dev", "libgit2-devel", "libgit2"),
    ("hdf5.h", "libhdf5-dev", "hdf5-devel", "hdf5"),
    ("netcdf.h", "libnetcdf-dev", "netcdf-devel", "netcdf"),
    ("gsl/", "libgsl-dev", "gsl-devel", "gsl"),
    (
        "Magick",
        "libmagick++-dev",
        "ImageMagick-c++-devel",
        "imagemagick",
    ),
    (
        "poppler",
        "libpoppler-cpp-dev",
        "poppler-cpp-devel",
        "poppler",
    ),
    ("cairo.h", "libcairo2-dev", "cairo-devel", "cairo"),
    ("v8.h", "libnode-dev", "v8-devel", "v8"),
    ("unicode/", "libicu-dev", "libicu-devel", "icu4c"),
    ("zlib.h", "zlib1g-dev", "zlib-devel", "zlib"),
    ("bzlib.h", "libbz2-dev", "bzip2-devel", "bzip2"),
    ("lzma.h", "liblzma-dev", "xz-devel", "xz"),
    ("zstd.h", "libzstd-dev", "libzstd-devel", "zstd"),
];

/// Headers reported missing in a build log ("fatal error: X.h: No such file").
pub fn missing_headers(log: &str) -> Vec<String> {
    let mut v: Vec<String> = vec![];
    for l in log.lines() {
        if let Some(i) = l.find("fatal error: ") {
            let h = l[i + 13..]
                .split(':')
                .next()
                .unwrap_or("")
                .trim()
                .to_string();
            if !h.is_empty() && !v.contains(&h) {
                v.push(h);
            }
        }
    }
    v
}

/// The package that provides a header, for a package manager.
pub fn pkg_for(header: &str, pm: &str) -> Option<String> {
    let (_, deb, rpm, brew) = HEADERS.iter().find(|(k, ..)| header.contains(k))?;
    Some(match pm {
        "apt" => deb.to_string(),
        "dnf" | "zypper" => rpm.to_string(),
        "apk" => format!("{brew}-dev"), // Alpine names guessed from upstream names
        _ => brew.to_string(),
    })
}

/// Human hint for a build log: which system packages to install, on each common system.
pub fn hints(log: &str) -> String {
    let mut out = vec![];
    for h in missing_headers(log) {
        match HEADERS.iter().find(|(k, ..)| h.contains(k)) {
            Some((_, deb, rpm, brew)) => out.push(format!(
                "missing system library ({h}). Install it, then retry: Debian/Ubuntu `sudo apt install {deb}`, Fedora `sudo dnf install {rpm}`, macOS `brew install {brew}`"
            )),
            None => out.push(format!("missing system header {h}: install the development package that provides it")),
        }
    }
    out.join("\n")
}

/// A new folder in the temporary folder that only this user may enter. It is made here, so it
/// cannot be one another user made or linked there first (CWE-377, CWE-59).
pub fn private_temp_dir(prefix: &str) -> std::io::Result<std::path::PathBuf> {
    let d = std::env::temp_dir().join(format!("{prefix}-{}", crate::lab::now_id()));
    #[allow(unused_mut)] // set only on unix
    let mut b = std::fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        b.mode(0o700);
    }
    b.create(&d)?; // an error if anything is already there
    Ok(d)
}

/// Can we talk to a person? (stderr is a terminal, and PACWIZ_NO_PROMPT is unset)
pub fn interactive() -> bool {
    std::io::stderr().is_terminal() && std::env::var_os("PACWIZ_NO_PROMPT").is_none()
}

/// Set by `pacwiz serve`: its stdin and stdout are the MCP client's, and whoever may sit at the
/// terminal did not start the step being asked about.
pub static SERVING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether there is a person at the terminal who asked for this step.
fn may_ask() -> bool {
    // a test never waits on the terminal of whoever runs it: nobody says yes
    if cfg!(test) || !crate::tasks::can_ask() {
        return false; // a background task: only the foreground talks to the user
    }
    // under serve, or with neither stdin nor stderr a terminal (run by another program), the
    // person at the terminal is not the one who asked for the step: nobody is asked (CWE-1021)
    if SERVING.load(std::sync::atomic::Ordering::Relaxed)
        || std::env::var_os("PACWIZ_NO_PROMPT").is_some()
        || !(std::io::stdin().is_terminal() || std::io::stderr().is_terminal())
    {
        return false;
    }
    true
}

/// A yes-or-no question answered with the arrow keys, Yes selected first, under the same rules
/// as `ask` about who may be asked. Where arrow keys cannot be read it asks y/N.
pub fn confirm(q: &str) -> bool {
    if !may_ask() {
        return false;
    }
    if cfg!(unix) {
        eprintln!("{q}");
        eprintln!("  ↑ ↓ to move, Enter to choose, Esc for no");
        crate::chat::pick(&["Yes".into(), "No".into()], 0) == Some(0)
    } else {
        ask(q)
    }
}

/// Ask a yes/no question on the terminal itself, so it works even when stdin is a pipe or
/// stderr goes to a file.
pub fn ask(q: &str) -> bool {
    prompt(q, false)
}

/// Like `ask`, but Enter means yes. Only for steps that give the model no new power.
pub fn yes(q: &str) -> bool {
    prompt(q, true)
}

fn said_yes(a: &str, enter: bool) -> bool {
    matches!(a, "y" | "Y" | "yes" | "Yes") || (enter && a.is_empty())
}

fn prompt(q: &str, enter: bool) -> bool {
    if !may_ask() {
        return false;
    }
    // asked and answered on the terminal itself: `pacwiz ... 2>log` still shows the question
    #[cfg(unix)]
    let (r, w) = ("/dev/tty", "/dev/tty");
    #[cfg(not(unix))]
    let (r, w) = ("CONIN$", "CONOUT$");
    let (Ok(mut out), Ok(inp)) = (
        std::fs::OpenOptions::new().write(true).open(w),
        std::fs::File::open(r),
    ) else {
        return false;
    };
    let _ = write!(out, "{q} {} ", if enter { "[Y/n]" } else { "[y/N]" });
    let _ = out.flush();
    let line = std::io::BufReader::new(inp)
        .lines()
        .next()
        .and_then(|l| l.ok());
    // no line at all (the terminal closed) is never a yes
    line.is_some_and(|l| said_yes(l.trim(), enter))
}

/// The command that installs `pkgs` (with sudo when the manager needs root and we are not root).
pub fn install_cmd(pm: &Pm, pkgs: &[String]) -> Vec<String> {
    let mut c: Vec<String> = vec![];
    if pm.root && !is_root() {
        c.push("sudo".into());
    }
    c.extend(pm.install.iter().map(|s| s.to_string()));
    c.extend(pkgs.iter().cloned());
    c
}

fn is_root() -> bool {
    #[cfg(unix)]
    {
        Command::new("id")
            .arg("-u")
            .output()
            .map(|o| o.stdout.starts_with(b"0"))
            .unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        false
    }
}

/// Run a command attached to the user's terminal (sudo reads the password itself, hidden).
pub fn run_attached(cmd: &[String]) -> bool {
    eprintln!("  $ {}", crate::up::shell_join(cmd));
    let mut c = Command::new(&cmd[0]);
    c.args(&cmd[1..]);
    #[cfg(unix)]
    if let Ok(tty) = std::fs::File::open("/dev/tty") {
        c.stdin(tty);
    }
    // stdout goes to stderr: under `pacwiz serve`, stdout carries the MCP protocol
    c.stdout(std::process::Stdio::from(std::io::stderr()))
        .stderr(std::process::Stdio::inherit());
    c.status().map(|s| s.success()).unwrap_or(false)
}

/// After a failed build: offer to install the missing system packages. True if installed.
/// `pacwiz add git`: git from the system's own package manager, after a yes. Commands that need
/// root run through sudo, which asks for the password itself.
pub fn install_git() -> Result<String, String> {
    if crate::prov::on_path("git") {
        return Ok("git is already installed".into());
    }
    let on = crate::prov::on_path;
    let cmd: Vec<&str> = if cfg!(windows) {
        vec![
            "winget", "install", "--id", "Git.Git", "-e", "--source", "winget",
        ]
    } else if cfg!(target_os = "macos") {
        if on("brew") {
            vec!["brew", "install", "git"]
        } else {
            vec!["xcode-select", "--install"]
        }
    } else if on("apt-get") {
        vec!["sudo", "apt-get", "install", "-y", "git"]
    } else if on("dnf") {
        vec!["sudo", "dnf", "install", "-y", "git"]
    } else if on("pacman") {
        vec!["sudo", "pacman", "-S", "--noconfirm", "git"]
    } else if on("zypper") {
        vec!["sudo", "zypper", "install", "-y", "git"]
    } else if on("apk") {
        vec!["sudo", "apk", "add", "git"]
    } else {
        return Err(
            "no package manager pacwiz knows here: get git from https://git-scm.com/downloads"
                .into(),
        );
    };
    let line = cmd.join(" ");
    if !ask(&format!("  install git with `{line}`?")) {
        return Err(format!("not installed. To do it yourself: {line}"));
    }
    let st = std::process::Command::new(cmd[0])
        .args(&cmd[1..])
        .status()
        .map_err(|e| format!("{line}: {e}"))?;
    if st.success() {
        Ok("git installed".into())
    } else {
        Err(format!("{line} failed"))
    }
}

pub fn offer(log: &str) -> bool {
    if !interactive() {
        return false;
    }
    let Some(pm) = pm() else { return false };
    let pkgs: Vec<String> = missing_headers(log)
        .iter()
        .filter_map(|h| pkg_for(h, pm.name))
        .collect();
    if pkgs.is_empty() {
        return false;
    }
    let cmd = install_cmd(&pm, &pkgs);
    let how = if cmd[0] == "sudo" {
        " (sudo will ask for your password; pacwiz never sees it)"
    } else {
        ""
    };
    if !ask(&format!(
        "\n  pacwiz: the build needs system package(s) {} from {}{how}. Install now?",
        pkgs.join(" "),
        pm.name
    )) {
        return false;
    }
    run_attached(&cmd)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headers_to_packages() {
        let log = "<stdin>:1:10: fatal error: uv.h: No such file or directory\nx\nfatal error: uv.h: No such file\nfoo.c:2: fatal error: gdal.h: No such file";
        assert_eq!(missing_headers(log), vec!["uv.h", "gdal.h"]);
        assert_eq!(pkg_for("uv.h", "apt").unwrap(), "libuv1-dev");
        assert_eq!(pkg_for("uv.h", "dnf").unwrap(), "libuv-devel");
        assert_eq!(pkg_for("uv.h", "brew").unwrap(), "libuv");
        assert_eq!(pkg_for("gdal.h", "pacman").unwrap(), "gdal");
        assert!(pkg_for("weird.h", "apt").is_none());
        let h = hints(log);
        assert_eq!(h.lines().count(), 2);
        assert!(h.contains("sudo apt install libuv1-dev`") && !h.contains("libuv1-dev."));
        assert!(hints("fatal error: weird.h: No such file").contains("weird.h"));
        assert!(hints("all good").is_empty());
    }

    #[test]
    fn sudo_only_when_root_needed() {
        let brew = Pm {
            name: "brew",
            install: &["brew", "install"],
            root: false,
        };
        assert_eq!(
            install_cmd(&brew, &["libuv".into()]),
            vec!["brew", "install", "libuv"]
        );
        let apt = Pm {
            name: "apt",
            install: &["apt-get", "install", "-y"],
            root: true,
        };
        let c = install_cmd(&apt, &["libuv1-dev".into()]);
        assert_eq!(c.last().unwrap(), "libuv1-dev");
        assert!(c[0] == "sudo" || is_root());
    }
}

#[cfg(test)]
mod answers {
    #[test]
    fn enter_follows_the_default() {
        assert!(super::said_yes("", true));
        assert!(!super::said_yes("", false));
        assert!(super::said_yes("y", false));
        assert!(!super::said_yes("n", true));
    }
}
