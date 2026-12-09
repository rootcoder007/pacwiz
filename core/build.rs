//! The version pacwiz reports (PACWIZ_VERSION): the crate's version for a release, and
//! VERSION-dev+COMMIT for any other build, so a dev build never passes for the release it precedes.
//! A release is a commit tagged vVERSION, or sources without git (the crates.io package and the
//! vendored release tarball distributions build from, which are only made for releases).
use std::path::Path;
use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let o = Command::new("git")
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    Some(String::from_utf8_lossy(&o.stdout).trim().to_string())
}

fn main() {
    let v = env!("CARGO_PKG_VERSION");
    let version = match git(&["rev-parse", "--short=7", "HEAD"]) {
        Some(sha) => {
            let tag = format!("v{v}");
            // a release job may check out the tag's commit without fetching the tag itself
            let ci_tag = std::env::var("GITHUB_REF_TYPE").is_ok_and(|t| t == "tag")
                && std::env::var("GITHUB_REF_NAME").is_ok_and(|n| n == tag);
            let tagged = ci_tag
                || git(&["tag", "--points-at", "HEAD"])
                    .is_some_and(|t| t.lines().any(|l| l == tag));
            if tagged {
                v.to_string()
            } else {
                format!("{v}-dev+{sha}")
            }
        }
        None => v.to_string(),
    };
    println!("cargo:rustc-env=PACWIZ_VERSION={version}");
    // build again when the commit or the tags change
    if let Some(d) = git(&["rev-parse", "--absolute-git-dir"]) {
        let d = Path::new(&d);
        for p in ["HEAD", "refs/heads", "refs/tags", "packed-refs"] {
            println!("cargo:rerun-if-changed={}", d.join(p).display());
        }
    }
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=GITHUB_REF_TYPE");
    println!("cargo:rerun-if-env-changed=GITHUB_REF_NAME");
}
