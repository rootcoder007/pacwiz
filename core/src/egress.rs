//! Network for model code limited to named sites, and API keys that code never sees.
//!
//! With the network off, code the model writes can still reach the sites in the `hosts` setting
//! (a name covers its subdomains), and any host the user said yes to when the model asked. Its
//! traffic goes through a proxy in this process. On Linux the sandbox has a network of its own,
//! with only loopback, and a relay inside it (`pacwiz __relay`) carries connections to the
//! proxy's socket. On macOS, Seatbelt lets the sandbox reach the proxy's local port and nothing
//! else. Windows: the same once an administrator lets the sandbox reach loopback (win_loopback).
//!
//! `keyhosts` names keys from keys.env and the hosts each may go to (NAME=host,host;NAME2=host).
//! A key goes only into requests that read (GET, HEAD, OPTIONS): once a request on a connection
//! writes (POST, PUT, PATCH, DELETE), keys stop being put in on it, so a fooled model cannot use
//! your key to send data out. `NAME:write=host` lets that key write too.
//! Code gets a stand-in of the same length in $NAME. For those hosts only, the proxy ends TLS
//! itself (with a certificate from a CA made for this run, which the sandbox is told to trust),
//! puts the real key in where the stand-in is, and puts the stand-in back in what comes back.
//! A key goes to no other host, and code cannot read keys.env. What it cannot stop: a server on
//! one of those hosts that sends the key back encoded (compressed, for instance) shows it to the
//! code.
//!
//! The proxy refuses loopback, link-local (cloud metadata) and unspecified addresses whatever
//! the name says, so an allowed name cannot be pointed at this machine.

use std::collections::VecDeque;
use std::io::{self, Read, Write};
use std::net::{IpAddr, Shutdown, TcpListener, TcpStream, ToSocketAddrs};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// One key and where it may go.
#[derive(Clone, Debug)]
pub struct Route {
    pub name: String,
    pub key: String,
    pub stand: String,
    pub hosts: Vec<String>,
    /// may go into requests that write (`NAME:write=` in keyhosts)
    pub write: bool,
}

static EXTRA: Mutex<Vec<String>> = Mutex::new(Vec::new());
static BLOCKED: Mutex<Vec<String>> = Mutex::new(Vec::new());
static WITHHELD: Mutex<Vec<String>> = Mutex::new(Vec::new());
static CLEAR: Mutex<Vec<String>> = Mutex::new(Vec::new());
static PACKED: Mutex<Vec<String>> = Mutex::new(Vec::new());

// Tests only (never in the program): the upstream a test's own server stands in for, since the
// proxy rightly refuses this machine; and a root certificate for that server's TLS.
#[cfg(test)]
static TEST_UP: Mutex<Option<std::net::SocketAddr>> = Mutex::new(None);
/// and the hosts a test's proxy allows, seen by allowed() and port_ok() but not by hosts() and
/// wanted(), so the sandbox's own tests running alongside are not put behind the proxy
#[cfg(test)]
static TEST_HOSTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
#[cfg(test)]
static TEST_ROOT: Mutex<Option<rustls::pki_types::CertificateDer<'static>>> = Mutex::new(None);

fn norm(h: &str) -> String {
    h.trim()
        .trim_start_matches("*.")
        .trim_end_matches('.')
        .to_ascii_lowercase()
}

/// A list entry's host and port: `host` or `host:port`.
fn entry(pat: &str) -> (&str, Option<u16>) {
    // a port only after a name, an IPv4 address or a bracketed IPv6 one: ::1 is an address
    fn bare(h: &str) -> &str {
        h.trim_start_matches('[').trim_end_matches(']')
    }
    match pat.rsplit_once(':') {
        Some((h, p)) if p.parse::<u16>().is_ok() && (!h.contains(':') || h.ends_with(']')) => {
            (bare(h), p.parse().ok())
        }
        _ => (bare(pat), None),
    }
}

/// `host` is `pat` (its host part) or one of its subdomains.
pub fn matches(host: &str, pat: &str) -> bool {
    let (h, p) = (norm(host), norm(entry(pat).0));
    !p.is_empty() && (h == p || h.ends_with(&format!(".{p}")))
}

fn split(s: &str) -> Vec<String> {
    s.split(',').map(norm).filter(|h| !h.is_empty()).collect()
}

/// NAME=host,host;NAME2=host, with the keys looked up in `keys`. Names without a key, and keys
/// too short for a stand-in that cannot be mistaken for something else, are left out.
pub fn parse_routes(spec: &str, keys: &[(String, String)]) -> Vec<Route> {
    spec.split(';')
        .filter_map(|r| r.split_once('='))
        .filter_map(|(n, hs)| {
            let (n, write) = match n.trim().strip_suffix(":write") {
                Some(n) => (n, true),
                None => (n, false),
            };
            let name = n.trim().to_string();
            let key = keys.iter().find(|(k, _)| *k == name)?.1.clone();
            let hosts = split(hs);
            (key.len() >= 12 && !hosts.is_empty()).then(|| Route {
                stand: stand_in(key.len()),
                name,
                key,
                hosts,
                write,
            })
        })
        .collect()
}

/// "pacwiz" and random hex from the system's cryptographic generator, `n` characters long:
/// unguessable, and in practice never the same as text that is already in a request.
fn stand_in(n: usize) -> String {
    let mut s = String::from("pacwiz");
    if n > s.len() {
        s.push_str(&hex((n - s.len()).div_ceil(2)));
    }
    s.truncate(n);
    s
}

/// The routes of this run (keyhosts and keys.env, read once).
pub fn routes() -> &'static [Route] {
    static R: OnceLock<Vec<Route>> = OnceLock::new();
    R.get_or_init(|| {
        let spec = std::env::var("PACWIZ_KEYHOSTS").unwrap_or_default();
        if spec.trim().is_empty() {
            return vec![];
        }
        let keys = crate::secrets::read(&crate::lab::home()).unwrap_or_default();
        let r = parse_routes(&spec, &keys);
        for n in spec
            .split(';')
            .filter_map(|r| r.split_once('='))
            .map(|r| r.0.trim().trim_end_matches(":write"))
        {
            if !r.iter().any(|x| x.name == n) {
                eprintln!("  note: keyhosts names {n}, which keys.env does not hold (or it is under 12 characters); it is not sent anywhere");
            }
        }
        r
    })
}

/// Every host model code may reach with the network off.
pub fn hosts() -> Vec<String> {
    let mut h = split(&std::env::var("PACWIZ_HOSTS").unwrap_or_default());
    h.extend(EXTRA.lock().unwrap().iter().cloned());
    h.extend(routes().iter().flat_map(|r| r.hosts.iter().cloned()));
    h
}

pub fn allowed(host: &str) -> bool {
    #[cfg(test)]
    if allowed_in(host, &TEST_HOSTS.lock().unwrap()) {
        return true;
    }
    allowed_in(host, &hosts())
}

fn allowed_in(host: &str, hs: &[String]) -> bool {
    hs.iter().any(|p| matches(host, p))
}

/// Allowed sites are reachable on the web ports (443, and 80 for plain http) unless an entry
/// names another port (`host:8443`): an allowed name is not a way to reach mail, ssh or
/// anything else listening there.
pub fn port_ok(host: &str, port: u16) -> bool {
    #[cfg(test)]
    if port_ok_in(host, port, &TEST_HOSTS.lock().unwrap()) {
        return true;
    }
    port_ok_in(host, port, &hosts())
}

fn port_ok_in(host: &str, port: u16, hs: &[String]) -> bool {
    port == 443
        || port == 80
        || hs
            .iter()
            .any(|p| matches(host, p) && entry(p).1 == Some(port))
}

/// A CONNECT tunnel carries bytes pacwiz cannot check: on 443 the TLS name is checked, but on
/// any other port there is no name and no Host to set, so a tunnel to an allowed name could
/// reach any site sharing its address (a CDN). Other ports only when the hosts setting names
/// that exact host:port; plain http goes as a proxy request, whose Host pacwiz sets.
pub fn tunnel_ok(host: &str, port: u16) -> bool {
    #[cfg(test)]
    if tunnel_ok_in(host, port, &TEST_HOSTS.lock().unwrap()) {
        return true;
    }
    tunnel_ok_in(host, port, &hosts())
}

fn tunnel_ok_in(host: &str, port: u16, hs: &[String]) -> bool {
    port == 443
        || hs.iter().any(|p| {
            let (h, pp) = entry(p);
            pp == Some(port) && norm(h) == norm(host)
        })
}

/// The user said yes to this host for the rest of the session.
pub fn allow(host: &str) {
    allow_in(&mut EXTRA.lock().unwrap(), host);
}

fn allow_in(list: &mut Vec<String>, host: &str) {
    list.push(norm(host));
}

/// Sites that compressed a reply after a key went to them (the reply was not passed on, since
/// a compressed echo of the key could not be turned back into the stand-in), since the last call.
pub fn take_packed() -> Vec<String> {
    std::mem::take(&mut *PACKED.lock().unwrap())
}

/// Sites with a key that code reached over plain http (so without the key), since the last call.
pub fn take_clear() -> Vec<String> {
    std::mem::take(&mut *CLEAR.lock().unwrap())
}

/// Requests that wrote and so went without a key, since the last call.
pub fn take_withheld() -> Vec<String> {
    let mut w = WITHHELD.lock().unwrap();
    let mut out: Vec<String> = w.drain(..).collect();
    out.dedup();
    out
}

/// Hosts refused since the last call.
pub fn take_blocked() -> Vec<String> {
    let mut b = BLOCKED.lock().unwrap();
    let mut out: Vec<String> = b.drain(..).collect();
    out.dedup();
    out
}

/// The proxy is needed: some host is allowed and this system can confine code to it.
pub fn wanted() -> bool {
    !hosts().is_empty() && (cfg!(unix) || win_loopback())
}

/// Windows: an AppContainer may not reach loopback, so not the proxy either, until an
/// administrator exempts the pacwiz.sandbox container once:
///   CheckNetIsolation LoopbackExempt -a -n=pacwiz.sandbox
/// Without it the network stays off and pacwiz says how to turn the sites on.
pub fn win_loopback() -> bool {
    static OK: OnceLock<bool> = OnceLock::new();
    *OK.get_or_init(|| {
        if !cfg!(windows) {
            return false;
        }
        let ok = std::process::Command::new("CheckNetIsolation")
            .args(["LoopbackExempt", "-s"])
            .output()
            .is_ok_and(|o| String::from_utf8_lossy(&o.stdout).to_lowercase().contains("pacwiz.sandbox"));
        if !ok {
            eprintln!("  note: on Windows the sites in `hosts` need one step as administrator: CheckNetIsolation LoopbackExempt -a -n=pacwiz.sandbox (until then the network stays off)");
        }
        ok
    })
}

// ---- the proxy ----

trait Conn: Read + Write + Send {
    fn dup(&self) -> io::Result<Box<dyn Conn>>;
    fn wait(&self, d: Option<Duration>) -> io::Result<()>;
    fn end(&self);
}

impl Conn for TcpStream {
    fn dup(&self) -> io::Result<Box<dyn Conn>> {
        Ok(Box::new(self.try_clone()?))
    }
    fn wait(&self, d: Option<Duration>) -> io::Result<()> {
        self.set_read_timeout(d)
    }
    fn end(&self) {
        let _ = self.shutdown(Shutdown::Write);
    }
}

#[cfg(unix)]
impl Conn for std::os::unix::net::UnixStream {
    fn dup(&self) -> io::Result<Box<dyn Conn>> {
        Ok(Box::new(self.try_clone()?))
    }
    fn wait(&self, d: Option<Duration>) -> io::Result<()> {
        self.set_read_timeout(d)
    }
    fn end(&self) {
        let _ = self.shutdown(Shutdown::Write);
    }
}

/// Where the proxy listens: a local port, and on Unix a socket the Linux relay connects to.
pub struct Proxy {
    pub port: u16,
    pub sock: PathBuf,
    /// the system's CA bundle with this run's CA added, when some key is injected
    pub ca: Option<PathBuf>,
}

/// Start the proxy (once per process).
pub fn start() -> Result<&'static Proxy, String> {
    static P: OnceLock<Result<Proxy, String>> = OnceLock::new();
    P.get_or_init(|| {
        // Linux with bubblewrap reaches the proxy only through the socket below (its relay), so no
        // TCP port is opened there: any user of the machine could connect to one
        let socket_only = cfg!(target_os = "linux")
            && crate::sandbox::mode() != "off"
            && crate::sandbox::kind() == Some("bubblewrap");
        let port = if socket_only {
            0
        } else {
            // the Windows user sandbox's network fence lets its account reach loopback on
            // sandbox-runtime's proxy ports only (srt-win's default range, 60080-60089)
            let tcp = if crate::sandbox::kind() == Some("windows-user") {
                (60080..=60089)
                    .find_map(|p| TcpListener::bind(("127.0.0.1", p)).ok())
                    .ok_or(
                        "no free port in 60080-60089, the ports the Windows user sandbox may reach",
                    )?
            } else {
                TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?
            };
            let port = tcp.local_addr().map_err(|e| e.to_string())?.port();
            std::thread::spawn(move || {
                for c in tcp.incoming().flatten() {
                    std::thread::spawn(move || serve(Box::new(c), true));
                }
            });
            port
        };
        // the socket lives in a folder only you can enter, made new for this run (create_dir fails
        // when the name exists, so nobody can prepare it): no other user can reach the socket,
        // not even in the moment between making it and setting its mode
        let tmp = std::env::temp_dir();
        let dir = tmp.join(format!("pacwiz-proxy-{}-{}", std::process::id(), hex(4)));
        let sock = dir.join("s");
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            tidy(&tmp);
            std::fs::DirBuilder::new()
                .mode(0o700)
                .create(&dir)
                .map_err(|e| format!("{}: {e}", dir.display()))?;
            let l = std::os::unix::net::UnixListener::bind(&sock).map_err(|e| e.to_string())?;
            std::thread::spawn(move || {
                for c in l.incoming().flatten() {
                    std::thread::spawn(move || serve(Box::new(c), false));
                }
            });
        }
        let ca = if routes().is_empty() {
            None
        } else {
            ca_bundle(&dir)
        };
        Ok(Proxy { port, sock, ca })
    })
    .as_ref()
    .map_err(Clone::clone)
}

/// The variables that send a program's traffic to the proxy on `port`: the usual four, Node's
/// switch to honour them, and Java's system properties (Java reads none of the others).
pub fn proxy_vars(port: u16) -> Vec<(String, String)> {
    proxy_vars_with(port, java_agent())
}

/// As proxy_vars, with the Java agent given.
fn proxy_vars_with(port: u16, agent: Option<PathBuf>) -> Vec<(String, String)> {
    let url = format!("http://pacwiz:{}@127.0.0.1:{port}", secret());
    let mut v: Vec<(String, String)> = ["HTTP_PROXY", "HTTPS_PROXY", "http_proxy", "https_proxy"]
        .iter()
        .map(|k| (k.to_string(), url.clone()))
        .collect();
    for k in ["NO_PROXY", "no_proxy"] {
        v.push((k.into(), String::new()));
    }
    v.push(("NODE_USE_ENV_PROXY".into(), "1".into()));
    // IPv4: on macOS Java connects through IPv6 sockets (::ffff:127.0.0.1), which the sandbox's
    // rule for the proxy port does not match
    let mut java = format!("-Djava.net.preferIPv4Stack=true -Dhttp.proxyHost=127.0.0.1 -Dhttp.proxyPort={port} -Dhttps.proxyHost=127.0.0.1 -Dhttps.proxyPort={port}");
    // Java answers a proxy's password request over HTTPS only from an Authenticator: the agent
    // installs one (and trusts the proxy's certificate), where a JDK can build it
    if let Some(a) = agent {
        let a = a.display().to_string();
        java += &if a.contains(' ') {
            format!(" \"-javaagent:{a}\"")
        } else {
            format!(" -javaagent:{a}")
        };
    }
    v.push(("JAVA_TOOL_OPTIONS".into(), java));
    v
}

const AGENT: &str = include_str!("../java/PacwizAgent.java");

/// pacwiz's Java agent, built once with the JDK's javac and jar into the pacwiz folder (named by
/// its source, so a new pacwiz builds a new one). None without a JDK: Java then runs as before.
pub fn java_agent() -> Option<std::path::PathBuf> {
    static A: OnceLock<Option<std::path::PathBuf>> = OnceLock::new();
    A.get_or_init(|| {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        std::hash::Hash::hash(AGENT, &mut h);
        let dir = crate::lab::home().join("java");
        let jar = dir.join(format!(
            "pacwiz-agent-{:016x}.jar",
            std::hash::Hasher::finish(&h)
        ));
        if jar.is_file() {
            return Some(jar);
        }
        if !crate::prov::on_path("javac") || !crate::prov::on_path("jar") {
            return None;
        }
        let work = dir.join(format!("build-{}", std::process::id()));
        std::fs::create_dir_all(work.join("classes")).ok()?;
        std::fs::write(work.join("PacwizAgent.java"), AGENT).ok()?;
        std::fs::write(work.join("manifest.txt"), "Premain-Class: PacwizAgent\n").ok()?;
        let ok = |c: &mut std::process::Command| c.output().is_ok_and(|o| o.status.success());
        // the oldest target this javac still builds, so any Java on the machine can load it
        let built = ["8", "11", "17"].iter().any(|r| {
            ok(std::process::Command::new("javac")
                .args(["--release", r, "-nowarn", "-d"])
                .arg(work.join("classes"))
                .arg(work.join("PacwizAgent.java")))
        }) && ok(std::process::Command::new("jar")
            .arg("cfm")
            .arg(&jar)
            .arg(work.join("manifest.txt"))
            .arg("-C")
            .arg(work.join("classes"))
            .arg("."));
        let _ = std::fs::remove_dir_all(&work);
        built.then_some(jar)
    })
    .clone()
}

/// Remove the proxy folders (and the bare sockets of older versions) of pacwiz runs that have
/// ended: on Linux a run has ended when its process is gone from /proc. Elsewhere the system's
/// per-user temporary folder is cleaned by the system.
#[cfg(unix)]
fn tidy(tmp: &std::path::Path) {
    if !cfg!(target_os = "linux") {
        return;
    }
    let Ok(rd) = std::fs::read_dir(tmp) else {
        return;
    };
    for e in rd.flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        let Some(rest) = n.strip_prefix("pacwiz-proxy-") else {
            continue;
        };
        let pid: String = rest.chars().take_while(char::is_ascii_digit).collect();
        if pid.is_empty() || std::path::Path::new("/proc").join(&pid).exists() {
            continue;
        }
        // a name another user made is theirs: remove_* fails on it, and that is fine
        let _ = std::fs::remove_dir_all(e.path()).or_else(|_| std::fs::remove_file(e.path()));
    }
}

/// This run's secret. A connection on the TCP port must present it (Proxy-Authorization), so other
/// users of the machine cannot send requests through the proxy, with your keys added. The socket
/// needs none: it sits in a folder only you can enter.
fn secret() -> &'static str {
    static S: OnceLock<String> = OnceLock::new();
    S.get_or_init(|| hex(18))
}

/// `n` random bytes from the system, as hex.
// rustls' ring provider: deprecated in name only, as where the CA is made
#[allow(deprecated)]
fn hex(n: usize) -> String {
    let mut b = vec![0u8; n];
    rustls::crypto::ring::default_provider()
        .secure_random
        .fill(&mut b)
        .expect("the system's random numbers");
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Standard base64, with padding.
fn b64(d: &[u8]) -> String {
    const A: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = String::new();
    for c in d.chunks(3) {
        let n = c
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, b)| n | (*b as u32) << (16 - 8 * i));
        for i in 0..4 {
            o.push(if i <= c.len() {
                A[(n >> (18 - 6 * i) & 63) as usize] as char
            } else {
                '='
            });
        }
    }
    o
}

/// Does the request head carry this run's secret? Compared in constant time.
fn authorized(head: &str) -> bool {
    let want = format!("Basic {}", b64(format!("pacwiz:{}", secret()).as_bytes()));
    head.lines().skip(1).any(|l| {
        l.split_once(':').is_some_and(|(k, v)| {
            let v = v.trim().as_bytes();
            k.trim().eq_ignore_ascii_case("proxy-authorization")
                && v.len() == want.len()
                && v.iter()
                    .zip(want.as_bytes())
                    .fold(0u8, |d, (a, b)| d | (a ^ b))
                    == 0
        })
    })
}

/// Environment for sandboxed code: the proxy on `port`, the CA bundle, the stand-ins.
pub fn env(port: u16) -> Vec<(String, String)> {
    let mut v = proxy_vars(port);
    if let Some(Some(ca)) = start().ok().map(|p| p.ca.as_ref()) {
        let ca = ca.display().to_string();
        for k in [
            "PACWIZ_PROXY_CA",
            "SSL_CERT_FILE",
            "CURL_CA_BUNDLE",
            "REQUESTS_CA_BUNDLE",
            "PIP_CERT",
            "NODE_EXTRA_CA_CERTS",
            "GIT_SSL_CAINFO",
        ] {
            v.push((k.into(), ca.clone()));
        }
        for r in routes() {
            v.push((r.name.clone(), r.stand.clone()));
        }
    }
    v
}

/// Read up to the end of the request head. Returns (head, bytes after it).
fn head(c: &mut dyn Conn) -> io::Result<(String, Vec<u8>)> {
    let mut buf = Vec::new();
    let mut b = [0u8; 4096];
    loop {
        let n = c.read(&mut b)?;
        if n == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        buf.extend_from_slice(&b[..n]);
        if let Some(i) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            let rest = buf.split_off(i + 4);
            return Ok((String::from_utf8_lossy(&buf).into_owned(), rest));
        }
        if buf.len() > 64 * 1024 {
            return Err(io::ErrorKind::InvalidData.into());
        }
    }
}

fn refuse(c: &mut dyn Conn, code: &str, why: &str) {
    // a 407 names its scheme (RFC 9110): clients such as Java send a password only after one
    let auth = if code.starts_with("407") {
        "Proxy-Authenticate: Basic realm=\"pacwiz\"\r\n"
    } else {
        ""
    };
    let _ = write!(
        c,
        "HTTP/1.1 {code}\r\n{auth}Content-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{why}",
        why.len()
    );
}

/// An address that is this machine, its link, or a cloud's metadata service, in any spelling:
/// IPv4, IPv6, and IPv4 inside IPv6 (mapped ::ffff:a.b.c.d, the old compatible ::a.b.c.d, and
/// NAT64's 64:ff9b::/96), so ::ffff:127.0.0.1 is refused as 127.0.0.1 is.
pub fn local_ip(ip: IpAddr) -> bool {
    let v4 = |v: std::net::Ipv4Addr| {
        v.is_loopback() || v.is_link_local() || v.is_unspecified() || v.is_broadcast()
    };
    match ip {
        IpAddr::V4(v) => v4(v),
        IpAddr::V6(v) => {
            let s = v.segments();
            let embedded = v.to_ipv4_mapped().or_else(|| {
                // ::a.b.c.d (but not :: and ::1, which are themselves) and 64:ff9b::a.b.c.d
                let low = std::net::Ipv4Addr::new(
                    (s[6] >> 8) as u8,
                    s[6] as u8,
                    (s[7] >> 8) as u8,
                    s[7] as u8,
                );
                let compat = s[..6].iter().all(|x| *x == 0) && s[6] != 0;
                let nat64 = s[0] == 0x64 && s[1] == 0xff9b && s[2..6].iter().all(|x| *x == 0);
                (compat || nat64).then_some(low)
            });
            embedded.is_some_and(v4)
                || v.is_loopback()
                || v.is_unspecified()
                || (s[0] & 0xffc0) == 0xfe80
                // AWS's instance metadata over IPv6
                || v == std::net::Ipv6Addr::new(0xfd00, 0xec2, 0, 0, 0, 0, 0, 0x254)
        }
    }
}

/// Addresses of private networks: the LAN, a tailnet or carrier NAT, unique-local IPv6, the
/// benchmark range, multicast. Allowed sites live on the internet; one of these is reached only
/// when the hosts setting names that address itself.
pub fn private_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => {
            let o = v.octets();
            v.is_private()
                || v.is_multicast()
                || (o[0] == 100 && (o[1] & 0xc0) == 64)
                || (o[0] == 198 && (o[1] & 0xfe) == 18)
                || o[0] == 0
                || o[0] >= 240
        }
        IpAddr::V6(v) => {
            let s = v.segments();
            let v4 = |hi: u16, lo: u16| {
                std::net::Ipv4Addr::new((hi >> 8) as u8, hi as u8, (lo >> 8) as u8, lo as u8)
            };
            // an IPv4 address carried inside: mapped, compatible, NAT64 (64:ff9b::/96 and the
            // local-use 64:ff9b:1::/48), 6to4 (2002::/16)
            let compat = s[..6].iter().all(|x| *x == 0) && s[6] != 0;
            let nat64 =
                s[0] == 0x64 && s[1] == 0xff9b && (s[2..6].iter().all(|x| *x == 0) || s[2] == 1);
            let inner = v.to_ipv4_mapped().or_else(|| {
                if compat || nat64 {
                    Some(v4(s[6], s[7]))
                } else if s[0] == 0x2002 {
                    Some(v4(s[1], s[2]))
                } else {
                    None
                }
            });
            inner.is_some_and(|m| private_ip(IpAddr::V4(m)))
                || (s[0] & 0xfe00) == 0xfc00
                || (s[0] & 0xffc0) == 0xfec0
                || v.is_multicast()
        }
    }
}

/// Connect to an allowed host, never to this machine or a link-local address.
fn connect(host: &str, port: u16) -> io::Result<TcpStream> {
    #[cfg(test)]
    if let Some(a) = *TEST_UP.lock().unwrap() {
        return TcpStream::connect_timeout(&a, Duration::from_secs(5));
    }
    // a private address only when the hosts setting names that address itself
    let literal = host.parse::<IpAddr>().is_ok();
    let addrs: Vec<_> = (host, port).to_socket_addrs()?.collect();
    let a = addrs
        .into_iter()
        .find(|a| !local_ip(a.ip()) && (literal || !private_ip(a.ip())))
        .ok_or_else(|| io::Error::new(io::ErrorKind::PermissionDenied, "a local address"))?;
    TcpStream::connect_timeout(&a, Duration::from_secs(20))
}

fn host_port(s: &str, default: u16) -> (String, u16) {
    let bare = |h: &str| h.trim_matches(|c| c == '[' || c == ']').to_string();
    match s.rsplit_once(':') {
        // a port after a name, an IPv4 address or a bracketed IPv6 one
        Some((h, p)) if p.parse::<u16>().is_ok() && (!h.contains(':') || h.ends_with(']')) => {
            (bare(h), p.parse().unwrap_or(default))
        }
        _ => (bare(s), default),
    }
}

/// The key pairs a connection may use: none unless it is encrypted.
fn over_tls(tls: bool, pairs: Vec<(Vec<u8>, Vec<u8>)>) -> Vec<(Vec<u8>, Vec<u8>)> {
    if tls {
        pairs
    } else {
        vec![]
    }
}

/// Connections being served; past MAX_CONN new ones are turned away, so code in the sandbox
/// cannot make the proxy start threads without end.
static OPEN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
const MAX_CONN: usize = 128;

fn serve(mut c: Box<dyn Conn>, tcp: bool) {
    use std::sync::atomic::Ordering;
    struct Slot;
    impl Drop for Slot {
        fn drop(&mut self) {
            OPEN.fetch_sub(1, Ordering::SeqCst);
        }
    }
    let _slot = Slot;
    if OPEN.fetch_add(1, Ordering::SeqCst) >= MAX_CONN {
        refuse(
            &mut *c,
            "503 Service Unavailable",
            "pacwiz: too many connections at once
",
        );
        return;
    }
    let _ = c.wait(Some(Duration::from_secs(30)));
    let Ok((h, rest)) = head(&mut *c) else { return };
    if tcp && !authorized(&h) {
        refuse(
            &mut *c,
            "407 Proxy Authentication Required",
            "pacwiz: this proxy serves pacwiz's sandbox only\n",
        );
        return;
    }
    let line = h.lines().next().unwrap_or("");
    let mut it = line.split_whitespace();
    let (method, target, ver) = (
        it.next().unwrap_or(""),
        it.next().unwrap_or(""),
        it.next().unwrap_or("HTTP/1.1"),
    );
    let (host, port, path) = if method.eq_ignore_ascii_case("CONNECT") {
        let (h, p) = host_port(target, 443);
        (h, p, String::new())
    } else if let Some(u) = target.strip_prefix("http://") {
        let (auth, path) = u.split_at(u.find('/').unwrap_or(u.len()));
        let (h, p) = host_port(auth, 80);
        (
            h,
            p,
            if path.is_empty() {
                "/".into()
            } else {
                path.to_string()
            },
        )
    } else {
        refuse(
            &mut *c,
            "400 Bad Request",
            "pacwiz: only proxy requests here\n",
        );
        return;
    };
    if !allowed(&host) {
        BLOCKED.lock().unwrap().push(host.clone());
        let why = format!(
            "pacwiz: {host} is not on the list of sites this code may reach (the hosts setting)\n"
        );
        refuse(&mut *c, "403 Forbidden", &why);
        return;
    }
    if !port_ok(&host, port) {
        BLOCKED.lock().unwrap().push(format!("{host}:{port}"));
        let why = format!("pacwiz: {host} is allowed on ports 443 and 80; list {host}:{port} to allow that port\n");
        refuse(&mut *c, "403 Forbidden", &why);
        return;
    }
    if method.eq_ignore_ascii_case("CONNECT") && !tunnel_ok(&host, port) {
        BLOCKED.lock().unwrap().push(format!("{host}:{port}"));
        let why = format!("pacwiz: a tunnel (CONNECT) to {host} goes to port 443 only; send plain http as a proxy request (http://{host}/...), or list {host}:{port} to allow a tunnel to that port\n");
        refuse(&mut *c, "403 Forbidden", &why);
        return;
    }
    let up = match connect(&host, port) {
        Ok(u) => u,
        Err(e) => {
            refuse(
                &mut *c,
                "502 Bad Gateway",
                &format!("pacwiz: cannot reach {host}: {e}\n"),
            );
            return;
        }
    };
    let mine: Vec<&Route> = routes()
        .iter()
        .filter(|r| r.hosts.iter().any(|p| matches(&host, p)))
        .collect();
    let pairs: Vec<(Vec<u8>, Vec<u8>)> = mine
        .iter()
        .map(|r| (r.stand.clone().into_bytes(), r.key.clone().into_bytes()))
        .collect();
    let ro: Vec<bool> = mine.iter().map(|r| !r.write).collect();
    if method.eq_ignore_ascii_case("CONNECT") {
        if c.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
            .is_err()
        {
            return;
        }
        // a name on the https port: the first TLS record must name it (another name sent to the
        // same address would reach a site that is not on the list, as CDNs serve many). An
        // address sends no name, and other ports carry other protocols: those go as they are.
        let check = port == 443 && host.parse::<IpAddr>().is_err();
        if pairs.is_empty() && !check {
            let mut up = up;
            if up.write_all(&rest).is_ok() {
                splice(c, Box::new(up), Swap::new(vec![]), vec![]);
            }
        } else if pairs.is_empty() {
            let mut first = rest;
            let mut b = [0u8; 4096];
            while first.len() < 5
                || first.len() < 5 + (usize::from(first[3]) << 8 | usize::from(first[4]))
            {
                if first.len() > 5 + 16384 || c.wait(Some(Duration::from_secs(20))).is_err() {
                    return;
                }
                match c.read(&mut b) {
                    Ok(0) | Err(_) => return,
                    Ok(n) => first.extend_from_slice(&b[..n]),
                }
            }
            if !sni(&first).is_some_and(|n| same_host(&n, &host)) {
                BLOCKED.lock().unwrap().push(format!(
                    "{host} (its TLS connection named another site, or none)"
                ));
                return;
            }
            let mut up = up;
            if up.write_all(&first).is_ok() {
                splice(c, Box::new(up), Swap::new(vec![]), vec![]);
            }
        } else if let Err(e) = mitm(c, up, &host, &pairs, &ro) {
            eprintln!("  pacwiz proxy: {host}: {e}");
        }
    } else {
        // plain http: the request line in origin form, the rest as it came
        // the proxy's own header stays here: the site never sees the secret
        // the Host the site sees is the host that was allowed (a different one would reach
        // another site on the same address), and the connection carries this one request
        let drop = [
            "proxy-authorization:",
            "host:",
            "connection:",
            "proxy-connection:",
            "keep-alive:",
        ];
        let body: String = h
            .split_once("\r\n")
            .map_or("", |x| x.1)
            .split_inclusive("\r\n")
            .filter(|l| {
                let low = l.to_ascii_lowercase();
                !drop.iter().any(|d| low.starts_with(d))
            })
            .collect();
        let auth = match (host.contains(':'), port) {
            (true, 80) => format!("[{host}]"),
            (true, p) => format!("[{host}]:{p}"),
            (false, 80) => host.clone(),
            (false, p) => format!("{host}:{p}"),
        };
        let mut first =
            format!("{method} {path} {ver}\r\nHost: {auth}\r\nConnection: close\r\n{body}")
                .into_bytes();
        first.extend_from_slice(&rest);
        // never a real key over plain http (CWE-319): anyone on the path would read it. The
        // stand-in goes as it is, the site refuses it, and the code is told to use https.
        let pairs = over_tls(false, pairs);
        if !mine.is_empty() {
            CLEAR.lock().unwrap().push(host.clone());
        }
        let mut s = Swap::guarded(pairs, ro, &host);
        let mut out = s.feed(&first);
        out.extend(s.flush());
        let mut up = up;
        if up.write_all(&out).is_ok() {
            splice(c, Box::new(up), s, vec![]);
        }
    }
}

/// Copy both ways until both sides are done; `up` swaps apply client to server, `down` back.
fn splice(c: Box<dyn Conn>, s: Box<dyn Conn>, up: Swap, down: Vec<(Vec<u8>, Vec<u8>)>) {
    let (Ok(c2), Ok(s2)) = (c.dup(), s.dup()) else {
        return;
    };
    let t = std::thread::spawn(move || pipe(c, s, up));
    pipe(s2, c2, Swap::new(down));
    let _ = t.join();
}

fn pipe(mut from: Box<dyn Conn>, mut to: Box<dyn Conn>, mut sw: Swap) {
    // a stand-in split across reads more than 100 ms apart goes out unswapped; it
    // is held only while the bytes so far could be its start
    let _ = from.wait(Some(Duration::from_millis(100)));
    let mut b = [0u8; 16384];
    let mut idle = Instant::now();
    loop {
        match from.read(&mut b) {
            Ok(0) => break,
            Ok(n) => {
                idle = Instant::now();
                if to.write_all(&sw.feed(&b[..n])).is_err() {
                    break;
                }
            }
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                ) =>
            {
                let f = sw.idle();
                if !f.is_empty() && to.write_all(&f).is_err() {
                    break;
                }
                if idle.elapsed() > Duration::from_secs(600) {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    let _ = to.write_all(&sw.flush());
    to.end();
}

/// Replaces each `from` with its `to` in a stream. Every pair is the same length, so lengths in
/// headers stay right.
///
/// Toward the server (`host` set), the stream is read as HTTP/1.x requests: each header block
/// whole, then its body skipped exactly (Content-Length or chunked). A key goes only into a
/// header block (never a body), only when the request is for `host` (one Host header naming it,
/// an origin-form target), and a read-only key only into GET or HEAD without a method override
/// or protocol switch. Anything that cannot be framed for sure (both Content-Length and
/// Transfer-Encoding, a head over HEAD_MAX, an upgrade) ends key swapping for the connection.
pub struct Swap {
    pairs: Vec<(Vec<u8>, Vec<u8>)>,
    /// per pair: a read-only key (missing: may write)
    ro: Vec<bool>,
    /// the site the keys belong to; "" for replies, which are swapped as a plain stream
    host: String,
    held: Vec<u8>,
    /// replies: per byte of `held`, true for a chunked body's framing, which a key may be
    /// split by but is never part of
    mask: Vec<bool>,
    pend: Vec<u8>,
    state: State,
    /// a keyed (TLS) connection: what its request side tells its reply side
    link: Option<Arc<Mutex<Link>>>,
}

/// Shared by the two directions of one keyed connection.
#[derive(Default)]
struct Link {
    host: String,
    /// methods of the requests sent and not yet answered, oldest first: a reply to HEAD has no
    /// body whatever its headers say
    methods: VecDeque<String>,
    /// a key went into a request on this connection
    keyed: bool,
    /// the requests could no longer be read apart, so replies past `methods` cannot be framed
    lost: bool,
}

#[derive(Debug, Clone, PartialEq)]
enum State {
    Head,
    /// bytes of body left
    Body(u64),
    Chunk(Chunk),
    /// no more framing: requests go as they are, without keys; a reply's bytes to the end of
    /// the connection are one body (still swapped back)
    Raw,
    /// a reply that cannot be framed for sure, or compressed after a key went out: nothing
    /// more goes to the code, and the connection is ended
    Dead,
}

#[derive(Debug, Clone, PartialEq)]
enum Chunk {
    Size,
    Data(u64),
    DataEnd,
    Trailer,
}

impl Swap {
    pub fn new(pairs: Vec<(Vec<u8>, Vec<u8>)>) -> Swap {
        Swap::guarded(pairs, vec![], "")
    }

    /// Client to server for `host`: read-only keys (`ro`) go only into requests that read.
    pub fn guarded(pairs: Vec<(Vec<u8>, Vec<u8>)>, ro: Vec<bool>, host: &str) -> Swap {
        Swap {
            pairs,
            ro,
            host: host.to_string(),
            held: vec![],
            mask: vec![],
            pend: vec![],
            state: State::Head,
            link: None,
        }
    }

    /// Replies on a keyed connection, `pairs` as (stand-in, key): each key back to its
    /// stand-in, also in the spellings a site may echo it in (base64, hex, percent-escaped,
    /// JSON-escaped). Replies are read as HTTP/1.x (see `answer`), so a key split by a chunked
    /// body's framing or across reads is still found.
    ///
    /// Still passed on: a key the site changed in a way nobody can predict (hashed, encrypted,
    /// reversed, case-changed, base64 wrapped across lines, inside a zip or image), and a
    /// percent or JSON spelling longer than the stand-in's (the stand-in needs no escapes, and
    /// a different length would break the reply's framing).
    fn reply(pairs: &[(Vec<u8>, Vec<u8>)], link: Arc<Mutex<Link>>) -> Swap {
        let mut v: Vec<(Vec<u8>, Vec<u8>)> = vec![];
        for (stand, key) in pairs {
            for (k, s) in spellings(key).into_iter().zip(spellings(stand)) {
                if !k.is_empty() && k.len() == s.len() && !v.iter().any(|(f, _)| *f == k) {
                    v.push((k, s));
                }
            }
        }
        // the longest first, so a spelling is not cut short by a shorter one at the same place
        v.sort_by_key(|(f, _)| std::cmp::Reverse(f.len()));
        let mut s = Swap::new(v);
        s.link = Some(link);
        s
    }

    /// The reply could not be passed on: the connection should end.
    pub fn dead(&self) -> bool {
        self.state == State::Dead
    }

    pub fn feed(&mut self, data: &[u8]) -> Vec<u8> {
        if self.host.is_empty() {
            return if self.link.is_some() {
                self.answer(data)
            } else {
                self.stream(data)
            };
        }
        self.pend.extend_from_slice(data);
        let mut out = vec![];
        loop {
            match self.state.clone() {
                State::Raw | State::Dead => {
                    out.append(&mut self.pend);
                    break;
                }
                State::Head => {
                    let Some(e) = find(&self.pend, b"\r\n\r\n") else {
                        if self.pend.len() > HEAD_MAX {
                            self.state = State::Raw;
                            continue;
                        }
                        break;
                    };
                    let head: Vec<u8> = self.pend.drain(..e + 4).collect();
                    let (ro_ok, rw_ok, next) = self.judge(&head);
                    if let Some(l) = &self.link {
                        let m = head.split(|&b| b == b' ').next().unwrap_or(&[]);
                        let m = String::from_utf8_lossy(m).into_owned();
                        l.lock().unwrap().methods.push_back(m);
                    }
                    out.extend(self.swap_head(&head, ro_ok, rw_ok));
                    self.state = next;
                }
                State::Body(n) => {
                    if self.pend.is_empty() {
                        break;
                    }
                    let k = (n as usize).min(self.pend.len());
                    out.extend(self.pend.drain(..k));
                    let left = n - k as u64;
                    self.state = if left == 0 {
                        State::Head
                    } else {
                        State::Body(left)
                    };
                }
                State::Chunk(c) => {
                    if !self.chunk(c, &mut out) {
                        break;
                    }
                }
            }
        }
        if self.state == State::Raw {
            if let Some(l) = &self.link {
                l.lock().unwrap().lost = true;
            }
        }
        out
    }

    /// A reply: read as HTTP/1.x messages, each key (in every spelling) swapped back across
    /// reads and chunk framing. Bytes that could start a key are held until the rest comes or
    /// the message ends, never released because the line went quiet: a site that sends a key
    /// in two parts a moment apart would otherwise pass the first part.
    fn answer(&mut self, data: &[u8]) -> Vec<u8> {
        self.pend.extend_from_slice(data);
        let mut out = vec![];
        loop {
            match self.state.clone() {
                State::Dead => {
                    self.pend.clear();
                    self.held.clear();
                    self.mask.clear();
                    return out;
                }
                State::Raw => {
                    let d = std::mem::take(&mut self.pend);
                    self.emit(&d, true, &mut out);
                    break;
                }
                State::Head => {
                    let Some(e) = find(&self.pend, b"\r\n\r\n") else {
                        if self.pend.len() > HEAD_MAX {
                            self.state = State::Dead;
                            continue;
                        }
                        break;
                    };
                    let head: Vec<u8> = self.pend.drain(..e + 4).collect();
                    self.state = self.frame(&head);
                    if self.state != State::Dead {
                        self.emit(&head, true, &mut out);
                        if self.state == State::Head {
                            out.extend(self.scan(true));
                        }
                    }
                }
                State::Body(n) => {
                    if self.pend.is_empty() {
                        break;
                    }
                    let k = (n as usize).min(self.pend.len());
                    let d: Vec<u8> = self.pend.drain(..k).collect();
                    self.emit(&d, true, &mut out);
                    let left = n - k as u64;
                    if left == 0 {
                        self.state = State::Head;
                        out.extend(self.scan(true));
                    } else {
                        self.state = State::Body(left);
                    }
                }
                State::Chunk(c) => {
                    let more = self.chunk(c, &mut out);
                    match self.state {
                        State::Raw => self.state = State::Dead,
                        State::Head => out.extend(self.scan(true)),
                        _ => {}
                    }
                    if !more {
                        break;
                    }
                }
            }
        }
        out.extend(self.scan(false));
        out
    }

    /// How a reply's body is framed (RFC 9112 6.3), from its head. Dead when that cannot be
    /// told for sure, or when the body is compressed after a key went out (the key would pass
    /// unseen); the latter is noted, so the model is told.
    fn frame(&self, head: &[u8]) -> State {
        let text = String::from_utf8_lossy(head);
        if text.replace("\r\n", "").contains(['\r', '\n']) {
            return State::Dead;
        }
        let mut lines = text.split("\r\n");
        let mut p = lines.next().unwrap_or("").splitn(3, ' ');
        let (v, code) = (p.next().unwrap_or(""), p.next().unwrap_or(""));
        let Some(code) = num(code, 10).filter(|_| code.len() == 3) else {
            return State::Dead;
        };
        if v != "HTTP/1.1" && v != "HTTP/1.0" {
            return State::Dead;
        }
        let (mut lens, mut te, mut ce) = (vec![], vec![], vec![]);
        for l in lines.filter(|l| !l.is_empty()) {
            let Some((k, v)) = field(l) else {
                return State::Dead;
            };
            let v = v.trim_matches([' ', '\t']).to_ascii_lowercase();
            match k.to_ascii_lowercase().as_str() {
                "content-length" => lens.push(v),
                "transfer-encoding" => te.push(v),
                "content-encoding" => ce.push(v),
                _ => {}
            }
        }
        let Some(link) = &self.link else {
            return State::Dead;
        };
        let mut l = link.lock().unwrap();
        // an interim reply: the request's own reply follows
        if (100..200).contains(&code) && code != 101 {
            return State::Head;
        }
        let method = match l.methods.pop_front() {
            Some(m) => m,
            None if l.lost => return State::Dead,
            None => String::new(),
        };
        let packed = ce
            .iter()
            .flat_map(|v| v.split(','))
            .any(|x| !x.trim().is_empty() && x.trim() != "identity");
        if l.keyed && packed {
            PACKED.lock().unwrap().push(l.host.clone());
            return State::Dead;
        }
        // the connection becomes another protocol: everything to its end is one body
        if code == 101 || (method == "CONNECT" && (200..300).contains(&code)) {
            return State::Raw;
        }
        if method == "HEAD" || code == 204 || code == 304 {
            return State::Head;
        }
        // a transfer coding other than chunked alone is compressed or framed some other way
        match (te.as_slice(), lens.as_slice()) {
            ([], []) => State::Raw,
            ([t], []) if t == "chunked" => State::Chunk(Chunk::Size),
            ([], [first, rest @ ..]) if rest.iter().all(|x| x == first) => match num(first, 10) {
                Some(0) => State::Head,
                Some(n) => State::Body(n),
                None => State::Dead,
            },
            _ => State::Dead,
        }
    }

    /// Bytes of a message read: a request's go out as they are; a reply's wait in `held` to be
    /// scanned, `data` false for chunk framing (skipped when looking for keys).
    fn emit(&mut self, b: &[u8], data: bool, out: &mut Vec<u8>) {
        if self.link.is_some() && self.host.is_empty() {
            self.held.extend_from_slice(b);
            self.mask.resize(self.held.len(), !data);
        } else {
            out.extend_from_slice(b);
        }
    }

    /// A reply's held bytes with each key found in their data swapped back, and what may go
    /// out: all of it at the end of a message (`all`), else all but a tail that could still
    /// become a key. Every swap keeps the length, so the framing between stays right.
    fn scan(&mut self, all: bool) -> Vec<u8> {
        let idx: Vec<usize> = (0..self.held.len()).filter(|&i| !self.mask[i]).collect();
        let data: Vec<u8> = idx.iter().map(|&i| self.held[i]).collect();
        let (mut i, mut last) = (0, 0);
        'outer: while i < data.len() {
            for (f, t) in &self.pairs {
                if data[i..].starts_with(f) {
                    for (j, b) in t.iter().enumerate() {
                        self.held[idx[i + j]] = *b;
                    }
                    i += f.len();
                    last = i;
                    continue 'outer;
                }
            }
            i += 1;
        }
        let keep = if all {
            0
        } else {
            self.pairs
                .iter()
                .flat_map(|(f, _)| {
                    (1..f.len()).filter(|&k| {
                        k <= data.len() - last && f.starts_with(&data[data.len() - k..])
                    })
                })
                .max()
                .unwrap_or(0)
        };
        let cut = if keep == 0 {
            self.held.len()
        } else {
            idx[data.len() - keep]
        };
        self.mask.drain(..cut);
        self.held.drain(..cut).collect()
    }

    /// One step of a chunked body; false when more bytes are needed.
    fn chunk(&mut self, c: Chunk, out: &mut Vec<u8>) -> bool {
        match c {
            Chunk::Size | Chunk::DataEnd | Chunk::Trailer => {
                let Some(e) = find(&self.pend, b"\r\n") else {
                    if self.pend.len() > HEAD_MAX {
                        self.state = State::Raw;
                        return true;
                    }
                    return false;
                };
                let line: Vec<u8> = self.pend.drain(..e + 2).collect();
                // trailer lines are fields, which may carry a key
                self.emit(&line, c == Chunk::Trailer, out);
                let text = String::from_utf8_lossy(&line[..e]).to_string();
                // a bare CR or LF ends the line early for a lenient server: from there the two
                // readings of the stream differ
                if text.contains(['\r', '\n']) {
                    self.state = State::Raw;
                    return true;
                }
                self.state = match c {
                    Chunk::Size => match num(text.split(';').next().unwrap_or(""), 16) {
                        Some(0) => State::Chunk(Chunk::Trailer),
                        Some(n) => State::Chunk(Chunk::Data(n)),
                        None => State::Raw,
                    },
                    Chunk::DataEnd if text.is_empty() => State::Chunk(Chunk::Size),
                    Chunk::DataEnd => State::Raw,
                    // trailer lines until an empty one ends the body
                    _ if text.is_empty() => State::Head,
                    _ if field(&text).is_some() => State::Chunk(Chunk::Trailer),
                    _ => State::Raw,
                };
                true
            }
            Chunk::Data(n) => {
                if self.pend.is_empty() {
                    return false;
                }
                let k = (n as usize).min(self.pend.len());
                let d: Vec<u8> = self.pend.drain(..k).collect();
                self.emit(&d, true, out);
                let left = n - k as u64;
                self.state = State::Chunk(if left == 0 {
                    Chunk::DataEnd
                } else {
                    Chunk::Data(left)
                });
                true
            }
        }
    }

    /// What a request head allows: read-only keys, keys that may write, and how its body is framed.
    fn judge(&self, head: &[u8]) -> (bool, bool, State) {
        let text = String::from_utf8_lossy(head);
        // line ends other than CRLF, folded lines and lines that are not headers can be read
        // another way by a lenient server, which may then see other requests (and other
        // lengths) than this reading does: keys end for the connection
        let mut bad = text.replace("\r\n", "").contains(['\r', '\n']);
        let mut lines = text.split("\r\n");
        let first = lines.next().unwrap_or("");
        let mut p = first.split(' ');
        let (m, t, v) = (
            p.next().unwrap_or(""),
            p.next().unwrap_or(""),
            p.next().unwrap_or(""),
        );
        let well_formed = p.next().is_none()
            && !m.is_empty()
            && m.bytes().all(|c| c.is_ascii_uppercase())
            && (v == "HTTP/1.1" || v == "HTTP/1.0");
        if !well_formed {
            return (false, false, State::Raw);
        }
        let (mut hosts, mut lens, mut te, mut upgrade, mut over) =
            (vec![], vec![], None, false, false);
        for l in lines.filter(|l| !l.is_empty()) {
            let Some((k, v)) = field(l) else {
                bad = true;
                continue;
            };
            let v = v.trim_matches([' ', '\t']);
            match k.to_ascii_lowercase().as_str() {
                "host" => hosts.push(v.to_string()),
                "content-length" => lens.push(v.to_string()),
                "transfer-encoding" => te = Some(v.to_ascii_lowercase()),
                "upgrade" => upgrade = true,
                "x-http-method-override" | "x-http-method" | "x-method-override" => over = true,
                _ => {}
            }
        }
        // the body's framing, or none to trust (request smuggling: both, or several lengths)
        let next = match (&te, lens.as_slice()) {
            (Some(_), [_, ..]) => State::Raw,
            (Some(te), []) if te == "chunked" => State::Chunk(Chunk::Size),
            (Some(_), []) => State::Raw,
            (None, []) => State::Head,
            (None, [one]) => match num(one, 10) {
                Some(0) => State::Head,
                Some(n) => State::Body(n),
                None => State::Raw,
            },
            (None, [first, rest @ ..]) if rest.iter().all(|x| x == first) => {
                num(first, 10).map_or(State::Raw, |n| {
                    if n == 0 {
                        State::Head
                    } else {
                        State::Body(n)
                    }
                })
            }
            _ => State::Raw,
        };
        let next = if upgrade || m == "CONNECT" || bad {
            State::Raw
        } else {
            next
        };
        let for_host = hosts.len() == 1
            && same_host(&hosts[0], &self.host)
            && (t.starts_with('/') || t == "*")
            && !bad;
        let reads = matches!(m, "GET" | "HEAD") && !over && !upgrade;
        (for_host && reads, for_host, next)
    }

    /// A request head with the stand-ins it may carry replaced: in header values (not Host) and
    /// in the query's values (?key=...), never in the method, the path or a header name, so a
    /// request cannot write the key into a resource's name. A read-only key left out of a
    /// request that writes is noted, so the model is told why.
    fn swap_head(&self, head: &[u8], ro_ok: bool, rw_ok: bool) -> Vec<u8> {
        let may = |k: usize| {
            if self.ro.get(k).copied().unwrap_or(false) {
                ro_ok
            } else {
                rw_ok
            }
        };
        let (mut withheld, mut put) = (false, false);
        let mut swap = |seg: &[u8], out: &mut Vec<u8>| {
            let mut i = 0;
            'outer: while i < seg.len() {
                for (k, (f, t)) in self.pairs.iter().enumerate() {
                    if seg[i..].starts_with(f) {
                        if may(k) {
                            out.extend_from_slice(t);
                            put = true;
                        } else {
                            out.extend_from_slice(f);
                            withheld |= rw_ok && !ro_ok;
                        }
                        i += f.len();
                        continue 'outer;
                    }
                }
                out.push(seg[i]);
                i += 1;
            }
        };
        let mut lines: Vec<Vec<u8>> = vec![];
        for (n, l) in head.split_inclusive(|&b| b == b'\n').enumerate() {
            let mut out = Vec::with_capacity(l.len());
            match l
                .iter()
                .position(|&b| b == if n == 0 { b'?' } else { b':' })
            {
                Some(q) if n == 0 => {
                    let end = q + l[q..]
                        .iter()
                        .position(|&b| b == b' ')
                        .unwrap_or(l.len() - q);
                    out.extend_from_slice(&l[..=q]);
                    for (j, part) in l[q + 1..end].split(|&b| b == b'&').enumerate() {
                        if j > 0 {
                            out.push(b'&');
                        }
                        match part.iter().position(|&b| b == b'=') {
                            Some(e) => {
                                out.extend_from_slice(&part[..=e]);
                                swap(&part[e + 1..], &mut out);
                            }
                            None => out.extend_from_slice(part),
                        }
                    }
                    out.extend_from_slice(&l[end..]);
                }
                Some(c) if n > 0 && !l[..c].eq_ignore_ascii_case(b"host") => {
                    out.extend_from_slice(&l[..=c]);
                    swap(&l[c + 1..], &mut out);
                }
                _ => out.extend_from_slice(l),
            }
            lines.push(out);
        }
        if put {
            if let Some(l) = &self.link {
                l.lock().unwrap().keyed = true;
            }
            // replies are swapped back by the key's bytes, which compression hides, so a
            // request carrying a key asks for an uncompressed reply; a site that compresses
            // anyway has its reply cut off (see `frame`)
            lines.retain(|l| {
                let l = l.to_ascii_lowercase();
                !l.starts_with(b"accept-encoding:") && !l.starts_with(b"te:")
            });
            let blank = lines.len() - 1;
            lines.insert(blank, b"Accept-Encoding: identity\r\n".to_vec());
        }
        if withheld {
            WITHHELD.lock().unwrap().push(self.host.clone());
        }
        lines.concat()
    }

    /// A reply: stand-ins replaced throughout, holding back a tail that could start one.
    fn stream(&mut self, data: &[u8]) -> Vec<u8> {
        let mut buf = std::mem::take(&mut self.held);
        buf.extend_from_slice(data);
        let mut out = Vec::with_capacity(buf.len());
        let mut i = 0;
        'outer: while i < buf.len() {
            for (f, t) in &self.pairs {
                if buf[i..].starts_with(f) {
                    out.extend_from_slice(t);
                    i += f.len();
                    continue 'outer;
                }
            }
            out.push(buf[i]);
            i += 1;
        }
        let keep = self
            .pairs
            .iter()
            .flat_map(|(f, _)| {
                (1..f.len()).filter(|&k| k <= out.len() && f.starts_with(&out[out.len() - k..]))
            })
            .max()
            .unwrap_or(0);
        self.held = out.split_off(out.len() - keep);
        out
    }

    /// The stream is quiet for a moment: a reply's held tail goes out; a request head being
    /// read stays held (sent early, its later lines could pass for a new request's).
    pub fn idle(&mut self) -> Vec<u8> {
        if self.host.is_empty() && self.link.is_none() {
            std::mem::take(&mut self.held)
        } else {
            vec![]
        }
    }

    /// The stream ended: everything held goes out as it is.
    pub fn flush(&mut self) -> Vec<u8> {
        if self.link.is_some() && self.host.is_empty() {
            // a reply: nothing after a dead one; a head cut short is still scanned
            if self.state == State::Dead {
                return vec![];
            }
            let d = std::mem::take(&mut self.pend);
            let mut out = vec![];
            self.emit(&d, true, &mut out);
            return self.scan(true);
        }
        let mut out = std::mem::take(&mut self.held);
        out.append(&mut self.pend);
        out
    }
}

/// The longest request head pacwiz reads before deciding: past it, no key goes in.
const HEAD_MAX: usize = 64 * 1024;

/// A key's spellings a site may echo it in, always in the same order (so a key's and its
/// stand-in's line up): as it is; base64 and URL-safe base64 at each of the 3 byte alignments,
/// only the characters that depend on the key's bytes alone; hex in both cases;
/// percent-escaped; JSON-escaped.
fn spellings(k: &[u8]) -> Vec<Vec<u8>> {
    let mut v = vec![k.to_vec()];
    for url in [false, true] {
        for a in 0..3 {
            let mut d = vec![0u8; a];
            d.extend_from_slice(k);
            let e = b64(&d).into_bytes();
            let (from, to) = ((8 * a).div_ceil(6), 8 * (a + k.len()) / 6);
            v.push(
                e[from..to.max(from)]
                    .iter()
                    .map(|&c| match c {
                        b'+' if url => b'-',
                        b'/' if url => b'_',
                        c => c,
                    })
                    .collect(),
            );
        }
    }
    v.push(
        k.iter()
            .flat_map(|b| format!("{b:02x}").into_bytes())
            .collect(),
    );
    v.push(
        k.iter()
            .flat_map(|b| format!("{b:02X}").into_bytes())
            .collect(),
    );
    v.push(
        k.iter()
            .flat_map(|&b| {
                if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
                    vec![b]
                } else {
                    format!("%{b:02X}").into_bytes()
                }
            })
            .collect(),
    );
    v.push(
        k.iter()
            .flat_map(|&b| match b {
                b'"' => b"\\\"".to_vec(),
                b'\\' => b"\\\\".to_vec(),
                b'\n' => b"\\n".to_vec(),
                b'\r' => b"\\r".to_vec(),
                b'\t' => b"\\t".to_vec(),
                0x08 => b"\\b".to_vec(),
                0x0c => b"\\f".to_vec(),
                b if b < 0x20 => format!("\\u{b:04x}").into_bytes(),
                b => vec![b],
            })
            .collect(),
    );
    v
}

/// A header line's name and value, or None for a line a lenient server may read another way:
/// folded (leading space), no colon, an empty name or one with spaces.
fn field(l: &str) -> Option<(&str, &str)> {
    let (k, v) = l.split_once(':')?;
    (!k.is_empty() && !k.contains([' ', '\t'])).then_some((k, v))
}

/// A Content-Length (radix 10) or chunk size (16): digits only, as parse() also takes a '+'.
fn num(s: &str, radix: u32) -> Option<u64> {
    if s.is_empty() || !s.chars().all(|c| c.is_digit(radix)) {
        return None;
    }
    u64::from_str_radix(s, radix).ok()
}

fn find(h: &[u8], n: &[u8]) -> Option<usize> {
    h.windows(n.len()).position(|w| w == n)
}

/// Does a Host header value (with or without a port) name `host`?
fn same_host(v: &str, host: &str) -> bool {
    let name = if let Some(r) = v.strip_prefix('[') {
        r.split(']').next().unwrap_or("")
    } else {
        v.rsplit_once(':')
            .filter(|(_, p)| p.parse::<u16>().is_ok())
            .map_or(v, |x| x.0)
    };
    let norm = |s: &str| s.trim_end_matches('.').to_ascii_lowercase();
    !name.is_empty() && norm(name) == norm(host)
}

/// The server name in a TLS ClientHello record, if it has one. Only a ClientHello whole inside
/// the first record counts: one split across records (or bytes after it) could be read another
/// way by the server, so it names nothing here and the tunnel is refused.
fn sni(rec: &[u8]) -> Option<String> {
    // record: type 22 (handshake), version, length; handshake: type 1 (ClientHello), length
    if *rec.first()? != 22 {
        return None;
    }
    let len = usize::from(*rec.get(3)?) << 8 | usize::from(*rec.get(4)?);
    let rec = rec.get(..5 + len)?;
    let hs = usize::from(*rec.get(6)?) << 16
        | usize::from(*rec.get(7)?) << 8
        | usize::from(*rec.get(8)?);
    if *rec.get(5)? != 1 || hs + 4 > len {
        return None;
    }
    let rec = &rec[..5 + 4 + hs];
    let u16at = |i: usize| -> Option<usize> {
        Some(usize::from(*rec.get(i)?) << 8 | usize::from(*rec.get(i + 1)?))
    };
    let mut i = 5 + 4 + 2 + 32;
    i += 1 + usize::from(*rec.get(i)?); // session id
    i += 2 + u16at(i)?; // cipher suites
    i += 1 + usize::from(*rec.get(i)?); // compression
    let end = (i + 2 + u16at(i)?).min(rec.len());
    i += 2;
    while i + 4 <= end {
        let (kind, len) = (u16at(i)?, u16at(i + 2)?);
        if kind == 0 {
            // server_name: list length, then type 0 (host_name), length, name
            let n = u16at(i + 7)?;
            if 9 + n > 4 + len {
                return None;
            }
            let name = rec.get(i + 9..i + 9 + n)?;
            return std::str::from_utf8(name).ok().map(str::to_string);
        }
        i += 4 + len;
    }
    None
}

// ---- TLS for the hosts a key goes to ----

struct Ca {
    pem: String,
    issuer: rcgen::Issuer<'static, rcgen::KeyPair>,
}

fn ca() -> Result<&'static Ca, String> {
    static C: OnceLock<Result<Ca, String>> = OnceLock::new();
    C.get_or_init(|| {
        let key = rcgen::KeyPair::generate().map_err(|e| e.to_string())?;
        let mut p =
            rcgen::CertificateParams::new(Vec::<String>::new()).map_err(|e| e.to_string())?;
        p.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Constrained(0));
        p.key_usages = vec![
            rcgen::KeyUsagePurpose::KeyCertSign,
            rcgen::KeyUsagePurpose::CrlSign,
        ];
        p.distinguished_name
            .push(rcgen::DnType::CommonName, "pacwiz run CA");
        let pem = p.self_signed(&key).map_err(|e| e.to_string())?.pem();
        Ok(Ca {
            pem,
            issuer: rcgen::Issuer::new(p, key),
        })
    })
    .as_ref()
    .map_err(Clone::clone)
}

/// The system's CA bundle with this run's CA after it, in a file the sandbox can read: in this
/// run's proxy folder (0700, made new, removed with it by tidy), not under a name in the shared
/// temporary folder that sandboxed code could take first or link elsewhere (CWE-377, CWE-59).
fn ca_bundle(dir: &std::path::Path) -> Option<PathBuf> {
    let sys = [
        "/etc/ssl/certs/ca-certificates.crt",
        "/etc/pki/tls/certs/ca-bundle.crt",
        "/etc/ssl/ca-bundle.pem",
        "/etc/ssl/cert.pem",
    ]
    .iter()
    .find_map(|p| std::fs::read_to_string(p).ok());
    let Some(sys) = sys else {
        eprintln!("  note: no system CA bundle found, so keys in keyhosts are not sent");
        return None;
    };
    let ca = ca().ok()?;
    let p = dir.join("ca.pem");
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&p)
        .ok()?;
    std::io::Write::write_all(&mut f, format!("{sys}\n{}", ca.pem).as_bytes()).ok()?;
    Some(p)
}

// ring, as ureq uses: aws-lc-rs (with post-quantum key exchange) needs cmake and a C toolchain
#[allow(deprecated)]
fn provider() -> Arc<rustls::crypto::CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}

fn mitm(
    c: Box<dyn Conn>,
    up: TcpStream,
    host: &str,
    pairs: &[(Vec<u8>, Vec<u8>)],
    ro: &[bool],
) -> Result<(), String> {
    use rustls::pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer, ServerName};
    let ca = ca()?;
    let key = rcgen::KeyPair::generate().map_err(|e| e.to_string())?;
    // what strict checkers (Python 3.13 and later, OpenSSL's X509_STRICT) require of a site's
    // certificate: the authority key identifier, and that it is for a server
    let leaf = rcgen::CertificateParams::new(vec![host.to_string()])
        .and_then(|mut p| {
            p.use_authority_key_identifier_extension = true;
            p.key_usages = vec![rcgen::KeyUsagePurpose::DigitalSignature];
            p.extended_key_usages = vec![rcgen::ExtendedKeyUsagePurpose::ServerAuth];
            p.signed_by(&key, &ca.issuer)
        })
        .map_err(|e| e.to_string())?;
    let sc = rustls::ServerConfig::builder_with_provider(provider())
        .with_safe_default_protocol_versions()
        .map_err(|e| e.to_string())?
        .with_no_client_auth()
        .with_single_cert(
            vec![leaf.der().clone()],
            PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key.serialize_der())),
        )
        .map_err(|e| e.to_string())?;
    let mut roots = rustls::RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    #[cfg(test)]
    if let Some(r) = TEST_ROOT.lock().unwrap().clone() {
        roots.add(r).map_err(|e| e.to_string())?;
    }
    let mut cc = rustls::ClientConfig::builder_with_provider(provider())
        .with_safe_default_protocol_versions()
        .map_err(|e| e.to_string())?
        .with_root_certificates(roots)
        .with_no_client_auth();
    // HTTP/1.1 on both sides, where the stand-in is plain bytes (HTTP/2 compresses headers)
    cc.alpn_protocols = vec![b"http/1.1".to_vec()];
    let name = ServerName::try_from(host.to_string()).map_err(|e| e.to_string())?;
    let cs = rustls::ServerConnection::new(Arc::new(sc)).map_err(|e| e.to_string())?;
    let ss = rustls::ClientConnection::new(Arc::new(cc), name).map_err(|e| e.to_string())?;
    let tick = Some(Duration::from_millis(30));
    c.wait(tick).map_err(|e| e.to_string())?;
    up.set_read_timeout(tick).map_err(|e| e.to_string())?;
    let mut a = rustls::StreamOwned::new(cs, c);
    let mut b = rustls::StreamOwned::new(ss, up);
    let link = Arc::new(Mutex::new(Link {
        host: host.to_string(),
        ..Link::default()
    }));
    let mut to_server = Swap::guarded(pairs.to_vec(), ro.to_vec(), host);
    to_server.link = Some(link.clone());
    let mut to_code = Swap::reply(pairs, link);
    let mut idle = Instant::now();
    let (mut a_done, mut b_done) = (false, false);
    while !(a_done && b_done) && idle.elapsed() < Duration::from_secs(600) {
        if !a_done {
            match pump(&mut a, &mut b, &mut to_server) {
                Some(true) => idle = Instant::now(),
                Some(false) => {}
                None => {
                    a_done = true;
                    b.conn.send_close_notify();
                    let _ = b.flush();
                }
            }
        }
        if !b_done {
            match pump(&mut b, &mut a, &mut to_code) {
                Some(true) => idle = Instant::now(),
                Some(false) => {}
                None => {
                    b_done = true;
                    a.conn.send_close_notify();
                    let _ = a.flush();
                }
            }
        }
        // a reply that cannot be passed on safely: the connection ends without a TLS close, so
        // the code gets an error rather than a reply cut short that looks whole
        if to_code.dead() {
            break;
        }
    }
    Ok(())
}

/// One read from `from` and its write to `to`. Some(true): bytes moved; Some(false): nothing
/// yet; None: `from` is done.
fn pump(from: &mut dyn Read, to: &mut dyn Write, sw: &mut Swap) -> Option<bool> {
    let mut b = [0u8; 16384];
    match from.read(&mut b) {
        Ok(0) => {
            let _ = to.write_all(&sw.flush());
            None
        }
        Ok(n) => to
            .write_all(&sw.feed(&b[..n]))
            .and_then(|_| to.flush())
            .ok()
            .map(|_| true),
        Err(e)
            if matches!(
                e.kind(),
                io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
            ) =>
        {
            let f = sw.idle();
            if !f.is_empty() {
                to.write_all(&f).and_then(|_| to.flush()).ok()?;
            }
            Some(false)
        }
        Err(_) => None,
    }
}

// ---- the relay inside the Linux sandbox ----

/// `pacwiz __relay SOCK -- PROGRAM ARGS`: inside the sandbox's own network, listen on a
/// loopback port, carry each connection to the proxy's socket, and run PROGRAM with the proxy
/// set to that port. Exits with PROGRAM's status.
#[cfg(unix)]
pub fn relay(args: &[std::ffi::OsString]) -> Result<i32, String> {
    use std::os::unix::net::UnixStream;
    let i = args
        .iter()
        .position(|a| a == "--")
        .ok_or("__relay SOCK -- PROGRAM ...")?;
    let sock = PathBuf::from(args.first().ok_or("no socket")?);
    let prog = args.get(i + 1).ok_or("no program")?;
    let l = TcpListener::bind("127.0.0.1:0").map_err(|e| format!("relay: {e}"))?;
    let port = l.local_addr().map_err(|e| e.to_string())?.port();
    std::thread::spawn(move || {
        for c in l.incoming().flatten() {
            let sock = sock.clone();
            std::thread::spawn(move || {
                if let Ok(u) = UnixStream::connect(&sock) {
                    splice(Box::new(c), Box::new(u), Swap::new(vec![]), vec![]);
                }
            });
        }
    });
    let mut cmd = std::process::Command::new(prog);
    // the relay's port, and the Java agent pacwiz already chose outside (in here its folder may
    // not be visible, nor writable to build one)
    let agent = std::env::var("JAVA_TOOL_OPTIONS").ok().and_then(|j| {
        let at = j.find("-javaagent:")? + "-javaagent:".len();
        let rest = &j[at..];
        let end = rest.find(".jar").map(|e| e + 4)?;
        Some(rest[..end].to_string())
    });
    cmd.args(&args[i + 2..])
        .envs(proxy_vars_with(port, agent.map(PathBuf::from)));
    let st = cmd
        .status()
        .map_err(|e| format!("{}: {e}", prog.to_string_lossy()))?;
    use std::os::unix::process::ExitStatusExt;
    Ok(st.code().unwrap_or_else(|| 128 + st.signal().unwrap_or(1)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_machine_is_refused_in_every_spelling() {
        let ip = |s: &str| s.parse::<IpAddr>().unwrap();
        for bad in [
            "127.0.0.1",
            "127.8.9.10",
            "169.254.169.254",
            "0.0.0.0",
            "255.255.255.255",
            "::1",
            "::",
            "fe80::1",
            "::ffff:127.0.0.1",
            "::ffff:169.254.169.254",
            "::127.0.0.1",
            "64:ff9b::7f00:1",
            "64:ff9b::a9fe:a9fe",
            "fd00:ec2::254",
        ] {
            assert!(local_ip(ip(bad)), "{bad} must be refused");
        }
        for ok in [
            "93.184.215.14",
            "10.0.0.5",
            "2606:4700::6810:84e5",
            "::ffff:93.184.215.14",
            "64:ff9b::5db8:d70e",
            "fd12::1",
        ] {
            assert!(!local_ip(ip(ok)), "{ok} is not this machine");
        }
        assert_eq!(
            host_port("[::ffff:127.0.0.1]:443", 80),
            ("::ffff:127.0.0.1".into(), 443)
        );
    }

    #[test]
    fn the_java_agent_builds_where_a_jdk_is() {
        if !crate::prov::on_path("javac") || !crate::prov::on_path("jar") {
            eprintln!("no JDK here: skipped");
            return;
        }
        let a = java_agent().expect("the agent builds with a JDK");
        assert!(a.is_file() && a.extension().is_some_and(|e| e == "jar"));
        let v = proxy_vars(1234);
        let j = &v.iter().find(|(k, _)| k == "JAVA_TOOL_OPTIONS").unwrap().1;
        assert!(
            j.contains("-Dhttps.proxyPort=1234") && j.contains("-javaagent:"),
            "{j}"
        );
    }

    #[test]
    fn an_allowed_host_is_reachable_on_web_ports_only_unless_named() {
        // a list of its own: the session list is shared by every test in this binary
        let hs = vec!["only-this.test".to_string(), "ported.test:8443".to_string()];
        assert!(allowed_in("only-this.test", &hs));
        assert!(allowed_in("sub.only-this.test", &hs));
        assert!(!allowed_in("never-allowed.test", &hs));
        assert!(
            !allowed_in("notonly-this.test", &hs),
            "a suffix is not a subdomain"
        );
        assert!(port_ok_in("only-this.test", 443, &hs));
        assert!(port_ok_in("only-this.test", 80, &hs));
        assert!(!port_ok_in("only-this.test", 22, &hs));
        assert!(!port_ok_in("only-this.test", 8443, &hs));
        assert!(port_ok_in("ported.test", 8443, &hs));
        // a tunnel: 443, or a host:port named exactly (not 80, not a subdomain's port)
        assert!(tunnel_ok_in("only-this.test", 443, &hs));
        assert!(!tunnel_ok_in("only-this.test", 80, &hs));
        assert!(tunnel_ok_in("ported.test", 8443, &hs));
        assert!(!tunnel_ok_in("sub.ported.test", 8443, &hs));
        assert!(!port_ok_in("ported.test", 8444, &hs));
        assert!(!port_ok_in("never-allowed.test", 8443, &hs));
        assert!(!allowed("never-allowed.pacwiz-test.invalid"));
        assert!(!port_ok("never-allowed.pacwiz-test.invalid", 22));
        assert!(port_ok("never-allowed.pacwiz-test.invalid", 443));
        assert_eq!(entry("h:8443"), ("h", Some(8443)));
        assert_eq!(entry("h:notaport"), ("h:notaport", None));
        // IPv6 addresses in the list: bare is an address, a port only after brackets
        assert_eq!(entry("::1"), ("::1", None));
        assert_eq!(
            entry("2606:4700::6810:84e5"),
            ("2606:4700::6810:84e5", None)
        );
        assert_eq!(entry("[2606:4700::1]:8443"), ("2606:4700::1", Some(8443)));
        assert!(matches("2606:4700::1", "[2606:4700::1]:8443") && matches("::1", "::1"));
        let s = stand_in(40);
        assert!(s.len() == 40 && s.starts_with("pacwiz"), "{s}");
        assert_eq!(stand_in(6), "pacwiz");
    }

    #[test]
    fn the_tcp_port_wants_this_runs_secret() {
        assert_eq!(b64(b""), "");
        assert_eq!(b64(b"f"), "Zg==");
        assert_eq!(b64(b"fo"), "Zm8=");
        assert_eq!(b64(b"foo"), "Zm9v");
        assert_eq!(b64(b"pacwiz:x"), "cGFjd2l6Ong=");
        let good = format!("Basic {}", b64(format!("pacwiz:{}", secret()).as_bytes()));
        assert!(authorized(&format!(
            "CONNECT a:443 HTTP/1.1\r\nProxy-Authorization: {good}\r\n"
        )));
        assert!(authorized(&format!(
            "GET http://a/ HTTP/1.1\r\nproxy-authorization:{good}\r\n"
        )));
        assert!(!authorized("CONNECT a:443 HTTP/1.1\r\nHost: a\r\n"));
        assert!(!authorized(
            "CONNECT a:443 HTTP/1.1\r\nProxy-Authorization: Basic cGFjd2l6Ong=\r\n"
        ));
        // the secret on the request line or in another header does not count
        assert!(!authorized(&format!(
            "{good} HTTP/1.1\r\nX-Other: {good}\r\n"
        )));
        assert!(proxy_vars(9)
            .iter()
            .any(|(k, v)| k == "HTTPS_PROXY" && v.contains(secret())));
        // a connection without it is turned away before anything else happens
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let a = l.local_addr().unwrap();
        std::thread::spawn(move || {
            let (c, _) = l.accept().unwrap();
            serve(Box::new(c), true);
        });
        let mut c = std::net::TcpStream::connect(a).unwrap();
        c.write_all(b"CONNECT pypi.org:443 HTTP/1.1\r\nHost: pypi.org\r\n\r\n")
            .unwrap();
        let mut got = String::new();
        let _ = c.read_to_string(&mut got);
        assert!(
            got.starts_with("HTTP/1.1 407") && got.contains("Proxy-Authenticate: Basic"),
            "the proxy did not answer 407"
        );
    }

    #[test]
    fn keys_go_only_into_requests_that_read() {
        let pair = || vec![(b"pacwiz0123".to_vec(), b"SECRETKEY9".to_vec())];
        let run = |chunks: &[&[u8]], ro: bool| {
            let mut s = Swap::guarded(pair(), vec![ro], "api.example");
            let mut out = vec![];
            for c in chunks {
                out.extend(s.feed(c));
            }
            out.extend(s.flush());
            String::from_utf8(out).unwrap()
        };
        // a read gets the key
        assert!(run(
            &[b"GET /x HTTP/1.1\r\nHost: api.example\r\nAuthorization: pacwiz0123\r\n\r\n"],
            true
        )
        .contains("SECRETKEY9"));
        // a write does not, from its first byte
        let w = run(
            &[b"POST /x HTTP/1.1\r\nHost: api.example\r\nAuthorization: pacwiz0123\r\n\r\nbody"],
            true,
        );
        assert!(!w.contains("SECRETKEY9") && w.contains("pacwiz0123"));
        // a read, then a write on the same connection, the method split across two reads
        let gw = run(
            &[
                b"GET / HTTP/1.1\r\nHost: api.example\r\nA: pacwiz0123\r\n\r\n",
                b"GET /b HTTP/1.1\r\nHost: api.example\r\n\r\nPA",
                b"TCH /c HTTP/1.1\r\nHost: api.example\r\nA: pacwiz0123\r\n\r\n",
            ],
            true,
        );
        assert_eq!(gw.matches("SECRETKEY9").count(), 1, "{gw}");
        // a key allowed to write keeps going in
        assert!(run(
            &[b"DELETE /x HTTP/1.1\r\nHost: api.example\r\nA: pacwiz0123\r\n\r\n"],
            false
        )
        .contains("SECRETKEY9"));
        // the very first method split across two reads is still a write (CWE-863)
        assert!(!run(
            &[
                b"PO",
                b"ST /x HTTP/1.1\r\nHost: api.example\r\nA: pacwiz0123\r\n\r\n"
            ],
            true
        )
        .contains("SECRETKEY9"));
        assert!(!run(
            &[
                b"P",
                b"OS",
                b"T /x HTTP/1.1\r\nHost: api.example\r\nA: pacwiz0123\r\n\r\n"
            ],
            true
        )
        .contains("SECRETKEY9"));
        // a WebSocket upgrade can write once open
        assert!(!run(&[b"GET /ws HTTP/1.1\r\nHost: api.example\r\nUpgrade: websocket\r\nA: pacwiz0123\r\n\r\n"], true).contains("SECRETKEY9"));
        // the key goes only to the host it belongs to, named before it in that request
        assert!(!run(
            &[b"GET /x HTTP/1.1\r\nHost: other.example\r\nA: pacwiz0123\r\n\r\n"],
            false
        )
        .contains("SECRETKEY9"));
        // the whole header block is read first: Host may come after the key's header (Java's order)
        assert!(run(
            &[b"GET /x HTTP/1.1\r\nA: pacwiz0123\r\nHost: api.example\r\n\r\n"],
            false
        )
        .contains("SECRETKEY9"));
        // two Host headers, or none, put no key in
        assert!(!run(
            &[b"GET /x HTTP/1.1\r\nHost: api.example\r\nHost: other.example\r\nA: pacwiz0123\r\n\r\n"],
            false
        )
        .contains("SECRETKEY9"));
        assert!(!run(&[b"GET /x HTTP/1.1\r\nA: pacwiz0123\r\n\r\n"], false).contains("SECRETKEY9"));
        // a head split across many reads is still read whole
        let bits: Vec<&[u8]> = b"GET /x HTTP/1.1\r\nA: pacwiz0123\r\nHost: api.example\r\n\r\n"
            .chunks(3)
            .collect();
        assert!(run(&bits, false).contains("SECRETKEY9"));
        // a body is skipped by its length: a request in it, or a Host line, is not a head
        let body = b"GET / HTTP/1.1\r\nHost: api.example\r\nContent-Length: 60\r\n\r\n\r\nGET / HTTP/1.1\r\nHost: api.example\r\nX: pacwiz0123\r\n\r\n123456789012";
        assert!(
            !run(&[&body[..]], false).contains("SECRETKEY9"),
            "no key in a body"
        );
        let piped = b"GET / HTTP/1.1\r\nHost: api.example\r\nContent-Length: 3\r\n\r\nxyzDELETE /r HTTP/1.1\r\nHost: api.example\r\nA: pacwiz0123\r\n\r\n";
        assert!(
            !run(&[&piped[..]], true).contains("SECRETKEY9"),
            "the DELETE after a body is a write"
        );
        assert!(
            run(&[&piped[..]], false).contains("SECRETKEY9"),
            "and gets a key that may write"
        );
        let chunked = b"POST / HTTP/1.1\r\nHost: api.example\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nabc\r\n0\r\n\r\nGET /n HTTP/1.1\r\nHost: api.example\r\nA: pacwiz0123\r\n\r\n";
        assert!(
            run(&[&chunked[..]], true).contains("SECRETKEY9"),
            "chunked bodies are framed"
        );
        // ambiguous framing ends keys for the connection
        let both = b"POST / HTTP/1.1\r\nHost: api.example\r\nContent-Length: 3\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n\r\nGET / HTTP/1.1\r\nHost: api.example\r\nA: pacwiz0123\r\n\r\n";
        assert!(!run(&[&both[..]], false).contains("SECRETKEY9"));
        // the target names the host the server uses: absolute form gets no key
        assert!(!run(
            &[b"GET https://evil.example/ HTTP/1.1\r\nHost: api.example\r\nA: pacwiz0123\r\n\r\n"],
            false
        )
        .contains("SECRETKEY9"));
        // a bare LF or a method override gets no key
        assert!(!run(&[b"GET / HTTP/1.1\r\nX: a\nHost: evil.example\r\nHost: api.example\r\nA: pacwiz0123\r\n\r\n"], false).contains("SECRETKEY9"));
        assert!(!run(&[b"GET / HTTP/1.1\r\nHost: api.example\r\nX-HTTP-Method-Override: DELETE\r\nA: pacwiz0123\r\n\r\n"], true).contains("SECRETKEY9"));
        // a quiet moment does not send a head half read
        let mut s = Swap::guarded(pair(), vec![false], "api.example");
        let mut out = s.feed(b"GET / HTTP/1.1\r\nHost: evil.example\r\n");
        out.extend(s.idle());
        assert!(out.is_empty(), "held while the head is incomplete");
        out.extend(s.feed(b"X: y\r\nHost: api.example\r\nA: pacwiz0123\r\n\r\n"));
        assert!(
            !String::from_utf8_lossy(&out).contains("SECRETKEY9"),
            "two Host headers: no key"
        );
        assert!(run(
            &[b"GET /x HTTP/1.1\r\nHost: API.Example.:443\r\nA: pacwiz0123\r\n\r\n"],
            false
        )
        .contains("SECRETKEY9"));
        let two = run(&[b"GET /a HTTP/1.1\r\nHost: api.example\r\nA: pacwiz0123\r\n\r\nGET /b HTTP/1.1\r\nHost: other.example\r\nA: pacwiz0123\r\n\r\n"], false);
        assert_eq!(two.matches("SECRETKEY9").count(), 1, "{two}");
        assert!(take_withheld().contains(&"api.example".to_string()));
        let keys = vec![("K".to_string(), "abcdefghijklmnop".to_string())];
        let r = parse_routes("K:write=a.example", &keys);
        assert!(r.len() == 1 && r[0].write && r[0].name == "K");
        assert!(!parse_routes("K=a.example", &keys)[0].write);
    }

    #[test]
    fn a_stream_read_two_ways_ends_keys_for_the_connection() {
        let run = |b: &[u8]| {
            let mut s = Swap::guarded(
                vec![(b"pacwiz0123".to_vec(), b"SECRETKEY9".to_vec())],
                vec![false],
                "api.example",
            );
            let mut out = s.feed(b);
            out.extend(s.flush());
            String::from_utf8(out).unwrap()
        };
        let next = "GET /k HTTP/1.1\r\nHost: api.example\r\nA: pacwiz0123\r\n\r\n";
        assert!(run(next.as_bytes()).contains("SECRETKEY9"));
        for lead in [
            // a bare LF: a lenient server sees a POST whose length swallows the next head
            "GET / HTTP/1.1\r\nHost: api.example\r\nX: a\n\nPOST /x HTTP/1.1\nHost: evil\nContent-Length: 300\r\n\r\n",
            // a chunked trailer with a bare LF
            "POST / HTTP/1.1\r\nHost: api.example\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nabc\r\n0\r\nX: a\n\nGET /s HTTP/1.1\r\nHost: api.example\r\n\r\n",
            "POST / HTTP/1.1\r\nHost: api.example\r\nTransfer-Encoding: chunked\r\n\r\n0\r\nX: a\n\r\n",
            "POST / HTTP/1.1\r\nHost: api.example\r\nTransfer-Encoding: chunked\r\n\r\n0\r\nnot a header\r\n\r\n",
            // a folded line, a line that is no header, a name with a space
            "GET / HTTP/1.1\r\nHost: api.example\r\nX: a\r\n b\r\n\r\n",
            "GET / HTTP/1.1\r\nHost: api.example\r\nno colon\r\n\r\n",
            "GET / HTTP/1.1\r\nHost: api.example\r\nX Y: a\r\n\r\n",
            // lengths and chunk sizes parse() would take
            "POST / HTTP/1.1\r\nHost: api.example\r\nContent-Length: +3\r\n\r\nabc",
            "POST / HTTP/1.1\r\nHost: api.example\r\nContent-Length: 1 2\r\n\r\n",
            "POST / HTTP/1.1\r\nHost: api.example\r\nTransfer-Encoding: chunked\r\n\r\n+3\r\nabc\r\n0\r\n\r\n",
            "POST / HTTP/1.1\r\nHost: api.example\r\nTransfer-Encoding: chunked\r\n\r\n3\n\r\nabc\r\n0\r\n\r\n",
        ] {
            let got = run(format!("{lead}{next}").as_bytes());
            assert!(!got.contains("SECRETKEY9"), "{lead:?}");
        }
        // well-formed framing still carries on to the next head
        let ok = "POST / HTTP/1.1\r\nHost: api.example\r\nContent-Length: 3\r\n\r\nabc";
        assert!(run(format!("{ok}{next}").as_bytes()).contains("SECRETKEY9"));
    }

    #[test]
    fn keys_go_into_values_only() {
        let run = |b: &[u8]| {
            let mut s = Swap::guarded(
                vec![(b"pacwiz0123".to_vec(), b"SECRETKEY9".to_vec())],
                vec![false],
                "api.example",
            );
            let mut out = s.feed(b);
            out.extend(s.flush());
            String::from_utf8(out).unwrap()
        };
        let o = run(b"PUT /items/pacwiz0123?key=pacwiz0123&x=1 HTTP/1.1\r\nHost: api.example\r\nAuthorization: Bearer pacwiz0123\r\nAccept-Encoding: gzip, br\r\nTE: gzip\r\n\r\n");
        assert!(
            o.starts_with("PUT /items/pacwiz0123?key=SECRETKEY9&x=1 HTTP/1.1\r\n"),
            "the path keeps its stand-in: {o}"
        );
        assert!(
            o.contains("\r\nAuthorization: Bearer SECRETKEY9\r\n"),
            "{o}"
        );
        assert!(
            !o.contains("gzip") && o.ends_with("\r\nAccept-Encoding: identity\r\n\r\n"),
            "a request with a key asks for an uncompressed reply: {o}"
        );
        // a header name, a bare query word: no key, and the encoding is left alone
        let o = run(b"GET /?pacwiz0123 HTTP/1.1\r\nHost: api.example\r\npacwiz0123: x\r\nAccept-Encoding: gzip\r\n\r\n");
        assert!(
            !o.contains("SECRETKEY9") && o.contains("Accept-Encoding: gzip\r\n"),
            "{o}"
        );
    }

    #[test]
    fn names_cover_their_subdomains_only() {
        assert!(matches("cran.r-project.org", "r-project.org"));
        assert!(matches("R-Project.org", "*.r-project.org"));
        assert!(!matches("evilr-project.org", "r-project.org"));
        assert!(!matches("r-project.org.evil.com", "r-project.org"));
        assert!(!matches("x.org", ""));
        assert!(matches("a.example.org", "example.org:8443"));
        assert_eq!(entry("example.org:8443"), ("example.org", Some(8443)));
        assert_eq!(entry("example.org"), ("example.org", None));
    }

    #[test]
    fn routes_need_a_stored_long_key() {
        let keys = vec![
            ("A".to_string(), "abcdefghijklmnop".to_string()),
            ("B".to_string(), "short".to_string()),
        ];
        let r = parse_routes("A=api.x.org, y.org; B=z.org; C=q.org", &keys);
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].hosts, vec!["api.x.org", "y.org"]);
        assert_eq!(r[0].stand.len(), 16);
        assert!(r[0].stand.starts_with("pacwiz") && r[0].stand != r[0].key);
    }

    #[test]
    fn swap_replaces_across_reads_and_keeps_lengths() {
        let pairs = vec![(b"pacwiz0123".to_vec(), b"SECRETKEY9".to_vec())];
        let mut s = Swap::new(pairs);
        let mut out = s.feed(b"GET /?k=pac");
        assert_eq!(out, b"GET /?k=", "a possible start is held back");
        out.extend(s.feed(b"wiz0123&x=1 HTTP/1.1\r\n\r\n"));
        out.extend(s.flush());
        assert_eq!(out, b"GET /?k=SECRETKEY9&x=1 HTTP/1.1\r\n\r\n");
        let mut s = Swap::new(vec![(b"pacwiz0123".to_vec(), b"SECRETKEY9".to_vec())]);
        let mut o = s.feed(b"no stand-in here, ends with pa");
        o.extend(s.flush());
        assert_eq!(
            o, b"no stand-in here, ends with pa",
            "held bytes come back unchanged"
        );
    }

    /// The reply side of a keyed connection whose requests were `methods`, a key having gone out.
    fn keyed_reply(methods: &[&str]) -> Swap {
        let link = Arc::new(Mutex::new(Link {
            host: "api.example".to_string(),
            methods: methods.iter().map(|m| m.to_string()).collect(),
            keyed: true,
            lost: false,
        }));
        Swap::reply(
            &[(b"pacwiz0123456789".to_vec(), b"REALKEY>?abcdefg".to_vec())],
            link,
        )
    }

    /// `echo REALKEY>?abcdefg`, gzip-compressed
    const GZ: [u8; 41] = [
        31, 139, 8, 0, 0, 0, 0, 0, 2, 255, 75, 77, 206, 200, 87, 8, 114, 117, 244, 241, 118, 141,
        180, 179, 79, 76, 74, 78, 73, 77, 75, 7, 0, 149, 188, 42, 138, 21, 0, 0, 0,
    ];

    #[test]
    fn a_key_echoed_in_a_reply_never_reaches_the_code() {
        let key = "REALKEY>?abcdefg";
        // plainly, in two reads with the line quiet between them
        let mut s = keyed_reply(&["GET"]);
        let mut out = s.feed(b"HTTP/1.1 200 OK\r\nContent-Length: 21\r\n\r\necho REALK");
        assert_eq!(out, b"HTTP/1.1 200 OK\r\nContent-Length: 21\r\n\r\necho ");
        assert!(s.idle().is_empty(), "a quiet line releases nothing");
        out.extend(s.feed(b"EY>?abcdefg"));
        assert_eq!(
            out,
            b"HTTP/1.1 200 OK\r\nContent-Length: 21\r\n\r\necho pacwiz0123456789"
        );
        // split by a chunked reply's framing
        let mut s = keyed_reply(&["GET"]);
        let out = s.feed(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n6\r\necho R\r\nf\r\nEALKEY>?abcdefg\r\n0\r\n\r\n");
        assert_eq!(
            out,
            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n6\r\necho p\r\nf\r\nacwiz0123456789\r\n0\r\n\r\n"
        );
        // base64 (standard and URL-safe, each alignment) and hex in both cases
        let body = "a=UkVBTEtFWT4/YWJjZGVmZw== b=eFJFQUxLRVk+P2FiY2RlZmc= c=eHlSRUFMS0VZPj9hYmNkZWZn u=UkVBTEtFWT4_YWJjZGVmZw h=5245414c4b45593e3f61626364656667 H=5245414C4B45593E3F61626364656667";
        let r = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        let mut s = keyed_reply(&["GET"]);
        let out = String::from_utf8(s.feed(r.as_bytes())).unwrap();
        assert_eq!(out.len(), r.len());
        for k in [
            "UkVBTEtFWT4/YWJjZGVmZ",
            "UkVBTEtFWT4_YWJjZGVmZ",
            "JFQUxLRVk+P2FiY2RlZm",
            "SRUFMS0VZPj9hYmNkZWZn",
            "5245414c4b45593e3f61626364656667",
            "5245414C4B45593E3F61626364656667",
            key,
        ] {
            assert!(!out.contains(k), "{k} in {out}");
        }
        for st in [
            "cGFjd2l6MDEyMzQ1Njc4O",
            "BhY3dpejAxMjM0NTY3OD",
            "wYWN3aXowMTIzNDU2Nzg5",
            "70616377697a30313233343536373839",
            "70616377697A30313233343536373839",
        ] {
            assert!(out.contains(st), "{st} not in {out}");
        }
        // compressed although identity was asked for: nothing goes on, the connection ends
        let mut s = keyed_reply(&["GET"]);
        let mut r =
            b"HTTP/1.1 200 OK\r\nContent-Encoding: gzip\r\nContent-Length: 41\r\n\r\n".to_vec();
        r.extend_from_slice(&GZ);
        assert!(s.feed(&r).is_empty() && s.dead() && s.flush().is_empty());
        assert!(PACKED.lock().unwrap().iter().any(|b| b == "api.example"));
    }

    #[test]
    fn replies_without_a_key_pass_byte_for_byte() {
        let r: &[u8] = b"HTTP/1.1 100 Continue\r\n\r\n\
            HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\n\
            HTTP/1.1 204 No Content\r\nContent-Length: 7\r\n\r\n\
            HTTP/1.1 200 OK\r\nContent-Length: 9\r\n\r\nends REAL\
            HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n4\r\nREAL\r\n3\r\nKEY\r\n0\r\nX-T: 1\r\n\r\n\
            HTTP/1.0 200 OK\r\n\r\nto the end REALKEY";
        // HEAD's and 204's replies have no body whatever their lengths say
        let mut s = keyed_reply(&["HEAD", "POST", "GET", "GET", "GET"]);
        let mut out = vec![];
        for piece in r.chunks(5) {
            out.extend(s.feed(piece));
            out.extend(s.idle());
        }
        assert_eq!(
            out,
            &r[..r.len() - 7],
            "a key's possible start waits for the end"
        );
        out.extend(s.flush());
        assert_eq!(out, r);
        assert!(!s.dead());
        // compressed, on a connection no key went over
        let mut s = keyed_reply(&["GET"]);
        s.link.as_ref().unwrap().lock().unwrap().keyed = false;
        let mut r =
            b"HTTP/1.1 200 OK\r\nContent-Encoding: gzip\r\nContent-Length: 41\r\n\r\n".to_vec();
        r.extend_from_slice(&GZ);
        assert_eq!(s.feed(&r), r);
        // framing that can be read two ways, or a reply to requests that could not be read
        let mut s = keyed_reply(&["GET"]);
        let r = b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nTransfer-Encoding: chunked\r\n\r\nhello";
        assert!(s.feed(r).is_empty() && s.dead());
        let mut s = keyed_reply(&[]);
        s.link.as_ref().unwrap().lock().unwrap().lost = true;
        assert!(
            s.feed(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n")
                .is_empty()
                && s.dead()
        );
        // the request side tells the reply side each method, and that a key went out
        let link = Arc::new(Mutex::new(Link::default()));
        let mut up = Swap::guarded(
            vec![(b"pacwiz0123456789".to_vec(), b"REALKEY>?abcdefg".to_vec())],
            vec![false],
            "api.example",
        );
        up.link = Some(link.clone());
        up.feed(b"HEAD /?k=pacwiz0123456789 HTTP/1.1\r\nHost: api.example\r\n\r\n");
        let l = link.lock().unwrap();
        assert!(l.keyed && l.methods == ["HEAD"]);
    }

    #[test]
    fn host_ports_parse() {
        assert_eq!(
            host_port("cran.r-project.org:443", 1),
            ("cran.r-project.org".into(), 443)
        );
        assert_eq!(host_port("x.org", 80), ("x.org".into(), 80));
        assert_eq!(host_port("[::1]:8080", 80), ("::1".into(), 8080));
    }

    // ---- the proxy end to end, with the upstream a server in this test (TEST_UP) ----

    /// The tests that set TEST_UP or TEST_ROOT, one at a time.
    static E2E: Mutex<()> = Mutex::new(());

    fn auth() -> String {
        format!(
            "Proxy-Authorization: Basic {}\r\n",
            b64(format!("pacwiz:{}", secret()).as_bytes())
        )
    }

    /// A proxy connection: serve() on one end of a fresh TCP connection, the other end returned.
    fn through_proxy() -> (TcpStream, std::thread::JoinHandle<()>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let a = l.local_addr().unwrap();
        let t = std::thread::spawn(move || {
            let (c, _) = l.accept().unwrap();
            serve(Box::new(c), true);
        });
        let c = TcpStream::connect(a).unwrap();
        c.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
        (c, t)
    }

    fn upstream(f: impl FnOnce(TcpStream) + Send + 'static) -> std::net::SocketAddr {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let a = l.local_addr().unwrap();
        std::thread::spawn(move || {
            if let Ok((c, _)) = l.accept() {
                c.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
                f(c);
            }
        });
        a
    }

    fn answer(c: &mut TcpStream) -> String {
        let mut got = String::new();
        let _ = c.read_to_string(&mut got);
        got
    }

    #[test]
    fn an_allowed_connect_is_carried_both_ways() {
        let _g = E2E.lock().unwrap_or_else(|e| e.into_inner());
        TEST_HOSTS.lock().unwrap().push("echo.example".into());
        *TEST_UP.lock().unwrap() = Some(upstream(|mut c| {
            let mut b = [0u8; 64];
            while let Ok(n) = c.read(&mut b) {
                if n == 0 || c.write_all(&b[..n]).is_err() {
                    break;
                }
            }
        }));
        let (mut c, t) = through_proxy();
        let hi = hello("echo.example");
        let mut req = format!("CONNECT echo.example:443 HTTP/1.1\r\n{}\r\n", auth()).into_bytes();
        req.extend_from_slice(&hi);
        c.write_all(&req).unwrap();
        let mut got = vec![0u8; 39 + hi.len()];
        c.read_exact(&mut got).unwrap();
        assert_eq!(
            &got[..39],
            &b"HTTP/1.1 200 Connection established\r\n\r\n"[..]
        );
        assert_eq!(
            &got[39..],
            &hi[..],
            "the ClientHello sent with the CONNECT goes on"
        );
        c.write_all(b"more").unwrap();
        let mut b = [0u8; 4];
        c.read_exact(&mut b).unwrap();
        assert_eq!(&b, b"more");
        c.shutdown(Shutdown::Write).unwrap();
        assert_eq!(answer(&mut c), "", "the end of one side ends the other");
        t.join().unwrap();
        *TEST_UP.lock().unwrap() = None;
    }

    /// A minimal TLS ClientHello naming `name`.
    fn hello(name: &str) -> Vec<u8> {
        let n = name.len();
        let mut ext = vec![0, 0];
        ext.extend_from_slice(&((n + 5) as u16).to_be_bytes());
        ext.extend_from_slice(&((n + 3) as u16).to_be_bytes());
        ext.push(0);
        ext.extend_from_slice(&(n as u16).to_be_bytes());
        ext.extend_from_slice(name.as_bytes());
        let mut body = vec![3, 3];
        body.extend_from_slice(&[0u8; 32]);
        body.extend_from_slice(&[0, 0, 2, 0x13, 0x01, 1, 0]);
        body.extend_from_slice(&(ext.len() as u16).to_be_bytes());
        body.extend_from_slice(&ext);
        let mut hs = vec![1, 0];
        hs.extend_from_slice(&(body.len() as u16).to_be_bytes());
        hs.extend_from_slice(&body);
        let mut rec = vec![22, 3, 1];
        rec.extend_from_slice(&(hs.len() as u16).to_be_bytes());
        rec.extend_from_slice(&hs);
        rec
    }

    /// `hello(name)` with its handshake split over two records.
    fn split_hello(name: &str) -> Vec<u8> {
        let h = hello(name);
        let hs = &h[5..];
        let mut two = vec![22, 3, 1, 0, 10];
        two.extend_from_slice(&hs[..10]);
        two.extend_from_slice(&[22, 3, 1]);
        two.extend_from_slice(&((hs.len() - 10) as u16).to_be_bytes());
        two.extend_from_slice(&hs[10..]);
        two
    }

    #[test]
    fn a_client_hello_is_read_from_its_one_record() {
        assert_eq!(sni(&hello("a.example")).as_deref(), Some("a.example"));
        assert_eq!(
            sni(&split_hello("a.example")),
            None,
            "split over two records"
        );
        // a record shorter than the ClientHello in it, the rest after: not read past the record
        let mut short = hello("a.example");
        let n = short.len() - 5 - 4;
        short[3..5].copy_from_slice(&(n as u16).to_be_bytes());
        assert_eq!(sni(&short), None);
        // not a ClientHello
        let mut other = hello("a.example");
        other[5] = 2;
        assert_eq!(sni(&other), None);
    }

    #[test]
    fn a_tunnel_must_name_the_allowed_site() {
        assert_eq!(sni(&hello("a.example")).as_deref(), Some("a.example"));
        assert_eq!(sni(b"GET / HTTP/1.1\r\n"), None);
        assert_eq!(sni(&hello("a.example")[..20]), None, "cut short");
        assert!(same_host("A.Example.:443", "a.example") && same_host("[::1]:8", "::1"));
        assert!(!same_host("b.example", "a.example") && !same_host("", "a.example"));
        let _g = E2E.lock().unwrap_or_else(|e| e.into_inner());
        TEST_HOSTS.lock().unwrap().push("front.example".into());
        for first in [
            hello("hidden.example"),
            split_hello("front.example"),
            b"not tls at all, just bytes\r\n".to_vec(),
        ] {
            *TEST_UP.lock().unwrap() = Some(upstream(|mut c| {
                let mut b = [0u8; 64];
                let _ = c.read(&mut b);
            }));
            let (mut c, t) = through_proxy();
            let mut req =
                format!("CONNECT front.example:443 HTTP/1.1\r\n{}\r\n", auth()).into_bytes();
            req.extend_from_slice(&first);
            c.write_all(&req).unwrap();
            let got = answer(&mut c);
            assert_eq!(
                got, "HTTP/1.1 200 Connection established\r\n\r\n",
                "nothing came back through"
            );
            t.join().unwrap();
        }
        // (what was blocked is a list other tests take from too: the closed tunnel is the check)
        *TEST_UP.lock().unwrap() = None;
    }

    #[test]
    fn private_networks_are_not_on_the_way() {
        let ip = |s: &str| s.parse::<IpAddr>().unwrap();
        for p in [
            "10.1.2.3",
            "172.16.0.1",
            "192.168.1.1",
            "100.64.0.1",
            "100.100.100.200",
            "198.18.0.1",
            "224.0.0.1",
            "0.1.2.3",
            "fd12::1",
            "fc00::1",
            "ff02::1",
            "::ffff:192.168.0.1",
        ] {
            assert!(private_ip(ip(p)), "{p}");
        }
        for p in [
            "93.184.215.14",
            "8.8.8.8",
            "100.128.0.1",
            "172.32.0.1",
            "2606:4700::6810:84e5",
        ] {
            assert!(!private_ip(ip(p)), "{p}");
        }
    }

    #[test]
    fn plain_http_goes_on_in_origin_form_without_the_proxy_password() {
        let _g = E2E.lock().unwrap_or_else(|e| e.into_inner());
        TEST_HOSTS.lock().unwrap().push("web.example".into());
        for (target, path) in [
            ("http://web.example/p?q=1", "/p?q=1"),
            ("http://web.example", "/"),
        ] {
            let (tx, rx) = std::sync::mpsc::channel();
            *TEST_UP.lock().unwrap() = Some(upstream(move |mut c| {
                let (h, _) = head(&mut c).unwrap();
                tx.send(h).unwrap();
                c.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok")
                    .unwrap();
            }));
            let (mut c, t) = through_proxy();
            c.write_all(
                format!(
                    "GET {target} HTTP/1.1\r\nHost: other.example\r\nConnection: keep-alive\r\n{}\r\n",
                    auth()
                )
                .as_bytes(),
            )
            .unwrap();
            assert!(answer(&mut c).ends_with("\r\n\r\nok"));
            // the code is done too: the proxy's other direction ends
            c.shutdown(Shutdown::Write).unwrap();
            let h = rx.recv_timeout(Duration::from_secs(20)).unwrap();
            assert_eq!(
                h,
                format!("GET {path} HTTP/1.1\r\nHost: web.example\r\nConnection: close\r\n\r\n"),
                "the Host is the allowed site's, and the connection carries one request"
            );
            t.join().unwrap();
        }
        *TEST_UP.lock().unwrap() = None;
    }

    #[test]
    fn refusals_say_why() {
        let _g = E2E.lock().unwrap_or_else(|e| e.into_inner());
        TEST_HOSTS.lock().unwrap().push("ok.example".into());
        let ask = |req: String| {
            let (mut c, t) = through_proxy();
            c.write_all(req.as_bytes()).unwrap();
            let a = answer(&mut c);
            t.join().unwrap();
            a
        };
        let _ = take_blocked();
        let a = ask(format!("CONNECT no.example:443 HTTP/1.1\r\n{}\r\n", auth()));
        assert!(a.starts_with("HTTP/1.1 403") && a.contains("not on the list"));
        let a = ask(format!(
            "CONNECT ok.example:8080 HTTP/1.1\r\n{}\r\n",
            auth()
        ));
        assert!(a.starts_with("HTTP/1.1 403") && a.contains("ports 443 and 80"));
        let b = take_blocked();
        assert!(
            b.contains(&"no.example".to_string()) && b.contains(&"ok.example:8080".to_string()),
            "{b:?}"
        );
        assert!(take_blocked().is_empty(), "taken once");
        assert!(ask(format!("GET / HTTP/1.1\r\n{}\r\n", auth())).starts_with("HTTP/1.1 400"));
        // a raw tunnel on port 80 has no name to check and no Host to set
        let a = ask(format!("CONNECT ok.example:80 HTTP/1.1\r\n{}\r\n", auth()));
        assert!(
            a.starts_with("HTTP/1.1 403") && a.contains("port 443 only"),
            "a tunnel on port 80 is refused"
        );
        // an upstream that is not there
        // port 0: nothing can listen there, so the connection fails at once on every system
        // (a port freed by a closed listener can be handed to another test's listener)
        *TEST_UP.lock().unwrap() = Some("127.0.0.1:0".parse().unwrap());
        let a = ask(format!("CONNECT ok.example:443 HTTP/1.1\r\n{}\r\n", auth()));
        assert!(
            a.starts_with("HTTP/1.1 502") && a.contains("cannot reach ok.example"),
            "an unreachable site gets a 502 that names it"
        );
        *TEST_UP.lock().unwrap() = None;
        // the socket needs no password (it sits in a folder only this user can enter)
        #[cfg(unix)]
        {
            let (mut a, b) = std::os::unix::net::UnixStream::pair().unwrap();
            let t = std::thread::spawn(move || serve(Box::new(b), false));
            a.write_all(b"CONNECT no.example:443 HTTP/1.1\r\n\r\n")
                .unwrap();
            let mut got = String::new();
            let _ = a.read_to_string(&mut got);
            assert!(got.starts_with("HTTP/1.1 403"), "{got:?}");
            t.join().unwrap();
        }
    }

    #[test]
    fn this_machine_is_never_an_upstream() {
        let _g = E2E.lock().unwrap_or_else(|e| e.into_inner());
        // a test that failed while holding the lock may have left a test upstream behind
        *TEST_UP.lock().unwrap() = None;
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let e = connect("127.0.0.1", l.local_addr().unwrap().port()).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::PermissionDenied);
        assert!(connect("localhost", l.local_addr().unwrap().port()).is_err());
    }

    #[test]
    fn a_key_goes_in_over_tls_and_comes_back_out_as_the_stand_in() {
        let (stand, key) = ("pacwiz0123456789", "REALKEY-abcdefgh");
        let body = format!("echo {key}");
        let r = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let (seen, got, _) = tls_echo(stand, key, r.into_bytes());
        let got = String::from_utf8_lossy(&got);
        assert!(
            seen.contains(&format!("Bearer {key}")) && !seen.contains(stand),
            "the site gets the key: {seen:?}"
        );
        assert!(
            got.ends_with(&format!("echo {stand}")) && !got.contains(key),
            "the code sees the stand-in: {got:?}"
        );
    }

    #[test]
    fn a_compressed_reply_after_a_key_is_cut_off() {
        let (stand, key) = ("pacwiz0123456789", "REALKEY>?abcdefg");
        let mut r =
            b"HTTP/1.1 200 OK\r\nContent-Encoding: gzip\r\nContent-Length: 41\r\n\r\n".to_vec();
        r.extend_from_slice(&GZ);
        let (seen, got, failed) = tls_echo(stand, key, r);
        assert!(seen.contains(&format!("Bearer {key}")));
        assert!(got.is_empty() && failed, "the code gets an error: {got:?}");
    }

    /// One request carrying `stand` through mitm() to a TLS site that answers `reply`: what the
    /// site saw, what the code read, and whether its read ended in an error.
    fn tls_echo(stand: &str, key: &str, reply: Vec<u8>) -> (String, Vec<u8>, bool) {
        use rustls::pki_types::pem::PemObject;
        use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName};
        let _g = E2E.lock().unwrap_or_else(|e| e.into_inner());
        // a site with a certificate from a CA of this test, which the proxy is told to trust
        let ca_key = rcgen::KeyPair::generate().unwrap();
        let mut cp = rcgen::CertificateParams::new(Vec::<String>::new()).unwrap();
        cp.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);
        let ca_cert = cp.self_signed(&ca_key).unwrap();
        let issuer = rcgen::Issuer::new(cp, ca_key);
        let site_key = rcgen::KeyPair::generate().unwrap();
        let site = rcgen::CertificateParams::new(vec!["tls.example".to_string()])
            .unwrap()
            .signed_by(&site_key, &issuer)
            .unwrap();
        *TEST_ROOT.lock().unwrap() = Some(ca_cert.der().clone());
        let sc = rustls::ServerConfig::builder_with_provider(provider())
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(
                vec![site.der().clone()],
                PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(site_key.serialize_der())),
            )
            .unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let up = upstream(move |c| {
            let mut s =
                rustls::StreamOwned::new(rustls::ServerConnection::new(Arc::new(sc)).unwrap(), c);
            let mut buf = vec![];
            let mut b = [0u8; 1024];
            while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                match s.read(&mut b) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => buf.extend_from_slice(&b[..n]),
                }
            }
            tx.send(String::from_utf8_lossy(&buf).into_owned()).unwrap();
            let _ = s.write_all(&reply);
            s.conn.send_close_notify();
            let _ = s.flush();
        });
        // the proxy's side: mitm() between the code and the site
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let pa = l.local_addr().unwrap();
        let pairs = vec![(stand.as_bytes().to_vec(), key.as_bytes().to_vec())];
        let t = std::thread::spawn(move || {
            let (c, _) = l.accept().unwrap();
            let u = TcpStream::connect(up).unwrap();
            mitm(Box::new(c), u, "tls.example", &pairs, &[false])
        });
        // the code: trusts this run's CA, as the sandbox's CA bundle makes it
        let mut roots = rustls::RootCertStore::empty();
        roots
            .add(CertificateDer::from_pem_slice(ca().unwrap().pem.as_bytes()).unwrap())
            .unwrap();
        let cc = rustls::ClientConfig::builder_with_provider(provider())
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_root_certificates(roots)
            .with_no_client_auth();
        let tcp = TcpStream::connect(pa).unwrap();
        tcp.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
        let name = ServerName::try_from("tls.example").unwrap();
        let mut c = rustls::StreamOwned::new(
            rustls::ClientConnection::new(Arc::new(cc), name).unwrap(),
            tcp,
        );
        write!(c, "GET / HTTP/1.1\r\nHost: tls.example\r\nAuthorization: Bearer {stand}\r\nConnection: close\r\n\r\n").unwrap();
        c.flush().unwrap();
        let mut got = vec![];
        let failed = c.read_to_end(&mut got).is_err();
        let seen = rx.recv_timeout(Duration::from_secs(20)).unwrap();
        c.conn.send_close_notify();
        let _ = c.flush();
        drop(c);
        assert!(t.join().unwrap().is_ok());
        *TEST_ROOT.lock().unwrap() = None;
        (seen, got, failed)
    }

    struct Script(Vec<io::Result<Vec<u8>>>);
    impl Read for Script {
        fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
            match self.0.pop() {
                None => Ok(0),
                Some(Ok(d)) => {
                    b[..d.len()].copy_from_slice(&d);
                    Ok(d.len())
                }
                Some(Err(e)) => Err(e),
            }
        }
    }

    #[test]
    fn pump_moves_holds_and_ends() {
        let pairs = || vec![(b"pacwiz0123".to_vec(), b"SECRETKEY9".to_vec())];
        let wait = || io::Error::from(io::ErrorKind::WouldBlock);
        // read in reverse: "x pac", then nothing yet, then the rest, then the end
        let mut from = Script(vec![
            Ok(b"wiz0123!".to_vec()),
            Err(wait()),
            Ok(b"x pac".to_vec()),
        ]);
        let (mut to, mut sw) = (Vec::new(), Swap::new(pairs()));
        assert_eq!(pump(&mut from, &mut to, &mut sw), Some(true));
        assert_eq!(to, b"x ", "a possible stand-in is held");
        assert_eq!(pump(&mut from, &mut to, &mut sw), Some(false));
        assert_eq!(to, b"x pac", "nothing more came: what was held goes out");
        assert_eq!(pump(&mut from, &mut to, &mut sw), Some(true));
        assert_eq!(pump(&mut from, &mut to, &mut sw), None);
        assert_eq!(to, b"x pacwiz0123!");
        let mut broken = Script(vec![Err(io::Error::from(io::ErrorKind::ConnectionReset))]);
        assert_eq!(
            pump(&mut broken, &mut Vec::new(), &mut Swap::new(vec![])),
            None
        );
        let mut ends = Script(vec![]);
        let mut sw = Swap::new(pairs());
        let mut to = sw.feed(b"... pacwi");
        assert_eq!(pump(&mut ends, &mut to, &mut sw), None);
        assert_eq!(to, b"... pacwi", "held bytes go out at the end");
    }

    #[test]
    fn a_request_head_is_read_to_its_blank_line() {
        #[cfg(unix)]
        {
            use std::os::unix::net::UnixStream;
            let (mut a, b) = UnixStream::pair().unwrap();
            a.write_all(b"GET / HTTP/1.1\r\nA: b\r\n\r\nbody").unwrap();
            let mut b: Box<dyn Conn> = Box::new(b);
            let (h, rest) = head(&mut *b).unwrap();
            assert_eq!(
                (h.as_str(), rest.as_slice()),
                ("GET / HTTP/1.1\r\nA: b\r\n\r\n", &b"body"[..])
            );
            drop(a);
            let (mut a, b) = UnixStream::pair().unwrap();
            a.write_all(b"GET / HTTP/1.1\r\n").unwrap();
            drop(a);
            let mut b: Box<dyn Conn> = Box::new(b);
            assert_eq!(
                head(&mut *b).unwrap_err().kind(),
                io::ErrorKind::UnexpectedEof
            );
            let (mut a, b) = UnixStream::pair().unwrap();
            let t = std::thread::spawn(move || {
                let _ = a.write_all(&vec![b'x'; 70 * 1024]);
            });
            let mut b: Box<dyn Conn> = Box::new(b);
            assert_eq!(
                head(&mut *b).unwrap_err().kind(),
                io::ErrorKind::InvalidData,
                "no head runs past 64 KiB"
            );
            drop(b);
            let _ = t.join();
        }
    }

    #[test]
    fn a_password_of_the_right_length_must_match_in_every_byte() {
        let good = b64(format!("pacwiz:{}", secret()).as_bytes());
        let mut bad = good.clone().into_bytes();
        let last = bad.len() - 2;
        bad[last] = if bad[last] == b'A' { b'B' } else { b'A' };
        let bad = String::from_utf8(bad).unwrap();
        assert!(authorized(&format!(
            "CONNECT a:443 HTTP/1.1\r\nProxy-Authorization: Basic {good}\r\n"
        )));
        assert!(!authorized(&format!(
            "CONNECT a:443 HTTP/1.1\r\nProxy-Authorization: Basic {bad}\r\n"
        )));
        assert_eq!(secret(), secret(), "one secret per run");
        assert_eq!(secret().len(), 36);
        let (h1, h2) = (hex(4), hex(4));
        assert!(h1.len() == 8 && h1.chars().all(|c| c.is_ascii_hexdigit()) && h1 != h2);
        assert_eq!(stand_in(3), "pac");
        assert_eq!(stand_in(6), "pacwiz");
        let s = stand_in(7);
        assert!(s.len() == 7 && s.starts_with("pacwiz"));
    }

    #[test]
    fn hosts_allowed_in_a_session_are_reached_and_the_environment_points_at_the_proxy() {
        let mut list = vec![];
        allow_in(&mut list, "*.Session.Example.");
        assert_eq!(list, ["session.example"]);
        assert!(allowed_in("api.session.example", &list) && !allowed_in("example", &list));
        if !cfg!(windows) {
            assert!(!win_loopback());
        }
        let e = env(5);
        assert!(e.iter().any(|(k, v)| k == "NODE_USE_ENV_PROXY" && v == "1"));
        assert!(e
            .iter()
            .any(|(k, v)| k == "HTTPS_PROXY" && v.ends_with("@127.0.0.1:5")));
        let d = crate::sys::private_temp_dir("pacwiz-test-ca").unwrap();
        if let Some(p) = ca_bundle(&d) {
            assert!(p.starts_with(&d), "in the proxy's own folder");
            let t = std::fs::read_to_string(&p).unwrap();
            assert!(
                t.trim_end().ends_with(ca().unwrap().pem.trim_end()),
                "the run's CA after the system's"
            );
            assert!(ca_bundle(&d).is_none(), "made new, never written through");
        }
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(
            host_port("::1", 80),
            ("::1".into(), 80),
            "an IPv6 address without brackets has no port"
        );
        assert_eq!(host_port("a:b", 80), ("a:b".into(), 80));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn old_proxy_folders_of_ended_runs_are_removed() {
        let t = std::env::temp_dir().join(format!("pacwiz-tidy-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        std::fs::create_dir_all(&t).unwrap();
        let mine = format!("pacwiz-proxy-{}-aa", std::process::id());
        for d in [
            "pacwiz-proxy-999999999-aa",
            mine.as_str(),
            "pacwiz-proxy-x",
            "other",
        ] {
            std::fs::create_dir(t.join(d)).unwrap();
        }
        std::fs::write(t.join("pacwiz-proxy-999999998-f"), "").unwrap();
        tidy(&t);
        let left: std::collections::BTreeSet<String> = std::fs::read_dir(&t)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            left,
            [mine.clone(), "other".into(), "pacwiz-proxy-x".into()]
                .into_iter()
                .collect()
        );
        let _ = std::fs::remove_dir_all(&t);
    }

    #[cfg(unix)]
    #[test]
    fn the_relay_carries_connections_and_gives_the_programs_status() {
        use std::os::unix::net::UnixListener;
        let d = std::env::temp_dir().join(format!("pacwiz-relay-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let sock = d.join("s");
        let l = UnixListener::bind(&sock).unwrap();
        std::thread::spawn(move || {
            for mut c in l.incoming().flatten() {
                let mut b = [0u8; 2];
                if c.read_exact(&mut b).is_ok() {
                    let _ = c.write_all(&b);
                }
            }
        });
        let os = |v: &[&str]| v.iter().map(std::ffi::OsString::from).collect::<Vec<_>>();
        let s = sock.to_string_lossy().to_string();
        assert_eq!(relay(&os(&[&s, "--", "sh", "-c", "exit 3"])).unwrap(), 3);
        assert_eq!(
            relay(&os(&[&s, "--", "sh", "-c", "kill -9 $$"])).unwrap(),
            137
        );
        assert!(relay(&os(&[&s, "sh"])).is_err());
        if crate::prov::on_path("python3") {
            // the program reaches the proxy's socket through the port the relay set
            let code = "import os,socket,urllib.parse as u\np=u.urlparse(os.environ['HTTP_PROXY']).port\ns=socket.create_connection(('127.0.0.1',p))\ns.sendall(b'hi')\nraise SystemExit(7 if s.recv(2)==b'hi' else 1)";
            assert_eq!(relay(&os(&[&s, "--", "python3", "-c", code])).unwrap(), 7);
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn keys_never_go_over_plain_http() {
        let pair = vec![(b"pacwiz0123".to_vec(), b"SECRETKEY9".to_vec())];
        assert_eq!(over_tls(true, pair.clone()), pair);
        assert!(over_tls(false, pair).is_empty());
    }
}
