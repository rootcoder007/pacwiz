//! The Windows sandbox: an AppContainer, the isolation Windows gives Store apps. pacwiz starts
//! itself as `pacwiz __sandbox POLICY -- PROGRAM ARGS...`; this launcher creates (or reuses) the
//! pacwiz.sandbox AppContainer profile, grants it the folders the policy may write (and read access
//! to the program's own install folder when that is inside your profile), and starts the program
//! inside it, in a job that dies with the launcher. An AppContainer process cannot read your
//! profile, so credentials are out of reach without listing them; it has network only with the
//! internetClient capability, given when the policy allows network.

use serde_json::Value;
use std::ffi::{c_void, OsStr, OsString};
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, LocalFree, HANDLE, PSID};
use windows_sys::Win32::Security::Authorization::{
    ConvertStringSidToSidW, GetNamedSecurityInfoW, ProgressInvokeNever, SetEntriesInAclW,
    TreeSetNamedSecurityInfoW, EXPLICIT_ACCESS_W, GRANT_ACCESS, NO_MULTIPLE_TRUSTEE,
    SE_FILE_OBJECT, TREE_SEC_INFO_SET, TRUSTEE_IS_SID, TRUSTEE_IS_WELL_KNOWN_GROUP, TRUSTEE_W,
};
use windows_sys::Win32::Security::Isolation::{
    CreateAppContainerProfile, DeriveAppContainerSidFromAppContainerName,
};
use windows_sys::Win32::Security::{
    ACL, DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, SECURITY_CAPABILITIES,
    SID_AND_ATTRIBUTES, SUB_CONTAINERS_AND_OBJECTS_INHERIT,
};
use windows_sys::Win32::System::Console::{
    GetStdHandle, STD_ERROR_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE,
};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
    SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
};
use windows_sys::Win32::System::Threading::{
    CreateProcessW, DeleteProcThreadAttributeList, GetExitCodeProcess,
    InitializeProcThreadAttributeList, ResumeThread, UpdateProcThreadAttribute,
    WaitForSingleObject, CREATE_SUSPENDED, EXTENDED_STARTUPINFO_PRESENT, INFINITE,
    PROCESS_INFORMATION, PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES, STARTF_USESTDHANDLES,
    STARTUPINFOEXW, STARTUPINFOW,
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
            out.extend(std::iter::repeat(b'\\' as u16).take(slashes * 2 + 1));
            out.push(c);
            slashes = 0;
            continue;
        } else {
            slashes = 0;
        }
        out.push(c);
    }
    out.extend(std::iter::repeat(b'\\' as u16).take(slashes));
    out.push(b'"' as u16);
    out
}

fn container_sid() -> Result<PSID, String> {
    let n = wide(OsStr::new(NAME));
    let mut sid: PSID = null_mut();
    // SAFETY: valid NUL-terminated strings and an out pointer; the SID lives for the process
    unsafe {
        if CreateAppContainerProfile(n.as_ptr(), n.as_ptr(), n.as_ptr(), null(), 0, &mut sid) < 0
            && DeriveAppContainerSidFromAppContainerName(n.as_ptr(), &mut sid) < 0
        {
            return Err("cannot create or open the pacwiz AppContainer profile".into());
        }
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
    if let Err(e) = grant_tree(path, sid, mask) {
        eprintln!("  note: sandbox access for {e}");
        return Ok(());
    }
    let _ = std::fs::create_dir_all(crate::lab::home());
    let _ = std::fs::write(&book, format!("{done}{line}\n"));
    Ok(())
}

fn grant_tree(path: &Path, sid: PSID, mask: u32) -> Result<(), String> {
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
            grfAccessMode: GRANT_ACCESS,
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

/// The folder a program is installed in, when an app container cannot already read it: two
/// levels above the program, never a drive root or a profile root (home, AppData, Local,
/// Roaming, Programs, .cargo). Windows and Program Files are readable by every app container.
fn install_dir(exe: &Path) -> Option<PathBuf> {
    let env = |v: &str| std::env::var_os(v).map(PathBuf::from);
    let open: Vec<PathBuf> = [
        "SystemRoot",
        "ProgramFiles",
        "ProgramFiles(x86)",
        "ProgramW6432",
    ]
    .iter()
    .filter_map(|v| env(v))
    .collect();
    if open.iter().any(|o| exe.starts_with(o)) {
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
    let stop = |p: &Path| p.parent().is_none() || stops.iter().any(|s| s == p);
    let mut d = exe.parent()?.to_path_buf();
    for _ in 0..2 {
        match d.parent() {
            Some(p) if !stop(p) => d = p.to_path_buf(),
            _ => break,
        }
    }
    (!stop(&d)).then_some(d)
}

/// A Python virtual environment's launcher runs the interpreter named by `home` in pyvenv.cfg.
fn venv_base(exe: &Path) -> Option<PathBuf> {
    let cfg = exe.parent()?.parent()?.join("pyvenv.cfg");
    let s = std::fs::read_to_string(cfg).ok()?;
    s.lines()
        .filter_map(|l| l.split_once('='))
        .find(|(k, _)| k.trim() == "home")
        .map(|(_, v)| PathBuf::from(v.trim()).join("python.exe"))
}

/// `pacwiz __sandbox POLICY -- PROGRAM ARGS...`: run PROGRAM in the AppContainer, return its exit
/// code. POLICY is {"write": [folders], "net": bool}.
pub fn launch(policy: &str, prog: &OsStr, args: &[OsString]) -> Result<i32, String> {
    let pol: Value = serde_json::from_str(policy).map_err(|e| e.to_string())?;
    let sid = container_sid()?;
    let writes: Vec<PathBuf> = pol["write"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(PathBuf::from))
                .collect()
        })
        .unwrap_or_default();
    for w in writes.iter().filter(|w| w.exists()) {
        grant(w, sid, GENERIC_ALL)?;
    }
    // the container's temporary folder lives in the first writable folder (the lab)
    if let Some(lab) = writes.first() {
        let t = lab.join("tmp");
        let _ = std::fs::create_dir_all(&t);
        for v in ["TEMP", "TMP", "TMPDIR"] {
            std::env::set_var(v, &t);
        }
    }
    let exe = resolve(prog);
    for e in std::iter::once(exe.clone()).chain(venv_base(&exe)) {
        if let Some(d) = install_dir(&e) {
            grant(&d, sid, READ_EXECUTE)?;
        }
    }
    // R package libraries kept outside R's own folder (R_LIBS, R_LIBS_USER, R_LIBS_SITE)
    for v in ["R_LIBS", "R_LIBS_USER", "R_LIBS_SITE"] {
        for d in std::env::split_paths(&std::env::var_os(v).unwrap_or_default()) {
            if d.is_dir() && !writes.iter().any(|w| d.starts_with(w)) {
                grant(&d, sid, READ_EXECUTE)?;
            }
        }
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
        (Some(h), Some(lab)) if !writes.iter().any(|w| h.starts_with(w)) => {
            Some(wide(lab.as_os_str()))
        }
        _ => None,
    };
    let mut line: Vec<u16> = quote(exe.as_os_str());
    for a in args {
        line.push(b' ' as u16);
        line.extend(quote(a));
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
        // the program (and anything it starts) dies when this launcher does
        let job: HANDLE = CreateJobObjectW(null(), null());
        let mut lim: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        lim.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            &lim as *const _ as *const c_void,
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        );
        AssignProcessToJobObject(job, pi.hProcess);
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
    fn arguments_quote_like_the_c_runtime() {
        let q = |s: &str| String::from_utf16(&quote(OsStr::new(s))).unwrap();
        assert_eq!(q("plain"), "plain");
        assert_eq!(q("two words"), "\"two words\"");
        assert_eq!(q(""), "\"\"");
        assert_eq!(q("say \"hi\""), "\"say \\\"hi\\\"\"");
        assert_eq!(q("C:\\dir with space\\"), "\"C:\\dir with space\\\\\"");
    }
}
