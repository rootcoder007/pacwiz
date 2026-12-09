# Contributing to pacwiz

Thank you for helping. pacwiz is maintained by Vansh Singh Ruhela (rootcoder007).

## Reporting

- **Bugs and requests:** open an issue at <https://github.com/rootcoder007/pacwiz/issues> with what you ran, what you expected, what happened, and the output of `pacwiz doctor`.
- **Security problems:** never in a public issue; see [SECURITY.md](SECURITY.md) (private reporting, a reply within 7 days).

## Changes

1. Fork the repository and make a branch.
2. Keep each change to one purpose, with a commit message that says what changed and why (`area: summary`, then the reasons).
3. **Tests come with the change.** New behaviour gets a test that fails without it; a fixed bug gets a test that reproduces it. The core's tests are in `core/src/*.rs` (`#[test]`), the clients' in `clients/*/` (one conformance test each).
4. Before you open the pull request, run what CI runs on your change:
   - `cd core && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`
   - the client you changed: its conformance test (see its README)
   - `sh packaging/vercheck.sh` if you touched a version
5. Open a pull request. CI runs on Linux, macOS, Windows and the BSDs, with CodeQL, Semgrep, flowR, zizmor, cargo-deny, fuzzing and the sandbox breach tests; every check must pass.
6. **Signed commits:** `main` accepts only signed commits (GPG, SSH or S/MIME) and a linear history, so pull requests are squash- or rebase-merged.

## Licence of contributions

pacwiz is offered under Apache-2.0 OR BSD-3-Clause OR MIT. By contributing you agree that your contribution is offered under the same three licences, and that you have the right to offer it (the [Developer Certificate of Origin](https://developercertificate.org/): add `Signed-off-by: Your Name <email>` with `git commit -s`). The benchmark results and data in `bench/` are CC BY-SA 4.0.

## Style

- Rust: `cargo fmt`, `clippy` with warnings as errors, no `unwrap()` on input from outside, short names, comments that say why.
- Documentation and messages: plain words, full sentences, no marketing.
- Every claim in the README and on the site comes from a command that was run, or a test.
