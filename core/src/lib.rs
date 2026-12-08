//! pacwiz core as a library: the program (`main.rs`) and the fuzz targets use it.
pub mod agent;
pub mod approvals;
pub mod banner;
pub mod bridge;
pub mod chat;
pub mod config;
pub mod egress;
pub mod gh;
pub mod lab;
pub mod mcp;
pub mod mcpc;
pub mod ollama;
pub mod pkgs;
pub mod poly;
pub mod prov;
pub mod repos;
pub mod sandbox;
pub mod secrets;
pub mod session;
pub mod setup;
pub mod skills;
pub mod sys;
pub mod tools;
pub mod up;
#[cfg(windows)]
pub mod winbox;
