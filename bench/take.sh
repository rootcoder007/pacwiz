#!/bin/sh
# Take BENCH.md from the latest finished bench run on main and commit it, signed with this
# machine's key, if it changed. CI keeps it as an artifact: it has no key to sign with.
set -eu
cd "$(git rev-parse --show-toplevel)"
git pull -q --ff-only origin main
id=$(gh run list -w bench -b main -s success -L 1 --json databaseId --jq '.[0].databaseId')
[ -n "$id" ] || { echo "no finished bench run on main"; exit 1; }
t=$(mktemp -d)
trap 'rm -rf "$t"' EXIT
gh run download "$id" -n bench -D "$t"
cp "$t/BENCH.md" BENCH.md
if git diff --quiet BENCH.md; then echo "BENCH.md: no change (run $id)"; exit 0; fi
git commit -q -S -m "bench: regenerate BENCH.md" BENCH.md
git push -q origin main
git log -1 --format='%h %G? %s'
