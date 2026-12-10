//! Lab: a throwaway R library plus one fresh R process per call, with a record of every step.

use serde_json::{json, Value};
use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const CUT: usize = 20_000;

pub struct Lab {
    pub dir: PathBuf,
    pub lib: PathBuf,
    pub allow_install: bool,
    pub timeout: Duration,
    /// show install progress on stderr
    pub live: bool,
    /// may ask the user (e.g. to install a missing system library)
    pub interactive: bool,
    /// run in the user's own setup (their R libraries and settings, their Python, the current
    /// folder) and install where packages usually live, instead of the throwaway lab
    pub here: bool,
    /// the model may apply updates (pacwiz up --apply) with the update tool
    pub allow_update: bool,
    /// network for code the model writes (installs always have it)
    pub allow_net: bool,
    pub step: u32,
    /// outside material in this session looked like orders to the model (guard.rs): from then on
    /// approvals ask the user for every flagged step
    pub tainted: std::sync::atomic::AtomicBool,
}

#[derive(Debug, Default)]
pub struct Out {
    pub status: i32,
    pub stdout: String,
    pub stderr: String,
    pub secs: f64,
    pub timed_out: bool,
}

impl Out {
    pub fn ok(&self) -> bool {
        self.status == 0 && !self.timed_out
    }
    /// What the model sees: output, then errors, then a status line on failure.
    pub fn text(&self) -> String {
        let mut s = self.stdout.trim_end().to_string();
        if !self.stderr.trim().is_empty() {
            if !s.is_empty() {
                s.push('\n');
            }
            s.push_str("--- messages ---\n");
            s.push_str(self.stderr.trim_end());
        }
        if self.timed_out {
            s.push_str(&format!("\n[killed after {:.0} s time limit]", self.secs));
        } else if self.status != 0 {
            s.push_str(&format!("\n[exit status {}]", self.status));
        }
        if s.is_empty() {
            s = "(no output)".into();
        }
        s
    }
}

pub fn now_id() -> String {
    let t = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    // a counter too: subtasks and background agents start labs from several threads at once,
    // and the same microsecond in the same process must still give two names
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    format!(
        "{}-{:x}{:x}{n:x}",
        t.as_secs(),
        t.subsec_micros(),
        std::process::id()
    )
}

#[test]
fn ids_differ_across_threads() {
    let ids: Vec<String> = (0..8)
        .map(|_| std::thread::spawn(now_id))
        .collect::<Vec<_>>()
        .into_iter()
        .map(|h| h.join().unwrap())
        .chain((0..1000).map(|_| now_id()))
        .collect();
    let mut u = ids.clone();
    u.sort();
    u.dedup();
    assert_eq!(u.len(), ids.len());
}

/// Keep head and tail of long text, cut on char boundaries.
pub fn clip(s: &str, max: usize) -> String {
    if s.len() <= max {
        return s.to_string();
    }
    let mut a = max / 2;
    while !s.is_char_boundary(a) {
        a -= 1;
    }
    let mut b = s.len() - max / 2;
    while !s.is_char_boundary(b) {
        b += 1;
    }
    format!("{}\n[... {} bytes cut ...]\n{}", &s[..a], b - a, &s[b..])
}

/// R string literal. JSON string escapes are valid R escapes.
pub fn rq(s: &str) -> String {
    serde_json::to_string(s).unwrap()
}

pub fn rpath(p: &Path) -> String {
    rq(&p.to_string_lossy().replace('\\', "/"))
}

fn kill_tree(pid: u32) {
    // process group kill on unix; on Windows only the R process dies, children may linger.
    #[cfg(unix)]
    let _ = Command::new("kill")
        .args(["-s", "KILL", "--", &format!("-{pid}")])
        // after every step: a group already gone is the usual case, not news
        .stderr(Stdio::null())
        .status();
    #[cfg(windows)]
    let _ = Command::new("taskkill")
        .args(["/F", "/T", "/PID", &pid.to_string()])
        .status();
}

/// What a child printed: the first and the last max/2 bytes and how many were dropped between,
/// so a program that prints without end cannot fill memory (CWE-400).
struct Keep {
    max: usize,
    head: Vec<u8>,
    tail: std::collections::VecDeque<u8>,
    cut: usize,
}

impl Keep {
    fn new(max: usize) -> Keep {
        Keep {
            max,
            head: vec![],
            tail: Default::default(),
            cut: 0,
        }
    }

    fn push(&mut self, b: &[u8]) {
        let n = (self.max / 2).saturating_sub(self.head.len()).min(b.len());
        self.head.extend_from_slice(&b[..n]);
        self.tail.extend(&b[n..]);
        let over = self.tail.len().saturating_sub(self.max / 2);
        self.tail.drain(..over);
        self.cut += over;
    }

    /// The text clip() would give for the whole output.
    fn text(&mut self) -> String {
        let mut h = std::mem::take(&mut self.head);
        let t = self.tail.make_contiguous();
        if self.cut == 0 {
            h.extend_from_slice(t);
            return String::from_utf8_lossy(&h).into_owned();
        }
        // as clip(): the cuts move outwards to character boundaries
        let lead = h
            .iter()
            .rposition(|c| c & 0xC0 != 0x80)
            .filter(|&i| h.len() - i < 4);
        if let Some(i) = lead {
            let w = match h[i] {
                c if c >= 0xF0 => 4,
                c if c >= 0xE0 => 3,
                c if c >= 0xC0 => 2,
                _ => 1,
            };
            if h.len() - i < w {
                h.truncate(i);
            }
        }
        let skip = t.iter().take(3).take_while(|&&c| c & 0xC0 == 0x80).count();
        let cut = self.cut + (self.max / 2 - h.len()) + skip;
        format!(
            "{}\n[... {cut} bytes cut ...]\n{}",
            String::from_utf8_lossy(&h),
            String::from_utf8_lossy(&t[skip..])
        )
    }
}

/// Longest stderr line echoed live; the rest of a longer one is still kept in the output.
const LINE: usize = 2_000;

/// Read a child's pipe to its end into `keep`; with `live`, echo the lines it passes as they come.
fn pump(mut r: impl Read, keep: &std::sync::Mutex<Keep>, live: Option<fn(&str) -> bool>) {
    let mut buf = [0u8; 16 << 10];
    let mut line = Vec::new();
    let echo = |l: &[u8], f: fn(&str) -> bool| {
        let l = String::from_utf8_lossy(l);
        if f(&l) {
            eprintln!(
                "    | {}",
                crate::guard::term(l.trim_end_matches(['\n', '\r']))
            );
        }
    };
    loop {
        let n = match r.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        };
        if let Ok(mut k) = keep.lock() {
            k.push(&buf[..n]);
        }
        if let Some(f) = live {
            for &c in &buf[..n] {
                if c == b'\n' {
                    echo(&line, f);
                    line.clear();
                } else if line.len() < LINE {
                    line.push(c);
                }
            }
        }
    }
    if let (Some(f), false) = (live, line.is_empty()) {
        echo(&line, f);
    }
}

/// Run a command with a wall-clock limit; stdout/stderr read on threads so pipes never block.
pub fn exec(cmd: &mut Command, limit: Duration) -> io::Result<Out> {
    exec_live(cmd, limit, None)
}

/// How long the pipes may stay open after the program ended (a background process holding them).
const DRAIN: Duration = Duration::from_secs(3);

/// As exec, for a program whose whole output is read (JSON from cargo metadata): kept up to `max`.
pub fn exec_max(cmd: &mut Command, limit: Duration, max: usize) -> io::Result<Out> {
    run_kept(cmd, limit, None, max, None)
}

/// As exec, with `input` on the program's stdin (text that must not be read as an option).
pub fn exec_input(cmd: &mut Command, limit: Duration, input: &str) -> io::Result<Out> {
    run_kept(cmd, limit, None, CUT, Some(input.as_bytes().to_vec()))
}

/// As exec, and echo stderr lines that pass `live` to our stderr as they arrive (progress).
pub fn exec_live(
    cmd: &mut Command,
    limit: Duration,
    live: Option<fn(&str) -> bool>,
) -> io::Result<Out> {
    run_kept(cmd, limit, live, CUT, None)
}

fn run_kept(
    cmd: &mut Command,
    limit: Duration,
    live: Option<fn(&str) -> bool>,
    max: usize,
    input: Option<Vec<u8>>,
) -> io::Result<Out> {
    use std::sync::{Arc, Mutex};
    // inside the sandbox when a model tool call is in progress (see sandbox.rs)
    let mut wrapped = crate::sandbox::wrap(cmd).map_err(io::Error::other)?;
    let cmd = &mut wrapped;
    cmd.stdin(if input.is_some() {
        Stdio::piped()
    } else {
        Stdio::null()
    })
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());
    // a session of its own: no controlling terminal (TIOCSTI on macOS types into it), and as
    // its leader also a process group of its own, which kill_tree kills whole
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // the C library's own (the libc crate is a Linux-only dependency here)
        unsafe extern "C" {
            fn setsid() -> i32;
        }
        // SAFETY: setsid is async-signal-safe and touches no memory of the parent
        unsafe {
            cmd.pre_exec(|| {
                if setsid() < 0 {
                    return Err(io::Error::last_os_error());
                }
                Ok(())
            });
        }
    }
    let t0 = Instant::now();
    let mut ch = cmd.spawn()?;
    let pid = ch.id();
    if let (Some(b), Some(mut w)) = (input, ch.stdin.take()) {
        // on a thread: a program that does not read must not hold this one up
        thread::spawn(move || {
            let _ = w.write_all(&b);
        });
    }
    let so = ch.stdout.take().unwrap();
    let se = ch.stderr.take().unwrap();
    let (ko, ke) = (
        Arc::new(Mutex::new(Keep::new(max))),
        Arc::new(Mutex::new(Keep::new(CUT))),
    );
    // the readers say when their pipe closed; what they read so far is in ko/ke either way
    let (dtx, drx) = mpsc::channel::<()>();
    let (k, d) = (ko.clone(), dtx.clone());
    thread::spawn(move || {
        pump(so, &k, None);
        let _ = d.send(());
    });
    let k = ke.clone();
    thread::spawn(move || {
        pump(se, &k, live);
        let _ = dtx.send(());
    });
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(ch.wait());
    });
    // the child has a process group of its own, so Ctrl-C does not reach it: stop it here when
    // the time limit passes or the user pressed Ctrl-C (agent::STOP)
    let mut timed_out = false;
    let st = loop {
        match rx.recv_timeout(Duration::from_millis(200)) {
            Ok(r) => break r?,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                let stop = crate::tasks::stopped();
                if stop || t0.elapsed() >= limit {
                    timed_out = !stop;
                    kill_tree(pid);
                    break rx.recv().map_err(io::Error::other)??;
                }
            }
            Err(e) => return Err(io::Error::other(e)),
        }
    };
    // what the step left running in its group (nohup, &) dies with it: it could otherwise swap a
    // lab folder for a link while pacwiz writes there. A grandchild that called setsid has a
    // session of its own and escapes this, under every sandbox; on Windows a pid is reused too
    // soon to kill by it after the exit.
    #[cfg(unix)]
    kill_tree(pid);
    // a daemonised grandchild (setsid, nohup) can hold the pipes open for ever: wait a little,
    // then take what came (CWE-835)
    let end = Instant::now() + DRAIN;
    let mut open = 2;
    while open > 0 && !crate::tasks::stopped() {
        let left = end.saturating_duration_since(Instant::now());
        match drx.recv_timeout(left.min(Duration::from_millis(200))) {
            Ok(()) => open -= 1,
            Err(mpsc::RecvTimeoutError::Timeout) if !left.is_zero() => {}
            Err(_) => break,
        }
    }
    let text = |k: &Mutex<Keep>| k.lock().map(|mut k| k.text()).unwrap_or_default();
    let mut stderr = text(&ke);
    if open > 0 {
        stderr.push_str(
            "\n[output still open after the program ended: a background process kept it]",
        );
    }
    Ok(Out {
        status: st.code().unwrap_or(-1),
        stdout: text(&ko),
        stderr,
        secs: t0.elapsed().as_secs_f64(),
        timed_out,
    })
}

/// Lab folders are writable by the model's sandboxed code, which can plant a symlink (to
/// ~/.ssh/id_ed25519, /dev/zero), a FIFO or a hard link under a name pacwiz itself reads or
/// writes there unsandboxed (CWE-59, CWE-400). These open such files only as what they claim to
/// be: a regular file, not a link, with one name.
#[cfg(target_os = "linux")]
const NOFOLLOW: i32 = libc::O_NOFOLLOW | libc::O_NONBLOCK;
// the BSDs and macOS share these values; libc is a dependency on Linux only
#[cfg(all(unix, not(target_os = "linux")))]
const NOFOLLOW: i32 = 0x0100 | 0x0004;

fn plain(f: fs::File, p: &Path) -> io::Result<fs::File> {
    let m = f.metadata()?;
    #[cfg(unix)]
    let one = std::os::unix::fs::MetadataExt::nlink(&m) == 1;
    // Windows std has no stable link count; the AppContainer cannot link to user files
    #[cfg(not(unix))]
    let one = true;
    if m.is_file() && one {
        Ok(f)
    } else {
        Err(io::Error::other(format!(
            "{}: not a plain file (a link, a device or a pipe), left alone",
            p.display()
        )))
    }
}

fn opts() -> OpenOptions {
    let mut o = OpenOptions::new();
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut o, NOFOLLOW);
    // the link itself, not what it points to; plain() then refuses it
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::custom_flags(
        &mut o,
        windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT,
    );
    o
}

/// Refuses `p` unless every folder between `root` and it is a real folder: the model's code can
/// swap lab/go or lab/node for a link to ~/.ssh, and O_NOFOLLOW only guards the last name.
/// checked by name, then opened by name; code that swaps a folder for a link between
/// the check and the open (two system calls) still wins for reads. Writes on Linux and macOS go
/// through folder handles (see at), and a step's leftover processes are killed when it ends.
fn inside(root: &Path, p: &Path) -> io::Result<()> {
    walk(root, p.parent().unwrap_or(root), false)
}

/// Make the folders from `root` down to `d`, refusing a link on the way (see inside); unlike
/// create_dir_all, which would make them wherever a planted link points.
pub fn make_dirs(root: &Path, d: &Path) -> io::Result<()> {
    walk(root, d, true)
}

fn walk(root: &Path, to: &Path, make: bool) -> io::Result<()> {
    let rel = to
        .strip_prefix(root)
        .map_err(|_| io::Error::other(format!("{}: not under {}", to.display(), root.display())))?;
    let mut d = root.to_path_buf();
    for c in rel.components() {
        if !matches!(c, std::path::Component::Normal(_)) {
            return Err(io::Error::other(format!(
                "{}: not a plain path",
                to.display()
            )));
        }
        d.push(c);
        if make {
            match fs::create_dir(&d) {
                Err(e) if e.kind() != io::ErrorKind::AlreadyExists => return Err(e),
                _ => {}
            }
        }
        let m = fs::symlink_metadata(&d)?;
        if !m.is_dir() || m.file_type().is_symlink() {
            return Err(io::Error::other(format!(
                "{}: not a folder (a link?), left alone",
                d.display()
            )));
        }
    }
    Ok(())
}

/// Open a file in a lab folder for reading, refusing links, devices and pipes.
pub fn open_lab_file(root: &Path, p: &Path) -> io::Result<fs::File> {
    inside(root, p)?;
    plain(opts().read(true).open(p)?, p)
}

/// At most `limit` bytes of a file in a lab folder, as text (see open_lab_file).
pub fn read_lab_file(root: &Path, p: &Path, limit: u64) -> io::Result<String> {
    let mut b = Vec::new();
    open_lab_file(root, p)?.take(limit).read_to_end(&mut b)?;
    String::from_utf8(b).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

/// Write a file in a lab folder afresh: whatever is under the name (a planted link) goes first,
/// and the new file is made new, so nothing outside the lab is written through it.
pub fn write_lab_file(root: &Path, p: &Path, b: impl AsRef<[u8]>) -> io::Result<()> {
    inside(root, p)?;
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    return at::write(root, p, b.as_ref());
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        match fs::remove_file(p) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
        let mut o = opts();
        o.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
        o.open(p)?.write_all(b.as_ref())
    }
}

/// write_lab_file by folder handles: each folder from the root down is opened without following
/// a link, and the file is made in the last one, so swapping a folder for a link after inside()
/// checked it no longer redirects the write.
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod at {
    use std::ffi::{c_int, CString};
    use std::fs::File;
    use std::io::{self, Write};
    use std::os::fd::{AsRawFd, FromRawFd};
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;

    #[cfg(target_os = "linux")]
    use libc::{
        openat, unlinkat, O_CLOEXEC as CLOEXEC, O_CREAT as CREAT, O_DIRECTORY as DIR,
        O_EXCL as EXCL, O_NOFOLLOW as NOFOLLOW, O_WRONLY as WRONLY,
    };
    // the C library's own (the libc crate is a Linux-only dependency here)
    #[cfg(target_os = "macos")]
    unsafe extern "C" {
        fn openat(fd: c_int, p: *const std::ffi::c_char, flags: c_int, ...) -> c_int;
        fn unlinkat(fd: c_int, p: *const std::ffi::c_char, flags: c_int) -> c_int;
    }
    #[cfg(target_os = "macos")]
    const WRONLY: c_int = 0x1;
    #[cfg(target_os = "macos")]
    const CREAT: c_int = 0x200;
    #[cfg(target_os = "macos")]
    const EXCL: c_int = 0x800;
    #[cfg(target_os = "macos")]
    const NOFOLLOW: c_int = 0x100;
    #[cfg(target_os = "macos")]
    const DIR: c_int = 0x100000;
    #[cfg(target_os = "macos")]
    const CLOEXEC: c_int = 0x1000000;

    fn open(d: &File, name: &std::ffi::OsStr, flags: c_int) -> io::Result<File> {
        let c = CString::new(name.as_bytes()).map_err(io::Error::other)?;
        // SAFETY: c is a valid C string and d an open folder; the fd returned is ours alone
        let fd = unsafe {
            openat(
                d.as_raw_fd(),
                c.as_ptr(),
                flags | NOFOLLOW | CLOEXEC,
                0o600 as std::ffi::c_uint,
            )
        };
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: fd was just opened and is owned by nothing else
        Ok(unsafe { File::from_raw_fd(fd) })
    }

    pub fn write(root: &Path, p: &Path, b: &[u8]) -> io::Result<()> {
        // inside() has checked the path is under root, in plain names
        let rel = p.strip_prefix(root).map_err(io::Error::other)?;
        let mut names: Vec<_> = rel.iter().collect();
        let name = names
            .pop()
            .ok_or_else(|| io::Error::other("no file name"))?;
        let mut d = File::open(root)?;
        for n in names {
            d = open(&d, n, DIR).map_err(|e| {
                io::Error::other(format!(
                    "{}: not a folder (a link?), left alone: {e}",
                    p.display()
                ))
            })?;
        }
        let c = CString::new(name.as_bytes()).map_err(io::Error::other)?;
        // SAFETY: as in open
        if unsafe { unlinkat(d.as_raw_fd(), c.as_ptr(), 0) } < 0 {
            let e = io::Error::last_os_error();
            if e.kind() != io::ErrorKind::NotFound {
                return Err(e);
            }
        }
        open(&d, name, WRONLY | CREAT | EXCL)?.write_all(b)
    }
}

/// Write a file under a folder the user named (not a lab): links below it are refused, as in a
/// lab, but nothing already there is deleted; a link or hard link at the name is left alone.
pub fn write_under(root: &Path, p: &Path, b: impl AsRef<[u8]>) -> io::Result<()> {
    inside(root, p)?;
    let mut o = opts();
    // not truncated on open: a hard link is refused by plain() before anything is cut
    o.write(true).create(true);
    let mut f = plain(o.open(p)?, p)?;
    f.set_len(0)?;
    f.write_all(b.as_ref())
}

/// Append to a file in a lab folder (made if missing), refusing links and hard links.
pub fn append_lab_file(root: &Path, p: &Path, b: impl AsRef<[u8]>) -> io::Result<()> {
    inside(root, p)?;
    let mut o = opts();
    o.append(true).create(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    plain(o.open(p)?, p)?.write_all(b.as_ref())
}

/// Most a lab's record is read to (it grows by at most 2 * CUT a step).
pub const LOG_MAX: u64 = 256 << 20;
/// Most a small lab file (package lists, manifests) is read to.
pub const SMALL_MAX: u64 = 4 << 20;

/// Where pacwiz keeps labs, skills and records: $PACWIZ_HOME, else the platform data folder.
pub fn home() -> PathBuf {
    if let Some(h) = std::env::var_os("PACWIZ_HOME") {
        return PathBuf::from(h);
    }
    let h = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    if cfg!(windows) {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or(h)
            .join("pacwiz")
    } else if cfg!(target_os = "macos") {
        h.join("Library/Application Support/pacwiz")
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| h.join(".local/share"))
            .join("pacwiz")
    }
}

/// home(), made if it is not there and closed to other users (0700 on Unix): labs hold questions,
/// data and what the model said, and the sessions what was asked (CWE-276).
pub fn private_home() -> PathBuf {
    let h = home();
    close_to_others(&h);
    h
}

fn close_to_others(d: &Path) {
    let _ = fs::create_dir_all(d);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if fs::metadata(d).is_ok_and(|m| m.permissions().mode() & 0o077 != 0) {
            let _ = fs::set_permissions(d, fs::Permissions::from_mode(0o700));
        }
    }
}

pub fn rscript() -> String {
    std::env::var("PACWIZ_RSCRIPT").unwrap_or_else(|_| "Rscript".into())
}

pub fn cran() -> String {
    std::env::var("PACWIZ_CRAN").unwrap_or_else(|_| "https://cloud.r-project.org".into())
}

/// CRAN package names: letters, digits, dots; start with a letter; no trailing dot.
pub fn valid_pkg(p: &str) -> bool {
    let b = p.as_bytes();
    !b.is_empty()
        && b.len() <= 64
        && b[0].is_ascii_alphabetic()
        && b[b.len() - 1] != b'.'
        && b.iter().all(|c| c.is_ascii_alphanumeric() || *c == b'.')
}

/// GitHub / r-universe user names: letters, digits, hyphens.
pub fn valid_user(u: &str) -> bool {
    !u.is_empty() && u.len() <= 39 && u.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
}

/// R code that installs `pkgs` into the library `lib` (an R expression), with dependencies:
/// "pkg" from CRAN, "user/pkg" from that r-universe (then CRAN for its dependencies),
/// "github:owner/repo[/subdir][@ref]" from GitHub through the remotes package.
pub fn install_code(lib: &str, pkgs: &[String]) -> Result<String, String> {
    if pkgs.is_empty() {
        return Err("no packages given".into());
    }
    let (mut names, mut repos, mut gh) = (vec![], vec![], vec![]);
    for p in pkgs {
        if let Some(spec) = p.strip_prefix("github:") {
            if !valid_github(spec) {
                return Err(format!(
                    "not a GitHub spec (owner/repo[/subdir][@ref]): {p:?}"
                ));
            }
            gh.push(rq(spec));
            continue;
        }
        let (user, name) = match p.split_once('/') {
            Some((u, n)) => (Some(u), n),
            None => (None, p.as_str()),
        };
        if !valid_pkg(name) || user.is_some_and(|u| !valid_user(u)) {
            return Err(format!(
                "not a package name (use pkg, user/pkg or github:owner/repo): {p:?}"
            ));
        }
        if let Some(u) = user {
            let r = rq(&format!("https://{u}.r-universe.dev"));
            if !repos.contains(&r) {
                repos.push(r);
            }
        }
        names.push(rq(name));
    }
    repos.push(rq(&cran()));
    let mut code = format!(
        "lib <- {lib}\n# the user agent R itself sends, so package managers that serve binaries by R version (Posit) can\nif (is.null(getOption(\"HTTPUserAgent\")) || !grepl(\"^R/\", getOption(\"HTTPUserAgent\"))) options(HTTPUserAgent = sprintf(\"R/%s R (%s)\", getRversion(), paste(getRversion(), R.version[[\"platform\"]], R.version[[\"arch\"]], R.version[[\"os\"]])))\nrepos <- c({})\nnc <- max(1L, parallel::detectCores() - 1L)\nwant <- c({})\n# present is not enough: one older than CRAN's or r-universe's is installed again, newest\nip <- utils::installed.packages()\nip <- ip[!duplicated(ip[, \"Package\"]), , drop = FALSE]\nneed <- setdiff(want, rownames(ip))\nhave <- intersect(setdiff(want, need), rownames(ip))\nap <- if (length(have)) tryCatch(utils::available.packages(repos = repos), error = function(e) NULL)\nif (!is.null(ap)) for (p in intersect(have, rownames(ap))) {{\n  if (isTRUE(tryCatch(package_version(ip[p, \"Version\"]) < package_version(ap[p, \"Version\"]), error = function(e) FALSE))) {{\n    message(\"newer: \", p, \" \", ip[p, \"Version\"], \" -> \", ap[p, \"Version\"], \", installing it\")\n    need <- c(need, p)\n  }}\n}}\nif (length(need)) utils::install.packages(need, lib = lib, repos = repos, Ncpus = nc)\n",
        repos.join(", "),
        names.join(", ")
    );
    if !gh.is_empty() {
        code.push_str(&format!(
            "if (!requireNamespace(\"remotes\", quietly = TRUE)) utils::install.packages(\"remotes\", lib = lib, repos = repos)\n# on CI with no token of its own, remotes sends a bundled one GitHub rejects (401): ask anonymously\nif (!nzchar(Sys.getenv(\"GITHUB_PAT\")) && !nzchar(Sys.getenv(\"GITHUB_TOKEN\"))) Sys.unsetenv(\"CI\")\nfor (g in c({})) want <- c(want, remotes::install_github(g, lib = lib, repos = repos, upgrade = \"never\", dependencies = NA, Ncpus = nc))\n",
            gh.join(", ")
        ));
    }
    code.push_str("ok <- vapply(want, requireNamespace, NA, quietly = TRUE)\nprint(data.frame(package = want, installed = ok, version = vapply(want, function(p) if (requireNamespace(p, quietly = TRUE)) utils::packageDescription(p, fields = \"Version\") else NA_character_, \"\"), row.names = NULL))\nif (!all(ok)) quit(status = 1)\n");
    Ok(code)
}

/// "owner/repo", "owner/repo/subdir", optionally "@ref".
pub fn valid_github(spec: &str) -> bool {
    let (path, rf) = spec.split_once('@').unwrap_or((spec, "main"));
    let ok = |s: &str, extra: &[u8]| {
        !s.is_empty()
            && s.bytes()
                .all(|c| c.is_ascii_alphanumeric() || extra.contains(&c))
    };
    let parts: Vec<&str> = path.split('/').collect();
    parts.len() >= 2
        && valid_user(parts[0])
        && parts[1..]
            .iter()
            .all(|p| ok(p, b"._-") && !p.contains("..") && *p != ".")
        && ok(rf, b"._-/")
        && !rf.contains("..")
}

/// install.packages progress lines worth showing live.
pub fn progress(l: &str) -> bool {
    l.starts_with("* installing")
        || l.starts_with("* DONE")
        || l.starts_with("ERROR")
        || l.contains("fatal error:")
        || l.starts_with("Warning: installation of")
}

impl Lab {
    pub fn new(home: &Path, allow_install: bool) -> io::Result<Lab> {
        Lab::open(home.join("labs").join(now_id()), allow_install)
    }

    /// Open (or create) a lab folder; steps continue after the existing log.
    pub fn open(dir: PathBuf, allow_install: bool) -> io::Result<Lab> {
        let lib = dir.join("lib");
        fs::create_dir_all(&lib)?;
        let step = read_lab_file(&dir, &dir.join("log.jsonl"), LOG_MAX)
            .map(|s| s.lines().count() as u32)
            .unwrap_or(0);
        let timeout = std::env::var("PACWIZ_TIMEOUT")
            .ok()
            .and_then(|s| s.parse().ok())
            .map(Duration::from_secs)
            .unwrap_or(Duration::from_secs(300));
        Ok(Lab {
            dir,
            lib,
            allow_install,
            timeout,
            live: std::env::var_os("PACWIZ_QUIET").is_none(),
            interactive: false,
            here: false,
            allow_update: false,
            allow_net: std::env::var("PACWIZ_NET").is_ok_and(|v| v == "1"),
            step,
            tainted: Default::default(),
        })
    }

    pub fn id(&self) -> String {
        self.dir
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    /// Run R code in a fresh process with the lab library first on the library path.
    pub fn run_r(&mut self, kind: &str, code: &str, input: &Value) -> Out {
        self.step += 1;
        let n = self.step;
        let code_f = self.dir.join(format!("{n:03}-{kind}.R"));
        let wrap_f = self.dir.join(format!("{n:03}-{kind}.run.R"));
        let pkgs_f = self.dir.join(format!("{n:03}-{kind}.pkgs"));
        let wrap = format!(
            "tryCatch(source({}, echo = FALSE, print.eval = TRUE, encoding = \"UTF-8\"),\n  finally = {{\n    p <- sort(loadedNamespaces())\n    v <- vapply(p, function(x) tryCatch(utils::packageDescription(x, fields = \"Version\"), error = function(e) \"?\"), \"\")\n    writeLines(c(paste(\"R\", format(getRversion()), sep = \"\\t\"), paste(p, v, sep = \"\\t\")), {})\n  }})\n",
            rpath(&code_f),
            rpath(&pkgs_f)
        );
        let out = match write_lab_file(&self.dir, &code_f, code)
            .and_then(|_| write_lab_file(&self.dir, &wrap_f, wrap))
        {
            Err(e) => Out {
                status: -1,
                stderr: format!("cannot write lab files: {e}"),
                ..Default::default()
            },
            Ok(_) => {
                let sep = if cfg!(windows) { ";" } else { ":" };
                let mut libs = self.lib.to_string_lossy().into_owned();
                if let Ok(old) = std::env::var("R_LIBS") {
                    if !old.is_empty() {
                        libs = format!("{libs}{sep}{old}");
                    }
                }
                let mut cmd = Command::new(rscript());
                if self.here {
                    // your own R: your libraries and start-up files, in the folder you are in
                    let cwd = std::env::current_dir().unwrap_or_else(|_| self.dir.clone());
                    cmd.arg(&wrap_f).current_dir(cwd).env_remove("R_TESTS");
                } else {
                    cmd.arg("--vanilla")
                        .arg(&wrap_f)
                        .current_dir(&self.dir)
                        .env("R_LIBS", libs)
                        .env_remove("R_TESTS");
                }
                let live = (self.live && kind == "install").then_some(progress as fn(&str) -> bool);
                exec_live(&mut cmd, self.timeout, live).unwrap_or_else(|e| Out {
                    status: -1,
                    stderr: format!(
                        "cannot start {}: {e} (install R, or set PACWIZ_RSCRIPT)",
                        rscript()
                    ),
                    ..Default::default()
                })
            }
        };
        let pkgs: Vec<String> = read_lab_file(&self.dir, &pkgs_f, SMALL_MAX)
            .map(|s| s.lines().map(|l| l.replace('\t', " ")).collect())
            .unwrap_or_default();
        self.log(json!({
            "step": n, "tool": kind, "input": input, "status": out.status,
            "timed_out": out.timed_out, "secs": (out.secs * 1000.0).round() / 1000.0,
            "stdout": out.stdout, "stderr": out.stderr, "pkgs": pkgs,
        }));
        out
    }

    /// Install packages into the lab library (see install_code). On a build failure caused by a
    /// missing system library, offers to install it (interactive only) and retries once.
    pub fn install(&mut self, pkgs: &[String]) -> Out {
        let code = match install_code(&rpath(&self.lib), pkgs) {
            Ok(c) => c,
            Err(m) => {
                return Out {
                    status: 2,
                    stderr: m,
                    ..Default::default()
                }
            }
        };
        let mut out = self.run_r("install", &code, &json!({ "pkgs": pkgs }));
        if !out.ok() {
            let log = format!("{}\n{}", out.stdout, out.stderr);
            if self.interactive && crate::sys::offer(&log) {
                out = self.run_r("install", &code, &json!({ "pkgs": pkgs, "retry": true }));
            } else {
                let h = crate::sys::hints(&log);
                if !h.is_empty() {
                    out.stderr.push_str(&format!("\n{h}"));
                }
            }
        }
        out
    }

    /// The next step number (steps count across every language in the lab).
    pub fn next_step(&mut self) -> u32 {
        self.step += 1;
        self.step
    }

    /// Append one step to the lab record.
    pub fn record(&self, n: u32, kind: &str, input: &Value, out: &Out, pkgs: Vec<String>) {
        self.log(json!({
            "step": n, "tool": kind, "input": input, "status": out.status,
            "timed_out": out.timed_out, "secs": (out.secs * 1000.0).round() / 1000.0,
            "stdout": out.stdout, "stderr": out.stderr, "pkgs": pkgs,
        }));
    }

    fn log(&self, rec: Value) {
        let _ = append_lab_file(&self.dir, &self.dir.join("log.jsonl"), format!("{rec}\n"));
    }
}

/// Re-run every install and run step of a recorded lab in a new lab; report which outputs changed.
pub fn replay(home: &Path, src: &Path) -> io::Result<(String, bool)> {
    // the steps in a record were written by the model (or by anyone who can write the file): they
    // run sandboxed like a tool call, and not at all where there is no sandbox
    if crate::sandbox::mode() != "off" && crate::sandbox::kind().is_none() {
        return Err(io::Error::other("no working sandbox here, so the recorded steps were not run: install bubblewrap, or use a kernel with Landlock ABI 3 (Linux 6.2 or later), or set PACWIZ_SANDBOX=off to run them without a sandbox"));
    }
    let log = read_lab_file(src, &src.join("log.jsonl"), LOG_MAX)?;
    let mut lab = Lab::new(home, true)?;
    let uhome = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    let cwd = std::env::current_dir().unwrap_or_default();
    let mut rep = format!("replay of {} in lab {}\n", src.display(), lab.id());
    let mut same = true;
    for line in log.lines() {
        let r: Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(_) => continue,
        };
        let step = r["step"].as_u64().unwrap_or(0);
        // the network only for installs, as for tool calls
        let net = lab.allow_net || r["tool"] == "install";
        let _sandbox = crate::sandbox::Guard::new(crate::sandbox::policy(
            &uhome, &lab.dir, lab.here, net, &cwd, home,
        ));
        let out = match r["tool"].as_str() {
            Some("install") => {
                let p: Vec<String> = r["input"]["pkgs"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(|x| x.as_str().map(String::from))
                            .collect()
                    })
                    .unwrap_or_default();
                crate::poly::install(&mut lab, &p)
            }
            Some("run") => crate::poly::run(
                &mut lab,
                r["input"]["lang"].as_str().unwrap_or("r"),
                r["input"]["code"].as_str().unwrap_or(""),
            ),
            _ => continue,
        };
        let was = r["stdout"].as_str().unwrap_or("");
        // installs print timings and download sizes: compare whether they worked; runs: the output too
        let worked = out.ok() == (r["status"] == 0);
        let eq = if r["tool"] == "install" {
            worked
        } else {
            worked && out.stdout == was
        };
        same &= eq;
        rep.push_str(&format!(
            "step {step} {}: {} ({:.1} s)\n",
            r["tool"].as_str().unwrap_or("?"),
            if eq { "same" } else { "DIFFERENT" },
            out.secs
        ));
        if !eq {
            rep.push_str(&format!(
                "  before: {}\n  now:    {}\n",
                clip(was.trim(), 400),
                clip(out.stdout.trim(), 400)
            )); // why it differs, when the step itself said so
            if !out.stderr.trim().is_empty() {
                rep.push_str(&format!(
                    "  messages: {}\n",
                    crate::guard::term(&clip(out.stderr.trim(), 400))
                ));
            }
        }
    }
    Ok((rep, same))
}

/// Cells a spreadsheet would run as a formula (CSV injection), in the CSV and TSV files under `dir`
/// changed since `since`: text starting with = + - @ (not a plain number), a tab or a carriage
/// return. Opened in Excel or LibreOffice, `=HYPERLINK(...)` or `=cmd|...` acts. Each finding is
/// "file: cell"; at most a few per file, and large files are read only in part.
pub fn formula_cells(dir: &Path, since: std::time::SystemTime) -> Vec<String> {
    fn risky(c: &str) -> bool {
        let c = c.trim_matches('"');
        let Some(f) = c.chars().next() else {
            return false;
        };
        match f {
            '=' | '@' | '\t' | '\r' => c.len() > 1,
            '+' | '-' => c.len() > 1 && c.trim().parse::<f64>().is_err(),
            _ => false,
        }
    }
    let mut out = vec![];
    let mut stack = vec![(dir.to_path_buf(), 0)];
    while let Some((d, depth)) = stack.pop() {
        let Ok(rd) = fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            // not followed: a link here may point anywhere (open_lab_file refuses it too)
            let Ok(m) = e.metadata() else { continue };
            if m.is_dir() {
                if depth < 3 && !p.ends_with("node_modules") && !p.ends_with("lib") {
                    stack.push((p, depth + 1));
                }
                continue;
            }
            let ext = p
                .extension()
                .and_then(|x| x.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if !m.is_file()
                || !matches!(ext.as_str(), "csv" | "tsv")
                || m.modified().map_or(true, |t| t < since)
            {
                continue;
            }
            let Ok(f) = open_lab_file(dir, &p) else {
                continue;
            };
            let sep = if ext == "tsv" { '\t' } else { ',' };
            let mut found = vec![];
            for line in std::io::BufRead::lines(std::io::BufReader::new(f.take(20 << 20)))
                .map_while(Result::ok)
                .take(100_000)
            {
                for cell in line.split(sep) {
                    if risky(cell) && found.len() < 3 {
                        found.push(cell.chars().take(60).collect::<String>());
                    }
                }
                if found.len() >= 3 {
                    break;
                }
            }
            if !found.is_empty() {
                // the same on every system: what the model reads should not change with it
                let name = p
                    .strip_prefix(dir)
                    .unwrap_or(&p)
                    .display()
                    .to_string()
                    .replace('\\', "/");
                out.push(format!("{name}: {}", found.join(" | ")));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clip_keeps_ends_and_char_boundaries() {
        let s = "é".repeat(100);
        let c = clip(&s, 51);
        assert!(c.starts_with('é') && c.ends_with('é') && c.contains("bytes cut"));
        assert_eq!(clip("short", 10), "short");
    }

    #[test]
    fn pkg_names() {
        for ok in ["fixest", "data.table", "R6", "a"] {
            assert!(valid_pkg(ok), "{ok}");
        }
        for bad in ["", "1abc", "abc.", "a b", "x;system('rm')", "a\"b", "ä"] {
            assert!(!valid_pkg(bad), "{bad}");
        }
    }

    #[test]
    fn install_rejects_bad_names_before_running_r() {
        let home = std::env::temp_dir().join(format!("pacwiz-test-inst-{}", now_id()));
        let mut lab = Lab::new(&home, true).unwrap();
        for bad in ["a/b/c", "bad user/pkg", "user/1pkg", "x\";q()"] {
            let o = lab.install(&[bad.to_string()]);
            assert_eq!(o.status, 2, "{bad}");
        }
        assert!(lab.install(&[]).stderr.contains("no packages"));
        assert!(!lab.dir.join("log.jsonl").exists());
        let _ = fs::remove_dir_all(home);
    }

    #[test]
    fn github_specs_and_header_hints() {
        for ok in [
            "oyvble/euroformix",
            "a-b/c.d/sub/dir",
            "o/r@v1.2",
            "o/r@feature/x",
        ] {
            assert!(valid_github(ok), "{ok}");
        }
        for bad in [
            "o",
            "o/",
            "o/r@",
            "o/../x",
            "o/r@a..b",
            "o/r;rm",
            "bad user/r",
            "o/r@x y",
            "2/2..",
            "o/..r",
        ] {
            assert!(!valid_github(bad), "{bad}");
        }
        assert!(progress("* installing *source* package 'fs' ...") && !progress("gcc -O2 x.c"));
    }

    #[test]
    fn r_literal_escapes() {
        assert_eq!(rq("a\"b\\c\n"), "\"a\\\"b\\\\c\\n\"");
    }

    #[cfg(unix)]
    #[test]
    fn exec_timeout_kills() {
        let mut c = Command::new("sh");
        c.args(["-c", "sleep 30 & sleep 30"]);
        let o = exec(&mut c, Duration::from_millis(300)).unwrap();
        assert!(o.timed_out && o.secs < 5.0, "{o:?}");
    }

    fn have_r() -> bool {
        Command::new(rscript()).arg("--version").output().is_ok()
    }

    fn tmp_home(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("pacwiz-test-{tag}-{}", now_id()));
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn r_run_ok_error_and_record() {
        if !have_r() {
            eprintln!("skip: no Rscript");
            return;
        }
        let home = tmp_home("run");
        let mut lab = Lab::new(&home, false).unwrap();
        let o = lab.run_r(
            "run",
            "x <- 1 + 1\nx\nwarning('careful')",
            &json!({"code": "x"}),
        );
        assert!(o.ok(), "{o:?}");
        assert!(o.stdout.contains("[1] 2"));
        assert!(o.stderr.contains("careful"));
        let e = lab.run_r("run", "stop('boom')", &json!({}));
        assert!(!e.ok() && e.stderr.contains("boom"));
        let log = fs::read_to_string(lab.dir.join("log.jsonl")).unwrap();
        assert_eq!(log.lines().count(), 2);
        let first: Value = serde_json::from_str(log.lines().next().unwrap()).unwrap();
        assert!(first["pkgs"][0].as_str().unwrap().starts_with("R "));
        // reopening continues the step count
        let lab2 = Lab::open(lab.dir.clone(), false).unwrap();
        assert_eq!(lab2.step, 2);
        let _ = fs::remove_dir_all(home);
    }

    #[test]
    fn r_timeout_and_replay() {
        // replay runs steps sandboxed (the launcher is the pacwiz binary: sandbox::launcher)
        // with no sandbox at all on this machine it rightly refuses to run them
        if crate::sandbox::kind().is_none() {
            return;
        }
        if !have_r() {
            return;
        }
        let home = tmp_home("replay");
        let mut lab = Lab::new(&home, false).unwrap();
        lab.timeout = Duration::from_secs(2);
        let o = lab.run_r("run", "Sys.sleep(20)", &json!({"code": "Sys.sleep(20)"}));
        assert!(o.timed_out && o.secs < 10.0);
        let mut lab = Lab::new(&home, false).unwrap();
        lab.run_r(
            "run",
            "set.seed(1); round(mean(rnorm(100)), 6)",
            &json!({"code": "set.seed(1); round(mean(rnorm(100)), 6)"}),
        );
        let (rep, same) = replay(&home, &lab.dir).unwrap();
        assert!(same, "{rep}");
        let _ = fs::remove_dir_all(home);
    }

    #[test]
    fn what_the_model_reads_of_a_run() {
        let o = |stdout: &str, stderr: &str, status: i32, timed_out: bool| Out {
            status,
            stdout: stdout.into(),
            stderr: stderr.into(),
            secs: 3.2,
            timed_out,
        };
        assert_eq!(o("a\n", "", 0, false).text(), "a");
        assert_eq!(o("", "E\n", 0, false).text(), "--- messages ---\nE");
        assert_eq!(o("a", "E", 0, false).text(), "a\n--- messages ---\nE");
        assert_eq!(
            o("a", " \n", 0, false).text(),
            "a",
            "blank messages are none"
        );
        assert_eq!(o("a", "", 1, false).text(), "a\n[exit status 1]");
        assert_eq!(
            o("a", "", 0, true).text(),
            "a\n[killed after 3 s time limit]"
        );
        assert_eq!(o("", "", 0, false).text(), "(no output)");
        assert!(o("", "", 0, false).ok() && !o("", "", 1, false).ok() && !o("", "", 0, true).ok());
    }

    #[test]
    fn output_is_kept_as_clip_would_cut_it() {
        // whatever the chunks, the head and tail kept give clip()'s text, without holding it all
        let e = "é".repeat(CUT);
        let a = "a".repeat(CUT);
        for s in [
            "short".to_string(),
            "x".repeat(CUT),
            "x".repeat(CUT + 1),
            e.clone(),
            format!("a{e}"),
            format!("{a}€{a}"),
            format!("{e}{a}{e}"),
        ] {
            for chunk in [1, 7, 4096, usize::MAX] {
                let mut k = Keep::new(CUT);
                for c in s.as_bytes().chunks(chunk.min(s.len()).max(1)) {
                    k.push(c);
                }
                assert!(k.head.len() + k.tail.len() <= CUT);
                assert_eq!(
                    k.text(),
                    clip(&s, CUT),
                    "{} bytes, chunks of {chunk}",
                    s.len()
                );
            }
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_background_process_holding_the_pipes_does_not_hang_exec() {
        // the child ends at once; what it left behind in its group dies with it
        let mut c = Command::new("sh");
        c.args(["-c", "echo hi; (sleep 30 &) ; exit 0"]);
        let t = Instant::now();
        let o = exec(&mut c, Duration::from_secs(60)).unwrap();
        assert!(t.elapsed() < Duration::from_secs(5), "{:?}", t.elapsed());
        assert_eq!(o.stdout, "hi\n");
        assert!(!o.stderr.contains("a background process kept it"), "{o:?}");
        // one in a session of its own escapes the group and keeps stdout open for 30 s
        if crate::prov::on_path("setsid") {
            let mut c = Command::new("sh");
            // a moment for setsid to leave the group before the step ends (else it dies with it)
            c.args(["-c", "echo hi; (setsid sleep 30 &) ; sleep 1; exit 0"]);
            let t = Instant::now();
            let o = exec(&mut c, Duration::from_secs(60)).unwrap();
            assert!(t.elapsed() < Duration::from_secs(15), "{:?}", t.elapsed());
            assert_eq!(o.stdout, "hi\n");
            assert!(o.stderr.contains("a background process kept it"), "{o:?}");
        }
        // a lot of output keeps its ends only
        let mut c = Command::new("sh");
        c.args([
            "-c",
            "echo start; yes 0123456789 | dd bs=1000 count=50000 2>/dev/null; echo; echo end",
        ]);
        let o = exec(&mut c, Duration::from_secs(60)).unwrap();
        assert!(o.stdout.starts_with("start\n") && o.stdout.ends_with("end\n"));
        assert!(o.stdout.len() < CUT + 100 && o.stdout.contains(" bytes cut ...]"));
    }

    /// A recorded step that writes outside the lab fails on replay: replay runs it sandboxed.
    #[cfg(unix)]
    #[test]
    fn replay_runs_steps_in_the_sandbox() {
        if crate::sandbox::kind().is_none() || !crate::prov::on_path("Rscript") {
            return;
        }
        // under the build folder: the temporary folders are writable by design
        let t = std::env::current_dir()
            .unwrap()
            .join("target")
            .join(format!("rep-{}", now_id()));
        if t.starts_with(std::env::temp_dir()) || t.starts_with("/tmp") {
            return;
        }
        let src = t.join("src");
        fs::create_dir_all(&src).unwrap();
        let bad = t.join("outside.txt");
        let code = format!("writeLines('x', {})", rpath(&bad));
        let rec = json!({"step": 1, "tool": "run", "input": {"lang": "r", "code": code},
                         "status": 0, "stdout": ""});
        let ok = json!({"step": 2, "tool": "run", "input": {"lang": "r", "code": "cat('ok')"},
                        "status": 0, "stdout": "ok"});
        fs::write(src.join("log.jsonl"), format!("{rec}\n{ok}\n")).unwrap();
        let (rep, same) = replay(&t.join("home"), &src).unwrap();
        assert!(!bad.exists(), "{rep}");
        // the same R runs fine inside the sandbox: the first step failed for writing outside
        assert!(!same && rep.contains("step 2 run: same"), "{rep}");
        let _ = fs::remove_dir_all(&t);
    }

    #[cfg(unix)]
    #[test]
    fn lab_files_are_plain_files_only() {
        let d = tmp_home("plain");
        let out = tmp_home("outside");
        let secret = out.join("secret");
        fs::write(&secret, "s3cret").unwrap();
        let p = d.join("x.pkgs");
        fs::write(&p, "ok").unwrap();
        assert_eq!(read_lab_file(&d, &p, 1).unwrap(), "o", "read to the limit");
        // a link to a file outside is not read, and not written through
        let l = d.join("001-run.R");
        std::os::unix::fs::symlink(&secret, &l).unwrap();
        assert!(read_lab_file(&d, &l, SMALL_MAX).is_err());
        assert!(open_lab_file(&d, &l).is_err());
        write_lab_file(&d, &l, "code").unwrap();
        assert_eq!(fs::read_to_string(&secret).unwrap(), "s3cret");
        assert_eq!(fs::read_to_string(&l).unwrap(), "code");
        assert!(!fs::symlink_metadata(&l).unwrap().file_type().is_symlink());
        let log = d.join("log.jsonl");
        std::os::unix::fs::symlink(&secret, &log).unwrap();
        assert!(append_lab_file(&d, &log, "x\n").is_err());
        assert_eq!(fs::read_to_string(&secret).unwrap(), "s3cret");
        // the record goes nowhere through it either
        let lab = Lab::open(d.clone(), false).unwrap();
        lab.record(1, "run", &json!({}), &Out::default(), vec![]);
        assert_eq!(fs::read_to_string(&secret).unwrap(), "s3cret");
        // a hard link to a file outside is refused both ways
        let h = d.join("h.pkgs");
        fs::hard_link(&secret, &h).unwrap();
        assert!(read_lab_file(&d, &h, SMALL_MAX).is_err());
        assert!(append_lab_file(&d, &h, "x").is_err());
        assert_eq!(fs::read_to_string(&secret).unwrap(), "s3cret");
        // a FIFO would hang open() and read(): refused at once
        let f = d.join("deps.txt");
        assert!(Command::new("mkfifo").arg(&f).status().unwrap().success());
        let t = Instant::now();
        assert!(read_lab_file(&d, &f, SMALL_MAX).is_err());
        assert!(t.elapsed() < Duration::from_secs(2));
        // and a link to a device
        let z = d.join("y.pkgs");
        std::os::unix::fs::symlink("/dev/zero", &z).unwrap();
        assert!(read_lab_file(&d, &z, SMALL_MAX).is_err());
        // formula_cells skips what is not a plain file
        let since = std::time::SystemTime::now() - Duration::from_secs(5);
        fs::write(out.join("o.csv"), "=1\n").unwrap();
        std::os::unix::fs::symlink(out.join("o.csv"), d.join("l.csv")).unwrap();
        assert!(formula_cells(&d, since).is_empty());
        // a lab subfolder swapped for a link: nothing outside is read, written or deleted
        let go = d.join("go");
        std::os::unix::fs::symlink(&out, &go).unwrap();
        assert!(write_lab_file(&d, &go.join("secret"), "x").is_err());
        assert!(append_lab_file(&d, &go.join("secret"), "x").is_err());
        assert!(read_lab_file(&d, &go.join("secret"), SMALL_MAX).is_err());
        assert!(write_under(&d, &go.join("secret"), "x").is_err());
        assert_eq!(fs::read_to_string(&secret).unwrap(), "s3cret");
        assert!(
            write_lab_file(&d, &out.join("secret"), "x").is_err(),
            "not under the root"
        );
        assert!(make_dirs(&d, &go.join("src")).is_err());
        assert!(!out.join("src").exists());
        make_dirs(&d, &d.join("rust/src")).unwrap();
        assert!(d.join("rust/src").is_dir());
        // a folder the user named: written into, but a planted link is not deleted or followed
        fs::create_dir_all(d.join("ex/sub")).unwrap();
        write_under(&d, &d.join("ex/sub/f"), "one").unwrap();
        write_under(&d, &d.join("ex/sub/f"), "2").unwrap();
        assert_eq!(fs::read_to_string(d.join("ex/sub/f")).unwrap(), "2");
        std::os::unix::fs::symlink(&secret, d.join("ex/k")).unwrap();
        assert!(write_under(&d, &d.join("ex/k"), "x").is_err());
        assert!(fs::symlink_metadata(d.join("ex/k"))
            .unwrap()
            .file_type()
            .is_symlink());
        assert_eq!(fs::read_to_string(&secret).unwrap(), "s3cret");
        let _ = fs::remove_dir_all(d);
        let _ = fs::remove_dir_all(out);
    }

    #[test]
    fn clip_cuts_the_middle_exactly() {
        assert_eq!(clip("abcdefghij", 4), "ab\n[... 6 bytes cut ...]\nij");
        // two-byte characters: both cuts move outwards to a character boundary
        assert_eq!(clip("ééééé", 6), "é\n[... 6 bytes cut ...]\né");
    }

    #[test]
    fn paths_names_and_places() {
        assert_eq!(rpath(Path::new("C:\\a\\b")), "\"C:/a/b\"");
        match std::env::var_os("PACWIZ_HOME") {
            Some(h) => assert_eq!(home(), PathBuf::from(h)),
            None => assert!(
                home().ends_with("pacwiz") && home().is_absolute(),
                "{:?}",
                home()
            ),
        }
        assert_eq!(
            rscript(),
            std::env::var("PACWIZ_RSCRIPT").unwrap_or("Rscript".into())
        );
        assert_eq!(
            cran(),
            std::env::var("PACWIZ_CRAN").unwrap_or("https://cloud.r-project.org".into())
        );
        let l = Lab::open(tmp_home("id").join("lab-7"), false).unwrap();
        assert_eq!(l.id(), "lab-7");
        for line in [
            "* installing *source* package 'x'",
            "* DONE (x)",
            "ERROR: compilation failed",
            "x.c:1: fatal error: y.h",
            "Warning: installation of package 'x' had non-zero exit status",
        ] {
            assert!(progress(line), "{line}");
        }
        assert!(!progress("installing") && !progress("  * DONE"));
    }

    #[test]
    fn install_code_by_source() {
        assert!(install_code("lib", &["github:not a spec".into()]).is_err());
        assert!(install_code("lib", &["bad user/pkg".into()]).is_err());
        let cran_only = install_code("lib", &["fixest".into()]).unwrap();
        assert!(cran_only.contains("want <- c(\"fixest\")") && !cran_only.contains("remotes"));
        let both = install_code("lib", &["u/pkg".into(), "github:o/r@v1".into()]).unwrap();
        assert!(both.contains("\"https://u.r-universe.dev\""), "{both}");
        assert!(both.contains("for (g in c(\"o/r@v1\"))") && both.contains("install_github"));
    }

    #[test]
    fn steps_are_numbered_and_recorded() {
        let mut l = Lab::open(tmp_home("rec").join("lab"), false).unwrap();
        assert_eq!((l.next_step(), l.next_step()), (1, 2));
        let out = Out {
            status: 0,
            stdout: "42".into(),
            stderr: String::new(),
            secs: 1.23456,
            timed_out: false,
        };
        l.record(
            2,
            "run",
            &json!({"code": "6*7"}),
            &out,
            vec!["R 4.5".into()],
        );
        let r: Value =
            serde_json::from_str(fs::read_to_string(l.dir.join("log.jsonl")).unwrap().trim())
                .unwrap();
        assert_eq!(r["step"], 2);
        assert_eq!(r["tool"], "run");
        assert_eq!(r["stdout"], "42");
        assert_eq!(r["secs"], 1.235);
        assert_eq!(r["pkgs"][0], "R 4.5");
        // a lab whose folder is gone says so instead of running
        let gone = l.dir.clone();
        fs::remove_dir_all(&gone).unwrap();
        let o = l.run_r("run", "1", &json!({}));
        assert_eq!(o.status, -1);
        assert!(o.stderr.starts_with("cannot write lab files"), "{o:?}");
    }

    #[test]
    fn replay_says_which_steps_changed() {
        // replay runs steps sandboxed (the launcher is the pacwiz binary: sandbox::launcher)
        // with no sandbox at all on this machine it rightly refuses to run them
        if crate::sandbox::kind().is_none() {
            return;
        }
        if !have_r() {
            return;
        }
        let home = tmp_home("replay2");
        let src = home.join("old");
        fs::create_dir_all(&src).unwrap();
        let rec = |step: u32, tool: &str, input: Value, status: i32, stdout: &str| {
            json!({"step": step, "tool": tool, "input": input, "status": status, "stdout": stdout})
                .to_string()
        };
        let log = [
            rec(1, "install", json!({"pkgs": ["1bad"]}), 2, ""),
            "not json".to_string(),
            rec(2, "find", json!({}), 0, ""),
            rec(3, "run", json!({"code": "cat(1)"}), 0, "1"),
            rec(4, "run", json!({"code": "cat(2)"}), 0, "3"),
            rec(5, "run", json!({"code": "stop('x')"}), 0, ""),
        ]
        .join("\n");
        fs::write(src.join("log.jsonl"), log).unwrap();
        let (rep, same) = replay(&home, &src).unwrap();
        assert!(!same, "{rep}");
        assert!(rep.contains("step 1 install: same"), "{rep}");
        assert!(!rep.contains("step 2"), "{rep}");
        assert!(rep.contains("step 3 run: same"), "{rep}");
        assert!(
            rep.contains("step 4 run: DIFFERENT") && rep.contains("  before: 3\n  now:    2"),
            "{rep}"
        );
        assert!(
            rep.contains("step 5 run: DIFFERENT"),
            "a step that worked and now fails: {rep}"
        );
        fs::write(
            src.join("log.jsonl"),
            rec(1, "run", json!({"code": "cat(1)"}), 0, "1"),
        )
        .unwrap();
        assert!(replay(&home, &src).unwrap().1);
        let _ = fs::remove_dir_all(home);
    }

    #[test]
    fn formula_cells_are_found_where_a_spreadsheet_would_run_them() {
        let d = tmp_home("cells");
        let before = std::time::SystemTime::now() - Duration::from_secs(5);
        fs::write(
            d.join("a.csv"),
            "x,y\n=1+1,2\n-3,+4\n-x,@\n\"=HYPERLINK()\",=\n",
        )
        .unwrap();
        fs::write(d.join("b.tsv"), "a\t+cmd\n").unwrap();
        fs::write(d.join("c.txt"), "=1\n").unwrap();
        fs::create_dir_all(d.join("lib")).unwrap();
        fs::write(d.join("lib").join("x.csv"), "=1\n").unwrap();
        fs::create_dir_all(d.join("1/2/3")).unwrap();
        fs::write(d.join("1/2/3/deep.csv"), "=1\n").unwrap();
        fs::create_dir_all(d.join("1/2/3/4")).unwrap();
        fs::write(d.join("1/2/3/4/deeper.csv"), "=1\n").unwrap();
        fs::write(d.join("many.csv"), "=a,=b,=c,=d\n").unwrap();
        let mut f = formula_cells(&d, before);
        f.sort();
        assert_eq!(
            f,
            [
                "1/2/3/deep.csv: =1",
                "a.csv: =1+1 | -x | \"=HYPERLINK()\"",
                "b.tsv: +cmd",
                "many.csv: =a | =b | =c",
            ]
        );
        let later = std::time::SystemTime::now() + Duration::from_secs(60);
        assert!(
            formula_cells(&d, later).is_empty(),
            "only files changed since"
        );
        let _ = fs::remove_dir_all(d);
    }

    #[cfg(unix)]
    #[test]
    fn the_home_folder_is_closed_to_others() {
        use std::os::unix::fs::PermissionsExt;
        let d = tmp_home("priv");
        fs::set_permissions(&d, fs::Permissions::from_mode(0o755)).unwrap();
        close_to_others(&d);
        assert_eq!(
            fs::metadata(&d).unwrap().permissions().mode() & 0o777,
            0o700
        );
        let new = d.join("new");
        close_to_others(&new);
        assert_eq!(
            fs::metadata(&new).unwrap().permissions().mode() & 0o777,
            0o700
        );
        let _ = fs::remove_dir_all(d);
    }
}
