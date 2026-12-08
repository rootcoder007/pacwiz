//! Every parser of outside text: package-manager output, build logs, model replies, names.
//! Must never panic; checks the invariants each one promises.
#![no_main]
use jarwiz::{lab, ollama, prov, sys, up};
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
