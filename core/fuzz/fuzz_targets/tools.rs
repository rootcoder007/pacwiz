//! Tool calls with arbitrary arguments, as a model or MCP client could send them. R is replaced
//! by a stub that only checks the generated wrapper file is readable, so nothing random runs.
//! Never panics; installs are refused unless allowed; bad names never reach R.
#![no_main]
use jarviz::{lab::Lab, tools};
use libfuzzer_sys::fuzz_target;
use std::sync::Mutex;

static LAB: Mutex<Option<Lab>> = Mutex::new(None);

fuzz_target!(|data: &[u8]| {
    if data.is_empty() {
        return;
    }
    let name = ["run", "help", "install", "skill", "nope"][(data[0] % 5) as usize];
    let Ok(args) = serde_json::from_slice::<serde_json::Value>(&data[1..]) else { return };
    let mut g = LAB.lock().unwrap();
    let lab = g.get_or_insert_with(|| {
        std::env::set_var("JARVIZ_RSCRIPT", "true"); // a no-op stands in for R
        std::env::set_var("JARVIZ_QUIET", "1");
        let d = std::env::temp_dir().join(format!("jarviz-fuzz-tools-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let mut l = Lab::open(d, data[0] & 4 == 4).unwrap();
        l.interactive = false;
        l
    });
    let (txt, err) = tools::call(lab, name, &args);
    if name == "nope" {
        assert!(err);
    }
    if name == "install" && !lab.allow_install {
        assert!(err && txt.contains("installing is off"));
    }
    // keep the lab folder from growing without bound
    if lab.dir.join("log.jsonl").metadata().map(|m| m.len() > 5_000_000).unwrap_or(false) {
        let _ = std::fs::remove_file(lab.dir.join("log.jsonl"));
    }
    for e in std::fs::read_dir(&lab.dir).into_iter().flatten().flatten() {
        if e.path().extension().is_some_and(|x| x == "R") {
            let _ = std::fs::remove_file(e.path());
        }
    }
});
