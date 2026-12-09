#!/bin/sh
# The source with every crate it needs, set up to build offline (cargo --offline --frozen):
# pacwiz-VERSION-vendored.tar.gz, for builders without network (COPR, OBS, Debian).
#   sh packaging/vendored.sh VERSION OUTDIR     (from the repository, at the release's commit)
set -eu
v=$1; out=$(cd "$2" && pwd)
t=$(mktemp -d); trap 'rm -rf "$t"' EXIT
git archive --prefix="pacwiz-$v/" HEAD | tar -x -C "$t"
cd "$t/pacwiz-$v/core"
mkdir -p .cargo
cargo vendor --locked vendor 2>/dev/null > .cargo/config.toml
grep -q vendored-sources .cargo/config.toml
cd "$t"
tar -czf "$out/pacwiz-$v-vendored.tar.gz" "pacwiz-$v"
ls -l "$out/pacwiz-$v-vendored.tar.gz"
