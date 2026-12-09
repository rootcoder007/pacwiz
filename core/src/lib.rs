//! pacwiz core as a library: the program (`main.rs`) and the fuzz targets use it.
/// ring as the process's TLS provider, which ureq's HTTPS uses (it brings none of its own here);
/// call before any request. Later calls do nothing.
#[allow(deprecated)] // the same call as egress.rs: ring builds without a C toolchain
pub fn tls() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let _ = rustls::crypto::ring::default_provider().install_default();
    });
}

pub mod agent;
pub mod approvals;
pub mod audit;
pub mod banner;
pub mod bridge;
pub mod chat;
pub mod config;
pub mod connect;
pub mod ctx;
pub mod db;
pub mod editor;
pub mod egress;
pub mod export;
pub mod fmt;
pub mod gh;
pub mod guard;
pub mod import;
pub mod lab;
pub mod licenses;
#[cfg(target_os = "linux")]
pub mod llock;
pub mod mcp;
pub mod mcpc;
pub mod names;
pub mod ollama;
pub mod pkgs;
pub mod poly;
pub mod prov;
pub mod repos;
pub mod review;
pub mod sandbox;
pub mod sast;
pub mod secrets;
pub mod session;
pub mod setup;
pub mod skills;
pub mod sys;
pub mod tasks;
pub mod tools;
pub mod up;
pub mod vulns;
#[cfg(windows)]
pub mod winbox;
