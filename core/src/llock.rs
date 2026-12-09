//! The Linux sandbox without bubblewrap: Landlock for files, seccomp for the network and a few
//! risky system calls. Both are parts of the kernel that any program may use on itself, with no
//! root and nothing to install.
//!
//! pacwiz starts itself as the launcher (`pacwiz __landlock POLICY -- PROGRAM ARGS`): a fresh,
//! single-threaded process that restricts itself and then becomes the program, which keeps the
//! restrictions, as do all its children.
//!
//! - Files: everything may be read and run, except the hidden credential paths (Landlock grants
//!   only, so the launcher grants every sibling of each hidden path instead of its parent);
//!   writing only in the policy's folders and /dev.
//! - Network: when the policy has none, no internet socket can be made at all, TCP or UDP
//!   (seccomp refuses socket() for IPv4, IPv6 and raw packets); local sockets still work. Landlock
//!   can limit TCP only by port, never by address, so the proxy for allowed sites is not offered
//!   here: sandbox.rs uses bubblewrap for that, or gives no network.
//! - Never, whatever the policy: ptrace and reading other processes' memory, loading kernel
//!   modules or BPF, mounting, keyrings. On kernels with Landlock ABI 6 (Linux 6.12),
//!   signals to processes outside the sandbox and abstract Unix sockets outside it are refused
//!   too.

use landlock::{
    path_beneath_rules, Access, AccessFs, Ruleset, RulesetAttr, RulesetCreatedAttr, RulesetStatus,
    Scope, ABI,
};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const ABI_: ABI = ABI::V6;

/// Every path to grant reading under, so that nothing in `hide` is reachable: a directory with a
/// hidden path below it is replaced by its entries, one level at a time.
pub fn readable(hide: &[PathBuf]) -> Vec<PathBuf> {
    fn walk(dir: &Path, hide: &[PathBuf], out: &mut Vec<PathBuf>) {
        if hide.iter().any(|h| h == dir) {
            return;
        }
        if !hide.iter().any(|h| h.starts_with(dir)) {
            out.push(dir.to_path_buf());
            return;
        }
        // a directory we cannot list: nothing below it is granted (it stays unreadable)
        let Ok(rd) = std::fs::read_dir(dir) else {
            return;
        };
        for e in rd.flatten() {
            walk(&e.path(), hide, out);
        }
    }
    let mut out = vec![];
    walk(Path::new("/"), hide, &mut out);
    out
}

fn landlock(write: &[PathBuf], hide: &[PathBuf]) -> Result<RulesetStatus, String> {
    let all = AccessFs::from_all(ABI_);
    let read = AccessFs::from_read(ABI_);
    let mut writable: Vec<PathBuf> = write.iter().filter(|p| p.exists()).cloned().collect();
    writable.push("/dev".into());
    let st = Ruleset::default()
        .handle_access(all)
        .and_then(|r| r.scope(Scope::from_all(ABI_)))
        .and_then(|r| r.create())
        .and_then(|r| r.add_rules(path_beneath_rules(readable(hide), read)))
        .and_then(|r| r.add_rules(path_beneath_rules(&writable, all)))
        .and_then(|r| r.restrict_self())
        .map_err(|e| format!("landlock: {e}"))?;
    Ok(st.ruleset)
}

fn seccomp(net: bool) -> Result<(), String> {
    use seccompiler::{
        BpfProgram, SeccompAction, SeccompCmpArgLen, SeccompCmpOp, SeccompCondition, SeccompFilter,
        SeccompRule,
    };
    let mut rules: BTreeMap<i64, Vec<SeccompRule>> = BTreeMap::new();
    for sc in [
        libc::SYS_ptrace,
        libc::SYS_process_vm_readv,
        libc::SYS_process_vm_writev,
        libc::SYS_init_module,
        libc::SYS_finit_module,
        libc::SYS_delete_module,
        libc::SYS_bpf,
        libc::SYS_perf_event_open,
        libc::SYS_userfaultfd,
        libc::SYS_mount,
        libc::SYS_umount2,
        libc::SYS_pivot_root,
        libc::SYS_setns,
        libc::SYS_keyctl,
        libc::SYS_add_key,
        libc::SYS_request_key,
        libc::SYS_swapon,
        libc::SYS_swapoff,
    ] {
        rules.insert(sc, vec![]); // matched whatever the arguments
    }
    if !net {
        let dom = |d: i32| -> Result<SeccompRule, String> {
            SeccompCondition::new(0, SeccompCmpArgLen::Dword, SeccompCmpOp::Eq, d as u64)
                .and_then(|c| SeccompRule::new(vec![c]))
                .map_err(|e| e.to_string())
        };
        rules.insert(
            libc::SYS_socket,
            vec![
                dom(libc::AF_INET)?,
                dom(libc::AF_INET6)?,
                dom(libc::AF_PACKET)?,
            ],
        );
    }
    let arch = std::env::consts::ARCH
        .try_into()
        .map_err(|e: seccompiler::BackendError| e.to_string())?;
    let f = SeccompFilter::new(
        rules,
        SeccompAction::Allow,
        SeccompAction::Errno(libc::EPERM as u32),
        arch,
    )
    .map_err(|e| e.to_string())?;
    let prog: BpfProgram = f
        .try_into()
        .map_err(|e: seccompiler::BackendError| e.to_string())?;
    seccompiler::apply_filter(&prog).map_err(|e| format!("seccomp: {e}"))
}

/// The launcher: restrict this process, then become `prog`. Returns only on failure.
pub fn launch(policy: &str, prog: &std::ffi::OsStr, args: &[std::ffi::OsString]) -> String {
    use std::os::unix::process::CommandExt;
    let p: serde_json::Value = match serde_json::from_str(policy) {
        Ok(v) => v,
        Err(e) => return format!("bad sandbox policy: {e}"),
    };
    let paths = |k: &str| -> Vec<PathBuf> {
        p[k].as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str().map(PathBuf::from))
            .collect()
    };
    match landlock(&paths("write"), &paths("hide")) {
        Ok(RulesetStatus::NotEnforced) => return "landlock is not enforced here".into(),
        Ok(_) => {}
        Err(e) => return e,
    }
    if let Err(e) = seccomp(p["net"].as_bool().unwrap_or(false)) {
        return e;
    }
    let mut c = std::process::Command::new(prog);
    c.args(args);
    if let Some(d) = p["cwd"].as_str() {
        c.current_dir(d);
    }
    format!("cannot start {}: {}", prog.to_string_lossy(), c.exec())
}

/// Landlock and seccomp work here: a launcher started with the strictest policy runs `true`.
pub fn works() -> bool {
    static OK: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OK.get_or_init(|| {
        let Ok(me) = std::env::current_exe() else {
            return false;
        };
        // the marker proves a launcher ran the program: any other binary would exit without it
        std::process::Command::new(me)
            .args(["__landlock", r#"{"write":[],"hide":[],"net":false}"#, "--"])
            .args(["/bin/sh", "-c", "echo pacwiz-landlock-ok"])
            .stderr(std::process::Stdio::null())
            .output()
            .is_ok_and(|o| o.status.success() && o.stdout.starts_with(b"pacwiz-landlock-ok"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The launcher's two locks, proved in a child process (both bind the thread that sets them
    /// for good): with no network, a hidden file cannot be read, nothing outside the writable
    /// folder can be written, an internet socket cannot be opened, and ptrace is refused.
    #[test]
    fn landlock_and_seccomp_confine_a_process() {
        let t = std::env::temp_dir().join(format!("pacwiz-confine-{}", std::process::id()));
        if let Ok(dir) = std::env::var("PACWIZ_CONFINE_CHILD") {
            let t = PathBuf::from(dir);
            match landlock(&[t.join("w")], &[t.join("hide")]) {
                Ok(RulesetStatus::NotEnforced) | Err(_) => std::process::exit(77),
                Ok(_) => {}
            }
            seccomp(false).unwrap();
            let mut bad = vec![];
            if std::fs::read_to_string(t.join("hide/secret")).is_ok() {
                bad.push("read a hidden file");
            }
            if std::fs::write(t.join("outside"), "x").is_ok() {
                bad.push("wrote outside");
            }
            if std::fs::write(t.join("w/inside"), "x").is_err() {
                bad.push("could not write inside");
            }
            // SAFETY: plain syscalls with constant arguments
            if unsafe { libc::socket(libc::AF_INET, libc::SOCK_STREAM, 0) } >= 0 {
                bad.push("opened an internet socket");
            }
            if unsafe { libc::socket(libc::AF_UNIX, libc::SOCK_STREAM, 0) } < 0 {
                bad.push("could not open a local socket");
            }
            // reading its own memory through process_vm_readv: allowed by the kernel, refused by
            // the filter (ptrace itself would leave the process stopped if it were let through)
            let (mut src, mut dst) = (7u8, 0u8);
            let l = libc::iovec {
                iov_base: (&mut dst as *mut u8).cast(),
                iov_len: 1,
            };
            let r = libc::iovec {
                iov_base: (&mut src as *mut u8).cast(),
                iov_len: 1,
            };
            if unsafe { libc::process_vm_readv(libc::getpid(), &l, 1, &r, 1, 0) } == 1 {
                bad.push("process_vm_readv was allowed");
            }
            if !bad.is_empty() {
                eprintln!("{}", bad.join("; "));
                std::process::exit(1);
            }
            std::process::exit(0);
        }
        std::fs::create_dir_all(t.join("hide")).unwrap();
        std::fs::create_dir_all(t.join("w")).unwrap();
        std::fs::write(t.join("hide/secret"), "s").unwrap();
        let o = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "llock::tests::landlock_and_seccomp_confine_a_process",
                "--nocapture",
                "--test-threads=1",
            ])
            .env("PACWIZ_CONFINE_CHILD", &t)
            .output()
            .unwrap();
        let _ = std::fs::remove_dir_all(&t);
        if o.status.code() == Some(77) {
            eprintln!("landlock is not enforced on this kernel: skipped");
            return;
        }
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    }

    #[test]
    fn the_launcher_refuses_a_bad_policy() {
        assert!(
            launch("not json", std::ffi::OsStr::new("true"), &[]).starts_with("bad sandbox policy")
        );
    }

    #[test]
    fn hidden_paths_are_never_under_a_grant() {
        let home = std::env::temp_dir().join(format!("pacwiz-ll-{}", std::process::id()));
        for d in [".ssh", ".config/gh", ".config/other", "work/x"] {
            std::fs::create_dir_all(home.join(d)).unwrap();
        }
        std::fs::write(home.join(".netrc"), "x").unwrap();
        let hide = vec![
            home.join(".ssh"),
            home.join(".config/gh"),
            home.join(".netrc"),
        ];
        let g = readable(&hide);
        for h in &hide {
            assert!(
                !g.iter().any(|p| h.starts_with(p)),
                "{h:?} is under a grant: {g:?}"
            );
        }
        // what is not hidden stays readable
        for keep in [
            home.join("work"),
            home.join(".config/other"),
            PathBuf::from("/usr"),
        ] {
            assert!(
                g.iter().any(|p| keep.starts_with(p)),
                "{keep:?} not granted"
            );
        }
        let _ = std::fs::remove_dir_all(home);
    }
}
