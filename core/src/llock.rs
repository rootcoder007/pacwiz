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
//!   writing only in the policy's folders and /dev, never in a hidden or read-only path inside
//!   them (granted the same way, sibling by sibling). Landlock ABI 3 (Linux 6.2) or later only:
//!   before it, truncate() of any file is not covered, so works() says no.
//! - Network: when the policy has none, no internet socket can be made at all, TCP or UDP
//!   (seccomp refuses socket() for IPv4, IPv6 and raw packets). Landlock can limit TCP only by
//!   port, never by address, so the proxy for allowed sites is not offered here: sandbox.rs uses
//!   bubblewrap for that, or gives no network.
//! - Never, whatever the policy: Unix sockets (D-Bus, docker.sock, X11 and the like reach
//!   programs outside the sandbox; socketpair() still works), io_uring (it makes sockets without
//!   socket()), ptrace and reading other processes' memory, loading kernel modules or BPF,
//!   mounting, keyrings, and typing into the terminal (TIOCSTI, TIOCLINUX). The program also
//!   gives up the controlling terminal. On kernels with Landlock ABI 6 (Linux 6.12), signals to
//!   processes outside the sandbox and abstract Unix sockets outside it are refused too.
//! - Sockets are made only for the families listed: netlink, and IPv4 and IPv6 with the network.
//! - With bubblewrap and the network on (sandbox.rs), the launcher applies Landlock's scopes only
//!   (SCOPE_ONLY): bubblewrap does the rest, but its shared network carries abstract sockets.

use landlock::{
    path_beneath_rules, Access, AccessFs, Ruleset, RulesetAttr, RulesetCreatedAttr, RulesetStatus,
    Scope, ABI,
};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const ABI_: ABI = ABI::V6;

/// The launcher policy that applies only Landlock's scopes (ABI 6): no abstract Unix socket and no
/// signal outside the sandbox.
pub const SCOPE_ONLY: &str = r#"{"scope_only":true}"#;

fn scope_only() -> Result<RulesetStatus, String> {
    if abi() < 6 {
        return Err("landlock: scopes need ABI 6 (Linux 6.12)".into());
    }
    Ruleset::default()
        .scope(Scope::from_all(ABI_))
        .and_then(|r| r.create())
        .and_then(|r| r.restrict_self())
        .map(|s| s.ruleset)
        .map_err(|e| format!("landlock: {e}"))
}

/// The kernel's Landlock ABI version, 0 when it has none (or it is turned off).
pub fn abi() -> i64 {
    // SAFETY: the documented version query: no ruleset, size 0, LANDLOCK_CREATE_RULESET_VERSION
    let v = unsafe {
        libc::syscall(
            libc::SYS_landlock_create_ruleset,
            std::ptr::null::<u8>(),
            0usize,
            1u32,
        )
    };
    v.max(0)
}

/// Every path to grant under `root`, so that nothing in `skip` is reachable: a directory with a
/// skipped path below it is replaced by its entries, one level at a time.
fn grants(root: &Path, skip: &[PathBuf]) -> Vec<PathBuf> {
    fn walk(dir: &Path, skip: &[PathBuf], out: &mut Vec<PathBuf>) {
        if skip.iter().any(|h| h == dir) {
            return;
        }
        if !skip.iter().any(|h| h.starts_with(dir)) {
            // a link is granted where it points: never to a folder above a skipped path
            if dir.is_symlink() {
                match dir.canonicalize() {
                    Ok(t) if !skip.iter().any(|h| h.starts_with(&t) || t.starts_with(h)) => {}
                    _ => return,
                }
            }
            out.push(dir.to_path_buf());
            return;
        }
        // a directory we cannot list: nothing below it is granted (it stays unreachable)
        let Ok(rd) = std::fs::read_dir(dir) else {
            return;
        };
        for e in rd.flatten() {
            walk(&e.path(), skip, out);
        }
    }
    let mut out = vec![];
    walk(root, skip, &mut out);
    out
}

/// The paths and, for any reached through a link (~/.config linked elsewhere, /home -> /var/home),
/// where they really are: rules and skips compare names, so both must be listed.
fn real(ps: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut out = ps.clone();
    for p in ps {
        if let Ok(c) = p.canonicalize() {
            if c != p && !out.contains(&c) {
                out.push(c);
            }
        }
    }
    out
}

/// Every path to grant reading under, so that nothing in `hide` is reachable.
pub fn readable(hide: &[PathBuf]) -> Vec<PathBuf> {
    grants(Path::new("/"), hide)
}

/// Every path to grant writing under: the write folders without the hidden and read-only paths
/// inside them, except that a write folder inside a read-only one (the lab in pacwiz's folder)
/// is writable itself.
pub fn writable(write: &[PathBuf], hide: &[PathBuf], ro: &[PathBuf]) -> Vec<PathBuf> {
    let both: Vec<PathBuf> = hide.iter().chain(ro).cloned().collect();
    let mut out = vec![];
    for w in write.iter().filter(|p| p.exists()) {
        let inside_ro = ro.iter().any(|r| w.starts_with(r) && w != r);
        out.extend(grants(w, if inside_ro { hide } else { &both }));
    }
    out
}

fn landlock(write: &[PathBuf], hide: &[PathBuf], ro: &[PathBuf]) -> Result<RulesetStatus, String> {
    if abi() < 3 {
        return Err(
            "landlock: the kernel's ABI is below 3 (Linux 6.2), which leaves truncate() open"
                .into(),
        );
    }
    let (write, hide, ro) = (real(write.to_vec()), real(hide.to_vec()), real(ro.to_vec()));
    let (write, hide, ro) = (&write[..], &hide[..], &ro[..]);
    let all = AccessFs::from_all(ABI_);
    let read = AccessFs::from_read(ABI_);
    let mut w = writable(write, hide, ro);
    w.push("/dev".into());
    let st = Ruleset::default()
        .handle_access(all)
        .and_then(|r| r.scope(Scope::from_all(ABI_)))
        .and_then(|r| r.create())
        .and_then(|r| r.add_rules(path_beneath_rules(readable(hide), read)))
        .and_then(|r| r.add_rules(path_beneath_rules(&w, all)))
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
        // io_uring makes sockets without socket(), past the rules below
        libc::SYS_io_uring_setup,
        libc::SYS_io_uring_enter,
        libc::SYS_io_uring_register,
    ] {
        rules.insert(sc, vec![]); // matched whatever the arguments
    }
    // argument `i` (its low 32 bits: the kernel reads domains and ioctl requests as int) is `v`
    let is = |i: u8, v: u64| -> Result<SeccompRule, String> {
        SeccompCondition::new(i, SeccompCmpArgLen::Dword, SeccompCmpOp::Eq, v)
            .and_then(|c| SeccompRule::new(vec![c]))
            .map_err(|e| e.to_string())
    };
    // socket() only for the families listed (a list of refused ones left AF_VSOCK, AF_TIPC, AF_RDS,
    // Bluetooth and the like open): netlink, which glibc and `ip` read addresses through, and the
    // internet ones with the network. Never Unix sockets: a path like /run/user/UID/bus or
    // docker.sock reaches a program outside that does what it is told (socketpair, a different
    // call, stays for pipes between children). The conditions of one rule must all hold: the
    // domain is none of these
    let mut ok = vec![libc::AF_NETLINK];
    if net {
        ok.extend([libc::AF_INET, libc::AF_INET6]);
    }
    let not = ok
        .iter()
        .map(|&d| SeccompCondition::new(0, SeccompCmpArgLen::Dword, SeccompCmpOp::Ne, d as u64))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    rules.insert(
        libc::SYS_socket,
        vec![SeccompRule::new(not).map_err(|e| e.to_string())?],
    );
    // typing into the terminal pacwiz runs in, as if the user had
    #[allow(clippy::unnecessary_cast)] // u64 on glibc, int on musl
    rules.insert(
        libc::SYS_ioctl,
        vec![is(1, libc::TIOCSTI as u64)?, is(1, libc::TIOCLINUX as u64)?],
    );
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

/// Give up the controlling terminal, so /dev/tty no longer reaches the user's. lab::run_kept
/// already starts the launcher in a session of its own, with no terminal; this covers a launcher
/// started some other way (TIOCNOTTY from a non-leader drops only this process's terminal).
fn drop_tty() {
    // SAFETY: open/ioctl/close on a descriptor this function owns
    unsafe {
        let fd = libc::open(
            c"/dev/tty".as_ptr(),
            libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC,
        );
        if fd >= 0 {
            libc::ioctl(fd, libc::TIOCNOTTY);
            libc::close(fd);
        }
    }
}

/// The launcher: restrict this process, then become `prog`. Returns only on failure.
pub fn launch(policy: &str, prog: &std::ffi::OsStr, args: &[std::ffi::OsString]) -> String {
    use std::os::unix::process::CommandExt;
    let p: serde_json::Value = match serde_json::from_str(policy) {
        Ok(v) => v,
        Err(e) => return format!("bad sandbox policy: {e}"),
    };
    if p["scope_only"].as_bool() == Some(true) {
        match scope_only() {
            Ok(RulesetStatus::NotEnforced) => {
                return "landlock scopes are not enforced here".into()
            }
            Ok(_) => {}
            Err(e) => return e,
        }
        let e = std::process::Command::new(prog).args(args).exec();
        return format!("cannot start {}: {e}", prog.to_string_lossy());
    }
    let paths = |k: &str| -> Vec<PathBuf> {
        p[k].as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str().map(PathBuf::from))
            .collect()
    };
    // partly enforced is fine from ABI 3 (checked in landlock()): what is missing is newer extras
    match landlock(&paths("write"), &paths("hide"), &paths("ro")) {
        Ok(RulesetStatus::NotEnforced) => return "landlock is not enforced here".into(),
        Ok(_) => {}
        Err(e) => return e,
    }
    drop_tty();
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

/// Landlock (ABI 3 or later) and seccomp work here: a launcher started with the strictest policy
/// runs `true`. The one place that decides whether Landlock is used.
pub fn works() -> bool {
    static OK: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OK.get_or_init(|| {
        let Ok(me) = crate::sandbox::launcher() else {
            return false;
        };
        // the marker proves a launcher ran the program: any other binary would exit without it
        abi() >= 3
            && std::process::Command::new(me)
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
            match landlock(&[t.join("w")], &[t.join("w/hide")], &[t.join("w/ro")]) {
                Ok(RulesetStatus::NotEnforced) | Err(_) => std::process::exit(77),
                Ok(_) => {}
            }
            seccomp(false).unwrap();
            let mut bad = vec![];
            if std::fs::read_to_string(t.join("w/hide/secret")).is_ok() {
                bad.push("read a hidden file");
            }
            if std::fs::write(t.join("w/hide/new"), "x").is_ok() {
                bad.push("wrote in a hidden folder inside a writable one");
            }
            if std::fs::write(t.join("w/ro/new"), "x").is_ok() {
                bad.push("wrote in a read-only folder inside a writable one");
            }
            if std::fs::read_to_string(t.join("w/ro/f")).is_err() {
                bad.push("could not read a read-only file");
            }
            if std::fs::write(t.join("outside"), "x").is_ok() {
                bad.push("wrote outside");
            }
            // w holds hidden and read-only paths, so only its other entries are granted
            if std::fs::write(t.join("w/sub/inside"), "x").is_err() {
                bad.push("could not write inside");
            }
            // SAFETY: plain syscalls with constant arguments
            if unsafe { libc::socket(libc::AF_INET, libc::SOCK_STREAM, 0) } >= 0 {
                bad.push("opened an internet socket");
            }
            if unsafe { libc::socket(libc::AF_UNIX, libc::SOCK_STREAM, 0) } >= 0 {
                bad.push("opened a Unix socket");
            }
            // families not listed are refused by the filter (EPERM), not only where the kernel
            // lacks them
            for d in [
                libc::AF_VSOCK,
                libc::AF_PACKET,
                libc::AF_TIPC,
                libc::AF_BLUETOOTH,
            ] {
                let r = unsafe { libc::socket(d, libc::SOCK_DGRAM, 0) };
                if r >= 0 || std::io::Error::last_os_error().raw_os_error() != Some(libc::EPERM) {
                    bad.push("a socket family not listed was not refused");
                }
            }
            if unsafe { libc::socket(libc::AF_NETLINK, libc::SOCK_RAW, libc::NETLINK_ROUTE) } < 0 {
                bad.push("could not open a netlink socket");
            }
            let mut sv = [0; 2];
            if unsafe { libc::socketpair(libc::AF_UNIX, libc::SOCK_STREAM, 0, sv.as_mut_ptr()) }
                != 0
            {
                bad.push("could not make a socket pair");
            }
            // stdin is /dev/null: without the filter these fail with ENOTTY, with it EPERM
            let ch = 0u8;
            for req in [libc::TIOCSTI, libc::TIOCLINUX] {
                let r = unsafe { libc::ioctl(0, req, &ch) };
                if r == 0 || std::io::Error::last_os_error().raw_os_error() != Some(libc::EPERM) {
                    bad.push("a terminal ioctl that types was not refused");
                }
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
        std::fs::create_dir_all(t.join("w/hide")).unwrap();
        std::fs::create_dir_all(t.join("w/ro")).unwrap();
        std::fs::create_dir_all(t.join("w/sub")).unwrap();
        std::fs::write(t.join("w/hide/secret"), "s").unwrap();
        std::fs::write(t.join("w/ro/f"), "r").unwrap();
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
            eprintln!("landlock (ABI 3 or later) is not enforced on this kernel: skipped");
            return;
        }
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    }

    /// The scope-only launcher (bubblewrap with the network on): an abstract Unix socket made
    /// outside is reachable before the scope and not after it.
    #[test]
    fn scopes_refuse_abstract_sockets_outside() {
        use std::os::linux::net::SocketAddrExt;
        use std::os::unix::net::{SocketAddr, UnixListener, UnixStream};
        let name = format!("pacwiz-scope-{}", std::process::id());
        if let Ok(n) = std::env::var("PACWIZ_SCOPE_CHILD") {
            let a = SocketAddr::from_abstract_name(n.as_bytes()).unwrap();
            if UnixStream::connect_addr(&a).is_err() {
                std::process::exit(2);
            }
            match scope_only() {
                Ok(RulesetStatus::NotEnforced) | Err(_) => std::process::exit(77),
                Ok(_) => {}
            }
            std::process::exit(i32::from(UnixStream::connect_addr(&a).is_ok()));
        }
        if abi() < 6 {
            eprintln!("landlock ABI 6 is not here: skipped");
            return;
        }
        let a = SocketAddr::from_abstract_name(name.as_bytes()).unwrap();
        let _l = UnixListener::bind_addr(&a).unwrap();
        let o = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "llock::tests::scopes_refuse_abstract_sockets_outside",
                "--test-threads=1",
            ])
            .env("PACWIZ_SCOPE_CHILD", &name)
            .output()
            .unwrap();
        assert_eq!(o.status.code(), Some(0), "{o:?}");
    }

    #[test]
    fn the_launcher_refuses_a_bad_policy() {
        assert!(
            launch("not json", std::ffi::OsStr::new("true"), &[]).starts_with("bad sandbox policy")
        );
    }

    #[test]
    fn landlock_is_used_only_from_abi_3() {
        if works() {
            assert!(abi() >= 3, "abi {}", abi());
        }
    }

    #[test]
    fn hidden_paths_are_never_under_a_grant() {
        let home = std::env::temp_dir().join(format!("pacwiz-ll-{}", std::process::id()));
        for d in [
            ".ssh",
            ".config/gh",
            ".config/other",
            "work/x",
            "pz/labs/1",
            "pz/labs/2",
        ] {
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
        // writing in home (--here at home): not the hidden paths, not pacwiz's folder, but the
        // lab inside it
        let w = writable(
            &[home.clone(), home.join("pz/labs/1")],
            &[home.join(".ssh"), home.join("pz/labs/2")],
            &[home.join("pz")],
        );
        let under = |p: &Path| w.iter().any(|g| p.starts_with(g));
        assert!(under(&home.join("work/x")) && under(&home.join("pz/labs/1")));
        assert!(!under(&home.join(".ssh")) && !under(&home.join("pz/labs/2")));
        assert!(!under(&home.join("pz/config.json")), "{w:?}");
        // a hidden path reached through a link is hidden where it really is too
        std::fs::create_dir_all(home.join("real/gh")).unwrap();
        std::os::unix::fs::symlink(home.join("real"), home.join("cfg")).unwrap();
        let h = real(vec![home.join("cfg/gh")]);
        assert!(
            h.contains(&home.join("real/gh").canonicalize().unwrap()),
            "{h:?}"
        );
        let g = readable(&h);
        assert!(
            !g.iter()
                .any(|p| home.join("real/gh").canonicalize().unwrap().starts_with(p)),
            "{g:?}"
        );
        // a grant follows a link, so a link to a folder above a hidden path is not granted
        std::os::unix::fs::symlink(&home, home.join("up")).unwrap();
        std::os::unix::fs::symlink("/usr", home.join("usr")).unwrap();
        let g = readable(&hide);
        assert!(!g.contains(&home.join("up")), "{g:?}");
        assert!(g.contains(&home.join("usr")));
        let _ = std::fs::remove_dir_all(home);
    }
}
