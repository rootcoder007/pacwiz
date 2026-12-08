//! Any line a client can send to `jarviz serve`: must never panic, and every request with an id
//! gets exactly one JSON-RPC 2.0 reply carrying that id. tools/call is left to the tools target
//! (it starts processes).
#![no_main]
use jarviz::mcp::{handle, State};
use libfuzzer_sys::fuzz_target;
use std::sync::Mutex;

static ST: Mutex<Option<State>> = Mutex::new(None);

fuzz_target!(|data: &[u8]| {
    let Ok(line) = std::str::from_utf8(data) else { return };
    if line.contains("tools/call") {
        return;
    }
    let mut g = ST.lock().unwrap();
    let st = g.get_or_insert_with(|| State::new(std::env::temp_dir().join("jarviz-fuzz-mcp"), None, false));
    let req: Option<serde_json::Value> = serde_json::from_str(line).ok();
    match handle(st, line) {
        Some(r) => {
            assert_eq!(r["jsonrpc"], "2.0");
            assert!(r.get("result").is_some() != r.get("error").is_some(), "exactly one of result/error");
            if let Some(q) = &req {
                if let Some(id) = q.get("id") {
                    assert_eq!(&r["id"], id);
                }
            }
            // the reply must serialise to one line (stdio framing)
            assert!(!r.to_string().contains('\n'));
        }
        None => {
            // only notifications (valid JSON without an id) get no reply
            let q = req.expect("unparseable input must get a parse-error reply");
            assert!(q.get("id").is_none());
        }
    }
});
