//! Every parser of outside text: package-manager output, build logs, model replies, names.
//! Must never panic; checks the invariants each one promises.
#![no_main]
use pacwiz::{lab, ollama, prov, sys, up};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let s = String::from_utf8_lossy(data);
    let s = s.as_ref();

    // package-manager outputs
    for m in up::mgrs() {
        for i in (m.parse)(s) {
            assert!(!i.name.contains('\n'));
        }
    }

    // build logs -> system packages
    let hs = sys::missing_headers(s);
    for h in &hs {
        for pm in ["apt", "dnf", "zypper", "pacman", "apk", "brew"] {
            if let Some(p) = sys::pkg_for(h, pm) {
                assert!(!p.is_empty() && !p.contains(char::is_whitespace));
            }
        }
    }
    assert_eq!(sys::hints(s).is_empty(), hs.is_empty());

    // model replies (OpenAI / Ollama shape)
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(s) {
        let t = prov::parse_compat(&v, 3);
        for c in &t.calls {
            assert!(!c.id.is_empty());
        }
    }

    // names and quoting
    let _ = ollama::is_cloud(s);
    assert!(ollama::is_cloud(&ollama::cloud_name(s)));
    let q = lab::rq(s);
    assert!(q.starts_with('"') && q.ends_with('"') && !q.contains('\n'));
    let pkgs: Vec<String> = s.split(',').map(String::from).collect();
    match lab::install_code("lib", &pkgs) {
        Ok(code) => {
            assert!(pkgs.iter().all(|p| lab::valid_pkg(p) || p.contains('/')));
            assert!(code.starts_with("lib <- lib\n"));
        }
        Err(_) => {}
    }
    if lab::valid_github(s) {
        assert!(!s.contains("..") && !s.contains(char::is_whitespace));
    }

    // licences: any text parses, alternatives never come out empty, and a dated licence's terms
    // are read without panicking (not every licence file is ASCII)
    let alts = pacwiz::licenses::parse(s);
    assert!(!alts.is_empty() && alts.iter().all(|a| !a.is_empty()));
    let _ = pacwiz::licenses::check(s, "GPL-2.0-or-later");
    let _ = pacwiz::licenses::dated(s);

    // databases: the arguments reach Python as one JSON line of literals, never as code
    if let Ok(c) = pacwiz::db::code("t.sqlite", "query", s, &pacwiz::db::Via::Driver, "") {
        let first = c.lines().next().unwrap_or("");
        assert!(first.starts_with("T, A, X, KIND, EXT = \"t.sqlite\", \"query\", \""), "{first}");
    }
    let _ = pacwiz::db::kind(s);

    // names that reach a shell or a registry
    if pacwiz::poly::valid_pypi(s) {
        assert!(!s.contains(char::is_whitespace) && !s.contains(['$', '`', ';', '|', '&', '/', '\\']));
    }
    if pacwiz::repos::host_ok(s) {
        assert!(!s.starts_with('-') && !s.contains(char::is_whitespace));
    }

    // clipping keeps both ends and stays within a bound
    let max = data.first().map(|b| *b as usize * 4).unwrap_or(0);
    let c = lab::clip(s, max);
    if s.len() <= max {
        assert_eq!(c, s);
    } else {
        assert!(c.len() <= max + 64, "{} > {}", c.len(), max + 64);
    }

    // commands shown to people must paste back as the same words
    let words: Vec<String> = s.split('\u{1}').map(String::from).collect();
    let shown = up::shell_join(&words);
    if !s.contains('\0') {
        assert!(!shown.is_empty() || words.iter().all(|w| w.is_empty()) || words.len() == 1);
    }
});
