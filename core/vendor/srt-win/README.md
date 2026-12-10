# srt-win

The Windows helper of [sandbox-runtime](https://github.com/anthropic-experimental/sandbox-runtime)
(Anthropic, Apache-2.0, [LICENSE](LICENSE)), from its `vendor/srt-win-src` at commit
`f5db5a29329a9e191bd006a70ccbb90b69319198`. pacwiz links it for its opt-in Windows sandbox
(`pacwiz sandbox install`) and starts it as `pacwiz --srt-win ...`.

Changed here, in `Cargo.toml` only:

- `rusqlite` 0.32 to 0.41: 0.32 bundles a SQLite before 3.54.0, affected by RUSTSEC-2026-0459
  (CVE-2026-119375); 0.41 bundles SQLite 3.54.1. The sources build unchanged.
- a `license` field (the repository's licence, Apache-2.0), so licence checks can read it.
- no `[profile.release]` (a dependency's profile is not used).

The rest is as published. Its CI scripts and tests stay upstream.
