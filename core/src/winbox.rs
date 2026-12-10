//! The Windows sandbox: an AppContainer, the isolation Windows gives Store apps. pacwiz starts
//! itself as `pacwiz __sandbox POLICY -- PROGRAM ARGS...`; this launcher creates (or reuses) the
//! pacwiz.sandbox AppContainer profile, grants it the folders the policy may write for this launch
//! (and read access to the program's own install folder when that is inside your profile), and
//! starts the program inside it, in a job that dies with the launcher. An AppContainer process cannot read your
//! profile, so credentials are out of reach without listing them; it has network only with the
//! internetClient capability, given when the policy allows network.

use serde_json::Value;
use std::ffi::{c_void, OsStr, OsString};
use std::os::windows::ffi::OsStrExt;
use std::path::{Component, Path, PathBuf, Prefix};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, LocalFree, HANDLE, WAIT_ABANDONED, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows_sys::Win32::Security::Authorization::{
    ConvertStringSidToSidW, GetNamedSecurityInfoW, ProgressInvokeNever, SetEntriesInAclW,
    TreeSetNamedSecurityInfoW, ACCESS_MODE, EXPLICIT_ACCESS_W, GRANT_ACCESS, NO_MULTIPLE_TRUSTEE,
    REVOKE_ACCESS, SE_FILE_OBJECT, TREE_SEC_INFO_SET, TRUSTEE_IS_SID, TRUSTEE_IS_WELL_KNOWN_GROUP,
    TRUSTEE_W,
};
use windows_sys::Win32::Security::Isolation::{
    CreateAppContainerProfile, DeriveAppContainerSidFromAppContainerName,
};
use windows_sys::Win32::Security::{
    ACL, DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, PSID, SECURITY_CAPABILITIES,
    SID_AND_ATTRIBUTES, SUB_CONTAINERS_AND_OBJECTS_INHERIT,
};
use windows_sys::Win32::Storage::FileSystem::{
    DefineDosDeviceW, GetLogicalDrives, DDD_EXACT_MATCH_ON_REMOVE, DDD_RAW_TARGET_PATH,
    DDD_REMOVE_DEFINITION,
};
use windows_sys::Win32::System::Console::{
    GetStdHandle, SetConsoleCtrlHandler, STD_ERROR_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE,
};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
    SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
};
use windows_sys::Win32::System::Threading::{
    CreateMutexW, CreateProcessW, DeleteProcThreadAttributeList, GetExitCodeProcess,
    InitializeProcThreadAttributeList, OpenProcess, ReleaseMutex, ResumeThread, TerminateProcess,
    UpdateProcThreadAttribute, WaitForSingleObject, CREATE_SUSPENDED, EXTENDED_STARTUPINFO_PRESENT,
    INFINITE, PROCESS_INFORMATION, PROCESS_SYNCHRONIZE,
    PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES, STARTF_USESTDHANDLES, STARTUPINFOEXW,
    STARTUPINFOW,
};

const NAME: &str = "pacwiz.sandbox";
// specific file rights, not GENERIC_*: what folders that already exist get must not depend on
// how generic bits are mapped when the grant is copied down to them
const GENERIC_ALL: u32 = 0x001F_01FF; // FILE_ALL_ACCESS
const READ_EXECUTE: u32 = 0x0012_00A9; // FILE_GENERIC_READ | FILE_GENERIC_EXECUTE
const INTERNET_CLIENT: &str = "S-1-15-3-1";
const SE_GROUP_ENABLED: u32 = 4;

fn wide(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain(Some(0)).collect()
}

/// One argument quoted the way the Windows C runtime splits a command line.
pub fn quote(a: &OsStr) -> Vec<u16> {
    let s: Vec<u16> = a.encode_wide().collect();
    let needs = s.is_empty()
        || s.iter()
            .any(|&c| c == b' ' as u16 || c == b'\t' as u16 || c == b'"' as u16);
    if !needs {
        return s;
    }
    let mut out = vec![b'"' as u16];
    let mut slashes = 0;
    for &c in &s {
        if c == b'\\' as u16 {
            slashes += 1;
        } else if c == b'"' as u16 {
            out.extend(std::iter::repeat_n(b'\\' as u16, slashes * 2 + 1));
            out.push(c);
            slashes = 0;
            continue;
        } else {
            slashes = 0;
        }
        out.push(c);
    }
    out.extend(std::iter::repeat_n(b'\\' as u16, slashes));
    out.push(b'"' as u16);
    out
}

/// One argument for a batch file: always in double quotes, inside which cmd.exe takes & | < > ^ ( )
/// as text; refused when it holds what cmd.exe still reads there (% and ! expand, a quote ends
/// the quoting, a line break ends the command), for which there is no escape that always holds.
pub fn quote_batch(a: &OsStr) -> Result<Vec<u16>, String> {
    let s = a.to_string_lossy();
    if s.chars().any(|c| "%!\"".contains(c) || c.is_control()) {
        return Err(format!(
            "{s:?} cannot be passed safely to a .bat or .cmd program (cmd.exe would read it)"
        ));
    }
    // cmd.exe has no backslash escapes: what is between the quotes is what the batch file gets
    let mut out = vec![b'"' as u16];
    out.extend(a.encode_wide());
    out.push(b'"' as u16);
    Ok(out)
}

fn container_sid() -> Result<PSID, String> {
    let n = wide(OsStr::new(NAME));
    let mut sid: PSID = null_mut();
    // one launch at a time: a second launch while the first is still creating the profile is
    // told it exists, then fails to start its program (CreateProcess error 2) as the profile is
    // not ready yet; that happened when launches started together on a machine without it
    // SAFETY: valid NUL-terminated strings and an out pointer; the SID lives for the process
    let ok = locked(|| unsafe {
        CreateAppContainerProfile(n.as_ptr(), n.as_ptr(), n.as_ptr(), null(), 0, &mut sid) >= 0
            || DeriveAppContainerSidFromAppContainerName(n.as_ptr(), &mut sid) >= 0
    });
    if !ok {
        return Err("cannot create or open the pacwiz AppContainer profile".into());
    }
    Ok(sid)
}

/// Give the container `mask` on `path` and everything under it.
fn grant(path: &Path, sid: PSID, mask: u32) -> Result<(), String> {
    let book = crate::lab::home().join("sandbox-grants.txt");
    let line = format!("{mask:x} {}", path.display());
    let done = std::fs::read_to_string(&book).unwrap_or_default();
    if done.lines().any(|l| l == line) {
        return Ok(());
    }
    // a file deep in a big tree (Temp) may refuse the change: say so and go on, not recorded,
    // so the next start tries again; the program then meets a plain "access denied" if it matters
    if let Err(e) = grant_tree(path, sid, mask, GRANT_ACCESS) {
        eprintln!("  note: sandbox access for {e}");
        return Ok(());
    }
    let _ = std::fs::create_dir_all(crate::lab::home());
    let _ = std::fs::write(&book, format!("{done}{line}\n"));
    Ok(())
}

/// Write access for one launch: `--here`'s folder, the package folders that come with it, a lab
/// outside pacwiz's labs folder. The container's SID is the same for every launch, so a grant left
/// in place would let every later run write there, with or without --here. Each folder is listed
/// with this launcher's process id in sandbox-held.txt before it is granted, and taken back when
/// the launch ends (Drop: also on an error), unless another running launch holds it too; one
/// listed by a launcher that is gone (killed on a time limit) is taken back by the next launch. A
/// named mutex keeps launches from changing the list and the grants at once. A process id reused
/// by another program keeps such a grant until that program ends too.
struct Held {
    sid: PSID,
    mine: Vec<PathBuf>,
}

fn held_book() -> PathBuf {
    crate::lab::home().join("sandbox-held.txt")
}

fn held_rows() -> Vec<(u32, PathBuf)> {
    std::fs::read_to_string(held_book())
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .filter_map(|(p, d)| Some((p.parse().ok()?, PathBuf::from(d))))
        .collect()
}

fn held_save(rows: &[(u32, PathBuf)]) {
    let s: String = rows
        .iter()
        .map(|(p, d)| format!("{p}\t{}\n", d.display()))
        .collect();
    let _ = std::fs::create_dir_all(crate::lab::home());
    let _ = std::fs::write(held_book(), s);
}

/// A process with this id is running.
fn alive(pid: u32) -> bool {
    // SAFETY: a handle opened here and closed here
    unsafe {
        let h = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
        if h.is_null() {
            return false;
        }
        let w = WaitForSingleObject(h, 0);
        CloseHandle(h);
        w == WAIT_TIMEOUT
    }
}

/// `f`, holding the mutex for the held list; without it (another launch hung for a minute) `f`
/// runs anyway: taking a grant back must not wait on anything.
fn locked<T>(f: impl FnOnce() -> T) -> T {
    let name = wide(OsStr::new("Local\\pacwiz-sandbox-held"));
    // SAFETY: a NUL-terminated name; the mutex is released only when this thread holds it
    unsafe {
        let m = CreateMutexW(null(), 0, name.as_ptr());
        let got = !m.is_null()
            && matches!(
                WaitForSingleObject(m, 60_000),
                WAIT_OBJECT_0 | WAIT_ABANDONED
            );
        let r = f();
        if got {
            ReleaseMutex(m);
        }
        if !m.is_null() {
            CloseHandle(m);
        }
        r
    }
}

impl Held {
    fn take(sid: PSID, dirs: Vec<PathBuf>) -> Held {
        let me = std::process::id();
        locked(|| {
            let (mut rows, dead): (Vec<_>, Vec<_>) = held_rows()
                .into_iter()
                .partition(|(p, _)| *p != me && alive(*p));
            for (p, d) in dead {
                let used = rows.iter().any(|(_, q)| *q == d) || dirs.contains(&d);
                // one that cannot be taken back yet is tried again at the next launch
                if !used && grant_tree(&d, sid, 0, REVOKE_ACCESS).is_err() && d.exists() {
                    rows.push((p, d));
                }
            }
            rows.extend(dirs.iter().map(|d| (me, d.clone())));
            held_save(&rows);
            for d in &dirs {
                // as in grant(): the program then meets a plain "access denied" if it matters
                if let Err(e) = grant_tree(d, sid, GENERIC_ALL, GRANT_ACCESS) {
                    eprintln!("  note: sandbox access for {e}");
                }
            }
        });
        Held { sid, mine: dirs }
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        let me = std::process::id();
        locked(|| {
            let mut rows: Vec<_> = held_rows().into_iter().filter(|(p, _)| *p != me).collect();
            for d in &self.mine {
                let used = rows.iter().any(|(p, q)| q == d && alive(*p));
                if !used && grant_tree(d, self.sid, 0, REVOKE_ACCESS).is_err() && d.exists() {
                    rows.push((me, d.clone()));
                }
            }
            held_save(&rows);
        });
    }
}

fn grant_tree(path: &Path, sid: PSID, mask: u32, mode: ACCESS_MODE) -> Result<(), String> {
    let p = wide(path.as_os_str());
    // SAFETY: pointers come from the calls themselves and are freed with LocalFree once
    unsafe {
        let mut old: *mut ACL = null_mut();
        let mut sd: PSECURITY_DESCRIPTOR = null_mut();
        let e = GetNamedSecurityInfoW(
            p.as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            &mut old,
            null_mut(),
            &mut sd,
        );
        if e != 0 {
            return Err(format!(
                "{}: reading its access list failed ({e})",
                path.display()
            ));
        }
        let ea = EXPLICIT_ACCESS_W {
            grfAccessPermissions: mask,
            grfAccessMode: mode,
            grfInheritance: SUB_CONTAINERS_AND_OBJECTS_INHERIT,
            Trustee: TRUSTEE_W {
                pMultipleTrustee: null_mut(),
                MultipleTrusteeOperation: NO_MULTIPLE_TRUSTEE,
                TrusteeForm: TRUSTEE_IS_SID,
                TrusteeType: TRUSTEE_IS_WELL_KNOWN_GROUP,
                ptstrName: sid as *mut u16,
            },
        };
        let mut new: *mut ACL = null_mut();
        let e = SetEntriesInAclW(1, &ea, old, &mut new);
        if e != 0 {
            LocalFree(sd as _);
            return Err(format!(
                "{}: building its access list failed ({e})",
                path.display()
            ));
        }
        // the whole tree: SetNamedSecurityInfoW left folders that already existed (R's library,
        // the lab's lib) without the grant, so code in the container could not read them
        let e = TreeSetNamedSecurityInfoW(
            p.as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            new,
            null(),
            TREE_SEC_INFO_SET,
            None,
            ProgressInvokeNever,
            null(),
        );
        LocalFree(new as _);
        LocalFree(sd as _);
        if e != 0 {
            return Err(format!("{}: granting access failed ({e})", path.display()));
        }
    }
    Ok(())
}

/// The program's full path (a bare name is looked up on PATH, with PATHEXT).
fn resolve(prog: &OsStr) -> PathBuf {
    let p = PathBuf::from(prog);
    if p.components().count() > 1 {
        return p;
    }
    let exts: Vec<String> = std::env::var("PATHEXT")
        .unwrap_or_else(|_| ".EXE;.CMD;.BAT".into())
        .split(';')
        .map(str::to_lowercase)
        .collect();
    for d in std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()) {
        // the bare name only when it already ends in one of PATHEXT: Windows cannot start an
        // extensionless file (Rtools puts a shell script called cmd before System32's cmd.exe)
        let bare = p
            .extension()
            .is_some_and(|x| exts.contains(&format!(".{}", x.to_string_lossy().to_lowercase())));
        let first = bare.then(String::new);
        for e in first.into_iter().chain(exts.iter().cloned()) {
            let mut n = OsString::from(prog);
            n.push(&e);
            let f = d.join(&n);
            if f.is_file() {
                return f;
            }
        }
    }
    p
}

/// What the launcher reads of the environment; tests pass their own.
type Env<'a> = &'a dyn Fn(&str) -> Option<PathBuf>;

fn sys_env(v: &str) -> Option<PathBuf> {
    std::env::var_os(v)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
}

/// Only a drive, folders and names: no `..` or `.` left to resolve.
fn plain(p: &Path) -> bool {
    p.components().all(|c| match c {
        Component::Prefix(x) => matches!(x.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)),
        Component::RootDir | Component::Normal(_) => true,
        _ => false,
    })
}

/// The folder a program is installed in, when an app container cannot already read it: two
/// levels above the program. Never a drive root or one that is or holds a profile root (home,
/// AppData, Local, Roaming, Programs, .cargo, scoop, go), nor one that is, holds or lies inside a
/// folder in `keep_out` (pacwiz's folder, the hidden paths): the read grant stays for every later
/// run. A program inside a folder the container may write gets nothing: it can reach that folder
/// already, and two levels up from a lab is pacwiz's own folder. Windows and Program Files are
/// readable by every app container.
fn install_dir(exe: &Path, env: Env, writes: &[PathBuf], keep_out: &[PathBuf]) -> Option<PathBuf> {
    use crate::sandbox::under;
    // where it really is: a link or a `..` must not move the walk up somewhere else
    let exe = exe.canonicalize().unwrap_or_else(|_| exe.to_path_buf());
    if !plain(&exe) {
        return None;
    }
    let open: Vec<PathBuf> = [
        "SystemRoot",
        "ProgramFiles",
        "ProgramFiles(x86)",
        "ProgramW6432",
    ]
    .iter()
    .filter_map(|v| env(v))
    .collect();
    if open.iter().chain(writes).any(|o| under(&exe, o)) {
        return None;
    }
    let mut stops: Vec<PathBuf> = vec![];
    if let Some(home) = env("USERPROFILE") {
        for r in [
            "",
            "AppData",
            "AppData\\Local",
            "AppData\\Roaming",
            "AppData\\Local\\Programs",
            ".cargo",
            "scoop",
            "scoop\\apps",
            "go",
        ] {
            stops.push(if r.is_empty() {
                home.clone()
            } else {
                home.join(r)
            });
        }
    }
    let stop = |p: &Path| p.parent().is_none() || stops.iter().any(|s| under(s, p));
    let mut d = exe.parent()?.to_path_buf();
    for _ in 0..2 {
        match d.parent() {
            Some(p) if !stop(p) => d = p.to_path_buf(),
            _ => break,
        }
    }
    let bad = stop(&d) || keep_out.iter().any(|k| under(&d, k) || under(k, &d));
    (!bad).then_some(d)
}

/// A Python virtual environment's launcher runs the interpreter named by `home` in pyvenv.cfg.
/// The venv is in the lab, where model code can rewrite that file, so `home` counts only where a
/// Python installer puts interpreters (base_ok).
fn venv_base(exe: &Path, env: Env) -> Option<PathBuf> {
    let cfg = exe.parent()?.parent()?.join("pyvenv.cfg");
    let s = std::fs::read_to_string(cfg).ok()?;
    let py = s
        .lines()
        .filter_map(|l| l.split_once('='))
        .find(|(k, _)| k.trim() == "home")
        .map(|(_, v)| PathBuf::from(v.trim()).join("python.exe"))?;
    base_ok(&py, env).then_some(py)
}

/// Folders Python installers put interpreters in: python.org's (Program Files, or Programs\Python
/// for one user), uv's, pyenv-win's, conda's and a CI runner's tool cache.
fn python_roots(env: Env) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = [
        "ProgramFiles",
        "ProgramFiles(x86)",
        "ProgramW6432",
        "UV_PYTHON_INSTALL_DIR",
        // GitHub Actions' setup-python (and other tools) install under the runner's tool cache
        "RUNNER_TOOL_CACHE",
    ]
    .iter()
    .filter_map(|k| env(k))
    .collect();
    v.extend(env("LOCALAPPDATA").map(|l| l.join("Programs").join("Python")));
    if let Some(a) = env("APPDATA") {
        v.push(a.join("uv").join("python"));
        v.push(a.join("uv").join("data").join("python"));
    }
    v.extend(env("PYENV_HOME").map(|p| p.join("versions")));
    if let Some(h) = env("USERPROFILE") {
        v.push(h.join(".pyenv").join("pyenv-win").join("versions"));
        for c in ["miniconda3", "anaconda3", "miniforge3"] {
            v.push(h.join(c));
        }
    }
    v
}

/// A venv's base interpreter may be granted: a path on a local drive (a share, \\host\x, would
/// be reached by canonicalize, and with it the user's NTLM hash), with no `..`, inside a Python
/// installer's folder where it really is (a junction there pointing elsewhere does not count).
fn base_ok(py: &Path, env: Env) -> bool {
    let local = matches!(py.components().next(),
        Some(Component::Prefix(p)) if matches!(p.kind(), Prefix::Disk(_)));
    local
        && plain(py)
        && python_roots(env)
            .iter()
            .any(|r| crate::sandbox::under(py, r))
}

/// R's home: the folder above the program that holds library\base (bin\Rscript.exe or
/// bin\x64\Rscript.exe below it).
fn r_home(exe: &Path) -> Option<PathBuf> {
    exe.ancestors()
        .skip(1)
        .take(4)
        .find(|d| d.join("library").join("base").is_dir())
        .map(Path::to_path_buf)
}

/// Drive letters for R's folders, removed when the launch ends.
///
/// R turns every library path into its full form (normalizePath) when it loads a package. In an
/// app container both ways it does that fail: GetFinalPathNameByHandleW cannot ask the mount
/// manager for the drive letter, and GetLongPathNameW must list each folder from the drive's
/// root, which a container may not do for C:\ (tried with list access granted there: still
/// refused). Under a drive letter whose root is the folder itself, the walk starts at a folder
/// the container can read, and R starts (the Windows probe, 12-09). The letters are the user's
/// own (DefineDosDeviceW needs no administrator) and a named mutex keeps two launches from
/// taking the same one.
struct Letters(Vec<(String, PathBuf, Vec<u16>)>);

impl Letters {
    /// Give `dir` a free drive letter; its root is `dir`.
    fn map(&mut self, dir: &Path) -> Result<(), String> {
        let name = wide(OsStr::new("Local\\pacwiz-drive-letters"));
        // SAFETY: plain Win32 calls with valid, NUL-terminated wide strings; the mutex handle is
        // released and closed on every path
        unsafe {
            let m = CreateMutexW(null(), 0, name.as_ptr());
            if m as isize == 0 {
                return Err(format!("drive letters: mutex ({})", GetLastError()));
            }
            // only a mutex this thread holds may be released: on a timeout or a failure, stop
            let w = WaitForSingleObject(m, 10_000);
            if w != WAIT_OBJECT_0 && w != WAIT_ABANDONED {
                CloseHandle(m);
                return Err(format!("drive letters: another launch holds them ({w})"));
            }
            let used = GetLogicalDrives();
            let mut got = None;
            for (i, l) in (b'D'..=b'Z').rev().map(|l| (l - b'A', l)) {
                if used & (1 << i) != 0 {
                    continue;
                }
                let dev = format!("{}:", l as char);
                // a device target takes backslashes only: R's tempdir() and the paths R hands
                // on use forward slashes on Windows (C:\Users\x\Temp\RtmpA/working_dir\...)
                let target = wide(OsStr::new(&format!(
                    "\\??\\{}",
                    dir.display().to_string().replace('/', "\\")
                )));
                if DefineDosDeviceW(
                    DDD_RAW_TARGET_PATH,
                    wide(OsStr::new(&dev)).as_ptr(),
                    target.as_ptr(),
                ) != 0
                {
                    got = Some((dev, target));
                    break;
                }
            }
            ReleaseMutex(m);
            CloseHandle(m);
            let (dev, target) = got.ok_or("no free drive letter for R's folders")?;
            self.0.push((dev, dir.to_path_buf(), target));
        }
        Ok(())
    }

    /// `p` under its folder's letter, when one was given (the longest folder wins).
    fn swap(&self, p: &Path) -> PathBuf {
        // ASCII case folding only, so a length measured on the folder is a length in `p` too:
        // to_lowercase() changes the byte length of some letters (İ, the Kelvin sign), and an
        // offset taken from it cut `p` in the wrong place or inside a character (CWE-135)
        let norm = |x: &Path| x.to_string_lossy().replace('/', "\\");
        let ps = norm(p);
        let under = |d: &Path| {
            let d = norm(d);
            let d = d.trim_end_matches('\\');
            let n = d.len();
            let head = ps.get(..n).is_some_and(|h| h.eq_ignore_ascii_case(d));
            (head && matches!(ps.as_bytes().get(n), None | Some(b'\\'))).then_some(n)
        };
        self.0
            .iter()
            .filter_map(|(l, d, _)| under(d).map(|n| (l, n)))
            .max_by_key(|x| x.1)
            .map(|(l, n)| PathBuf::from(format!("{l}\\{}", ps[n..].trim_start_matches('\\'))))
            .unwrap_or_else(|| p.to_path_buf())
    }

    /// Is `p` on one of these letters?
    fn owns(&self, p: &Path) -> bool {
        let s = p.to_string_lossy().to_uppercase();
        self.0.iter().any(|(l, _, _)| s.starts_with(l.as_str()))
    }
}

impl Drop for Letters {
    fn drop(&mut self) {
        for (dev, _, target) in &self.0 {
            // SAFETY: the same NUL-terminated strings the letter was defined with
            unsafe {
                DefineDosDeviceW(
                    DDD_RAW_TARGET_PATH | DDD_REMOVE_DEFINITION | DDD_EXACT_MATCH_ON_REMOVE,
                    wide(OsStr::new(dev)).as_ptr(),
                    target.as_ptr(),
                );
            }
        }
    }
}

/// `pacwiz __sandbox POLICY -- PROGRAM ARGS...`: run PROGRAM in the AppContainer, return its exit
/// code. POLICY is {"write": [folders], "net": bool}.
pub fn launch(policy: &str, prog: &OsStr, args: &[OsString]) -> Result<i32, String> {
    let pol: Value = serde_json::from_str(policy).map_err(|e| e.to_string())?;
    let writes: Vec<PathBuf> = pol["write"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(PathBuf::from))
                .collect()
        })
        .unwrap_or_default();
    let labs = crate::lab::home().join("labs");
    // never the real %TEMP%: the container's is the lab's (below), and a grant there would open
    // every program's temporary files
    let tmp = std::env::temp_dir();
    let writes: Vec<PathBuf> = writes
        .into_iter()
        .filter(|w| !crate::sandbox::under(&tmp, w))
        .collect();
    // a lab in pacwiz's labs folder keeps its grant (recorded: granting a big tree again at every
    // launch is slow); every other write folder is granted for this launch only (Held)
    // a hidden or read-only folder inside one the container may write (--here in a folder that
    // holds pacwiz's own, the shared caches or a credential folder) is refused, before any grant:
    // a deny entry under a granted folder did not hold against the container's writes in testing,
    // and the case is rare (the home folder and above are refused already)
    let list = |k: &str| -> Vec<PathBuf> {
        pol[k]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(PathBuf::from))
                    .collect()
            })
            .unwrap_or_default()
    };
    for k in ["hide", "ro"] {
        for p in list(k).iter().filter(|p| p.exists()) {
            if let Some(w) = writes.iter().find(|w| {
                crate::sandbox::under(p, w)
                    && !crate::sandbox::under(w, p)
                    && !crate::sandbox::under(p, &labs)
            }) {
                return Err(format!(
                    "{} holds {}, which model code may not {}: run in a folder that does not hold it",
                    w.display(),
                    p.display(),
                    if k == "hide" { "see" } else { "change" }
                ));
            }
        }
    }
    if crate::sandbox::kind() == Some("windows-user") {
        return user::launch(&writes, &list("hide"), &list("ro"), prog, args);
    }
    let sid = container_sid()?;
    let mut once = vec![];
    for (i, w) in writes.iter().enumerate().filter(|(_, w)| w.exists()) {
        if i == 0 && crate::sandbox::under(w, &labs) {
            grant(w, sid, GENERIC_ALL)?;
        } else {
            once.push(w.clone());
        }
    }
    let _held = Held::take(sid, once);
    // the container's temporary folder lives in the first writable folder (the lab)
    if let Some(lab) = writes.first() {
        let t = lab.join("tmp");
        let _ = std::fs::create_dir_all(&t);
        for v in ["TEMP", "TMP", "TMPDIR"] {
            std::env::set_var(v, &t);
        }
    }
    let mut exe = resolve(prog);
    // never pacwiz's folder or a hidden path, even to read: such a grant stays for good
    let mut keep_out = list("hide");
    keep_out.push(crate::lab::home());
    for e in std::iter::once(exe.clone()).chain(venv_base(&exe, &sys_env)) {
        if let Some(d) = install_dir(&e, &sys_env, &writes, &keep_out) {
            grant(&d, sid, READ_EXECUTE)?;
        }
    }
    // the Java agent that sends Java's traffic through the proxy (JAVA_TOOL_OPTIONS): pacwiz's
    // folder stays closed, its java folder (the agent and its build, nothing else) is readable
    let java = crate::lab::home().join("java");
    if java.is_dir() {
        grant(&java, sid, READ_EXECUTE)?;
    }
    // R package libraries kept outside R's own folder (R_LIBS, R_LIBS_USER, R_LIBS_SITE)
    for v in ["R_LIBS", "R_LIBS_USER", "R_LIBS_SITE"] {
        for d in std::env::split_paths(&std::env::var_os(v).unwrap_or_default()) {
            if d.is_dir() && !writes.iter().any(|w| d.starts_with(w)) {
                grant(&d, sid, READ_EXECUTE)?;
            }
        }
    }
    // R in the container: its folders get drive letters of their own (see Letters)
    let mut args: Vec<OsString> = args.to_vec();
    let mut letters = Letters(vec![]);
    let mut lab_root: Option<PathBuf> = None;
    if crate::sandbox::is_r(exe.as_os_str()) {
        let here = std::env::current_dir().ok();
        let mut dirs: Vec<PathBuf> = r_home(&exe).into_iter().collect();
        dirs.extend(writes.first().cloned());
        dirs.extend(here.filter(|h| writes.iter().skip(1).any(|w| h == w)));
        for v in ["R_LIBS", "R_LIBS_USER", "R_LIBS_SITE"] {
            for d in std::env::split_paths(&std::env::var_os(v).unwrap_or_default()) {
                if d.is_dir() && !dirs.iter().any(|x| d.starts_with(x)) {
                    dirs.push(d);
                }
            }
        }
        for d in &dirs {
            letters.map(d)?;
        }
        exe = letters.swap(&exe);
        args = args
            .iter()
            .map(|a| letters.swap(Path::new(a)).into_os_string())
            .collect();
        for v in [
            "R_LIBS",
            "R_LIBS_USER",
            "R_LIBS_SITE",
            "R_HOME",
            "TEMP",
            "TMP",
            "TMPDIR",
        ] {
            if let Some(val) = std::env::var_os(v) {
                let ps: Vec<PathBuf> = std::env::split_paths(&val)
                    .map(|p| letters.swap(&p))
                    .collect();
                if let Ok(j) = std::env::join_paths(ps) {
                    std::env::set_var(v, j);
                }
            }
        }
        lab_root = writes.first().map(|l| letters.swap(l));
    }
    // network only through the internetClient capability
    let mut caps: Vec<SID_AND_ATTRIBUTES> = vec![];
    if pol["net"].as_bool().unwrap_or(false) {
        let mut c: PSID = null_mut();
        let s = wide(OsStr::new(INTERNET_CLIENT));
        // SAFETY: a valid SID string and an out pointer
        if unsafe { ConvertStringSidToSidW(s.as_ptr(), &mut c) } != 0 {
            caps.push(SID_AND_ATTRIBUTES {
                Sid: c,
                Attributes: SE_GROUP_ENABLED,
            });
        }
    }
    let mut sc = SECURITY_CAPABILITIES {
        AppContainerSid: sid,
        Capabilities: if caps.is_empty() {
            null_mut()
        } else {
            caps.as_mut_ptr()
        },
        CapabilityCount: caps.len() as u32,
        Reserved: 0,
    };
    // the container cannot open a working folder it has no access to ("The current directory is
    // invalid"): outside the writable folders, start in the first one (the lab)
    let here = std::env::current_dir().ok();
    let cwd: Option<Vec<u16>> = match (&here, writes.first()) {
        // R: the current folder under its letter, or the lab's letter
        _ if lab_root.is_some() => {
            let h = here
                .as_ref()
                .map(|h| letters.swap(h))
                .filter(|h| letters.owns(h));
            h.or(lab_root.clone()).map(|d| wide(d.as_os_str()))
        }
        (Some(h), Some(lab)) if !writes.iter().any(|w| h.starts_with(w)) => {
            Some(wide(lab.as_os_str()))
        }
        _ => None,
    };
    let mut line: Vec<u16> = quote(exe.as_os_str());
    // a .bat or .cmd runs through cmd.exe, which reads & | < > ^ % and more in its arguments
    // (CWE-78, as CVE-2024-24576 in Rust's own std): such arguments are refused, the rest quoted
    let batch = exe
        .extension()
        .is_some_and(|x| x.eq_ignore_ascii_case("bat") || x.eq_ignore_ascii_case("cmd"));
    if batch {
        // its own path goes through cmd.exe too: always quoted (& or ( in a folder name would
        // split it), and refused with what cmd.exe expands even in quotes
        line = quote_batch(exe.as_os_str())?;
    }
    for a in &args {
        line.push(b' ' as u16);
        if batch {
            line.extend(quote_batch(a)?);
        } else {
            line.extend(quote(a));
        }
    }
    line.push(0);
    // SAFETY: the attribute list is sized by the first call, lives until after CreateProcessW,
    // and every handle opened here is closed before returning
    unsafe {
        let mut size = 0usize;
        InitializeProcThreadAttributeList(null_mut(), 1, 0, &mut size);
        let mut buf = vec![0u8; size];
        let list = buf.as_mut_ptr() as *mut c_void;
        if InitializeProcThreadAttributeList(list, 1, 0, &mut size) == 0 {
            return Err(format!("attribute list ({})", GetLastError()));
        }
        if UpdateProcThreadAttribute(
            list,
            0,
            PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES as usize,
            &mut sc as *mut _ as *const c_void,
            std::mem::size_of::<SECURITY_CAPABILITIES>(),
            null_mut(),
            null(),
        ) == 0
        {
            DeleteProcThreadAttributeList(list);
            return Err(format!("security capabilities ({})", GetLastError()));
        }
        let mut si: STARTUPINFOEXW = std::mem::zeroed();
        si.StartupInfo.cb = std::mem::size_of::<STARTUPINFOEXW>() as u32;
        si.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
        si.StartupInfo.hStdInput = GetStdHandle(STD_INPUT_HANDLE);
        si.StartupInfo.hStdOutput = GetStdHandle(STD_OUTPUT_HANDLE);
        si.StartupInfo.hStdError = GetStdHandle(STD_ERROR_HANDLE);
        si.lpAttributeList = list;
        let mut pi: PROCESS_INFORMATION = std::mem::zeroed();
        let ok = CreateProcessW(
            null(),
            line.as_mut_ptr(),
            null(),
            null(),
            1,
            EXTENDED_STARTUPINFO_PRESENT | CREATE_SUSPENDED,
            null(),
            cwd.as_ref().map_or(null(), |c| c.as_ptr()),
            &si as *const STARTUPINFOEXW as *const STARTUPINFOW,
            &mut pi,
        );
        DeleteProcThreadAttributeList(list);
        if ok == 0 {
            return Err(format!(
                "{}: could not start it in the sandbox ({})",
                exe.display(),
                GetLastError()
            ));
        }
        // Ctrl+C reaches the program, which ends; the launcher waits for it, so this launch's
        // grants are taken back (set only now: a child inherits the setting)
        SetConsoleCtrlHandler(None, 1);
        // the program (and anything it starts) dies when this launcher does; if the job cannot
        // be made so, the program never runs: it would outlive pacwiz (CWE-252)
        let job: HANDLE = CreateJobObjectW(null(), null());
        let mut lim: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        lim.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let jobbed = !job.is_null()
            && SetInformationJobObject(
                job,
                JobObjectExtendedLimitInformation,
                &lim as *const _ as *const c_void,
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            ) != 0
            && AssignProcessToJobObject(job, pi.hProcess) != 0;
        if !jobbed {
            let e = GetLastError();
            TerminateProcess(pi.hProcess, 1);
            CloseHandle(pi.hThread);
            CloseHandle(pi.hProcess);
            if !job.is_null() {
                CloseHandle(job);
            }
            return Err(format!(
                "{}: could not tie it to pacwiz's lifetime (job object, {e}): not started",
                exe.display()
            ));
        }
        ResumeThread(pi.hThread);
        WaitForSingleObject(pi.hProcess, INFINITE);
        let mut code = 1u32;
        GetExitCodeProcess(pi.hProcess, &mut code);
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
        CloseHandle(job);
        Ok(code as i32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_swap_by_ascii_case_only() {
        let l = Letters(vec![(
            "Q:".into(),
            PathBuf::from("C:\\Users\\İx\\R"),
            vec![],
        )]);
        // same folder in another ASCII case: swapped, the rest kept as it was
        assert_eq!(
            l.swap(Path::new("c:/users/İx/R/library/Kelvin\u{212a}")),
            PathBuf::from("Q:\\library\\Kelvin\u{212a}")
        );
        assert_eq!(l.swap(Path::new("C:\\Users\\İx\\R")), PathBuf::from("Q:\\"));
        // to_lowercase() made İ three bytes and K one: neither a panic nor a wrong cut
        for p in [
            "C:\\Users\\i\u{307}x\\R\\a",
            "C:\\Users\\İx\\Rx",
            "C:\\\u{212a}",
        ] {
            assert_eq!(l.swap(Path::new(p)), PathBuf::from(p), "{p}");
        }
        std::mem::forget(l); // no letter was defined: nothing to remove
    }

    const VARS: &[(&str, &str)] = &[
        ("USERPROFILE", "C:\\Users\\u"),
        ("LOCALAPPDATA", "C:\\Users\\u\\AppData\\Local"),
        ("APPDATA", "C:\\Users\\u\\AppData\\Roaming"),
        ("ProgramFiles", "C:\\Program Files"),
        ("SystemRoot", "C:\\Windows"),
    ];

    fn env(k: &str) -> Option<PathBuf> {
        VARS.iter()
            .find(|(n, _)| *n == k)
            .map(|(_, v)| PathBuf::from(v))
    }

    /// pyvenv.cfg is the lab's, so model code writes its `home`: only an installer's folder counts
    #[test]
    fn a_venv_base_counts_only_in_a_python_installers_folder() {
        for ok in [
            "C:\\Users\\u\\AppData\\Local\\Programs\\Python\\Python312\\python.exe",
            "c:\\users\\U\\appdata\\local\\programs\\python\\Python312\\python.exe",
            "C:\\Program Files\\Python312\\python.exe",
            "C:\\Users\\u\\miniconda3\\envs\\x\\python.exe",
            "C:\\Users\\u\\AppData\\Roaming\\uv\\python\\cpython-3.12\\python.exe",
        ] {
            assert!(base_ok(Path::new(ok), &env), "{ok}");
        }
        for bad in [
            "C:\\Users\\u\\.ssh\\python.exe",
            "C:\\Users\\u\\AppData\\Roaming\\pacwiz\\python.exe",
            "C:\\Users\\u\\python.exe",
            "C:\\Users\\python.exe",
            "C:\\Program Files\\..\\Users\\u\\.ssh\\python.exe",
            "C:\\Users\\u\\AppData\\Local\\Programs\\Python\\..\\..\\python.exe",
            "\\\\host\\share\\Program Files\\python.exe",
            "python.exe",
        ] {
            assert!(!base_ok(Path::new(bad), &env), "{bad}");
        }
    }

    #[test]
    fn install_dirs_never_open_home_pacwiz_or_hidden_folders() {
        let pz = PathBuf::from("C:\\Users\\u\\AppData\\Roaming\\pacwiz");
        let keep = vec![
            pz.clone(),
            PathBuf::from("C:\\Users\\u\\.ssh"),
            PathBuf::from("C:\\Users\\u\\work\\.secret"),
        ];
        let writes = vec![pz.join("labs").join("1"), PathBuf::from("Q:\\proj")];
        let d = |e: &str| install_dir(Path::new(e), &env, &writes, &keep);
        assert_eq!(
            d("C:\\Users\\u\\AppData\\Local\\Programs\\Python\\Python312\\python.exe"),
            Some(PathBuf::from(
                "C:\\Users\\u\\AppData\\Local\\Programs\\Python"
            ))
        );
        assert_eq!(
            d("Q:\\apps\\R\\4.4\\bin\\R.exe"),
            Some(PathBuf::from("Q:\\apps\\R"))
        );
        for bad in [
            // the home folder, or what holds it
            "C:\\Users\\u\\python.exe",
            "C:\\Users\\python.exe",
            // a hidden path, inside one, or holding one
            "C:\\Users\\u\\.ssh\\keys\\x.exe",
            "C:\\Users\\u\\.ssh\\a\\b\\c\\x.exe",
            "C:\\Users\\u\\work\\tool\\x.exe",
            // pacwiz's folder, and a lab (writable already: nothing above it)
            "C:\\Users\\u\\AppData\\Roaming\\pacwiz\\tools\\bin\\x.exe",
            "C:\\Users\\u\\AppData\\Roaming\\pacwiz\\labs\\1\\.venv\\Scripts\\python.exe",
            "Q:\\proj\\bin\\tool.exe",
            // profile roots, a drive root, a `..`, what every container reads
            "C:\\Users\\u\\AppData\\Local\\x.exe",
            "C:\\x.exe",
            "C:\\Users\\u\\..\\v\\a\\b\\x.exe",
            "C:\\Program Files\\Git\\bin\\git.exe",
        ] {
            assert_eq!(d(bad), None, "{bad}");
        }
    }

    #[test]
    fn arguments_quote_like_the_c_runtime() {
        let q = |s: &str| String::from_utf16(&quote(OsStr::new(s))).unwrap();
        assert_eq!(q("plain"), "plain");
        assert_eq!(q("two words"), "\"two words\"");
        assert_eq!(q(""), "\"\"");
        assert_eq!(q("say \"hi\""), "\"say \\\"hi\\\"\"");
        assert_eq!(q("C:\\dir with space\\"), "\"C:\\dir with space\\\\\"");
    }

    #[test]
    fn batch_arguments_never_reach_cmd_exe_as_syntax() {
        let b = |s: &str| quote_batch(OsStr::new(s)).map(|v| String::from_utf16(&v).unwrap());
        assert_eq!(b("install"), Ok("\"install\"".into()));
        assert_eq!(b("a b"), Ok("\"a b\"".into()));
        assert_eq!(
            b("C:\\x\\"),
            Ok("\"C:\\x\\\"".into()),
            "a trailing backslash as it is"
        );
        // in quotes these are text: one argument, not a second command
        assert_eq!(b("a&calc|x<y>z^(w)"), Ok("\"a&calc|x<y>z^(w)\"".into()));
        for bad in ["%PATH%", "a%b", "!x!", "a\"b", "a\nb", "a\rb"] {
            assert!(b(bad).is_err(), "{bad}");
        }
    }
}

/// The opt-in sandbox (`pacwiz sandbox install`): sandbox-runtime's srt-win, linked into pacwiz.
/// The program runs as srt-win's sandbox account under a write-restricted token, in a job, on a
/// desktop of its own; a Windows Filtering Platform fence lets that account reach only loopback
/// on the proxy ports. For each launch the account is granted the lab (write) and the program's
/// own folders (read), taken back when it ends; hidden and read-only paths get deny entries for
/// the launch. The account has a profile of its own and none of yours.
mod user {
    use super::*;
    use std::process::{Command, Stdio};

    const SRT: &str = srt_win::SRT_WIN_DISPATCH_ARG1;

    /// Environment variables of yours a program still needs under another account: where it is
    /// and what it is to read; everything pacwiz set for it comes as well (PACWIZ_SANDBOX_ENV).
    const KEEP: &[&str] = &[
        "PATH",
        "PATHEXT",
        "LANG",
        "TZ",
        "JAVA_HOME",
        "R_HOME",
        "R_LIBS",
        "R_LIBS_USER",
        "R_LIBS_SITE",
        "VIRTUAL_ENV",
        "CONDA_PREFIX",
        "GOROOT",
        "NODE_PATH",
    ];

    /// Takes the launch's grants back when it ends, on an error too.
    struct Revoke<'a> {
        sid: &'a str,
    }

    impl Drop for Revoke<'_> {
        fn drop(&mut self) {
            let _ = srt(&[
                "acl",
                "revoke",
                "--holder-pid",
                &std::process::id().to_string(),
                "--sandbox-user-sid",
                self.sid,
                "--json",
            ])
            .stdout(Stdio::null())
            .status();
        }
    }

    fn srt(a: &[&str]) -> Command {
        let mut c =
            Command::new(std::env::current_exe().unwrap_or_else(|_| PathBuf::from("pacwiz")));
        c.arg(SRT).args(a);
        c
    }

    pub fn launch(
        writes: &[PathBuf],
        hide: &[PathBuf],
        ro: &[PathBuf],
        prog: &OsStr,
        args: &[OsString],
    ) -> Result<i32, String> {
        let setup = srt_win::install::read_setup()
            .map_err(|e| format!("the Windows user sandbox: {e}"))?
            .ok_or("the Windows user sandbox is not installed: run `pacwiz sandbox install`, or `pacwiz sandbox off` for the AppContainer sandbox")?;
        let sid = setup.sandbox_user_sid;
        let exe = resolve(prog);
        let writes: Vec<&PathBuf> = writes.iter().filter(|w| w.exists()).collect();
        let owned: Vec<PathBuf> = writes.iter().map(|w| (*w).clone()).collect();
        // what it reads besides Windows' own folders: the program's install folder (and a venv's
        // base Python), R's folders, the Java agent and the proxy's certificate; never pacwiz's
        // folder or a hidden path
        let mut keep_out = hide.to_vec();
        keep_out.push(crate::lab::home());
        let mut read: Vec<PathBuf> = std::iter::once(exe.clone())
            .chain(venv_base(&exe, &sys_env))
            .filter_map(|e| install_dir(&e, &sys_env, &owned, &keep_out))
            .collect();
        read.extend(r_home(&exe));
        for v in ["R_LIBS", "R_LIBS_USER", "R_LIBS_SITE"] {
            for d in std::env::split_paths(&std::env::var_os(v).unwrap_or_default()) {
                if d.is_dir() && !owned.iter().any(|w| d.starts_with(w)) {
                    read.push(d);
                }
            }
        }
        read.push(crate::lab::home().join("java"));
        read.extend(
            std::env::var_os("PACWIZ_PROXY_CA")
                .and_then(|c| PathBuf::from(c).parent().map(Path::to_path_buf)),
        );
        read.retain(|r| r.is_dir());
        let text = |p: &Path| p.to_string_lossy().into_owned();
        let grants = serde_json::json!({
            "read": read.iter().map(|p| text(p)).collect::<Vec<_>>(),
            "write": writes.iter().map(|p| text(p)).collect::<Vec<_>>(),
        });
        let me = std::process::id().to_string();
        let mut g = srt(&[
            "acl",
            "grant",
            "--holder-pid",
            &me,
            "--sandbox-user-sid",
            &sid,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
        let _revoke = Revoke { sid: &sid };
        if let Some(mut i) = g.stdin.take() {
            std::io::Write::write_all(&mut i, grants.to_string().as_bytes())
                .map_err(|e| e.to_string())?;
        }
        if !g.wait().map_err(|e| e.to_string())?.success() {
            return Err("the Windows user sandbox could not grant the lab to its account".into());
        }
        let mut c = srt(&["exec", "--quiet", "--write-restricted-token"]);
        for h in hide.iter().filter(|p| p.exists()) {
            c.arg("--deny-read").arg(h);
        }
        for r in ro.iter().filter(|p| p.exists()) {
            c.arg("--deny-write").arg(r);
        }
        // the account's own environment, with what pacwiz set and the few of yours above; its
        // temporary folder in the lab
        let set = std::env::var("PACWIZ_SANDBOX_ENV").unwrap_or_default();
        let mut names: Vec<&str> = KEEP.to_vec();
        names.extend(
            set.split(';')
                .filter(|k| !k.is_empty() && *k != "PACWIZ_SANDBOX_ENV"),
        );
        for k in names {
            if ["TEMP", "TMP", "TMPDIR"].contains(&k) {
                continue;
            }
            if let Some(v) = std::env::var_os(k).and_then(|v| v.into_string().ok()) {
                c.arg("--env").arg(format!("{k}={v}"));
            }
        }
        if let Some(lab) = writes.first() {
            let t = lab.join("tmp");
            let _ = std::fs::create_dir_all(&t);
            for k in ["TEMP", "TMP", "TMPDIR"] {
                c.arg("--env").arg(format!("{k}={}", t.display()));
            }
        }
        // it starts where pacwiz is (srt-win has no folder of its own to give), in a writable
        // folder: the current one when it is one, else the lab
        let here = std::env::current_dir().ok();
        if let (Some(h), Some(lab)) = (&here, writes.first()) {
            if !writes.iter().any(|w| h.starts_with(w)) {
                c.current_dir(lab);
            }
        }
        c.arg("--").arg(&exe).args(args);
        let st = c.status().map_err(|e| e.to_string())?;
        Ok(st.code().unwrap_or(1))
    }
}
