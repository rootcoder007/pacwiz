#!/bin/sh
# Every package carries the same version; with a tag (vX.Y.Z), it is that version.
#   sh packaging/vercheck.sh [vX.Y.Z]
# Used by the release workflow before anything is built.
set -eu
cd "$(dirname "$0")/.."
get() { sed -n "$2" "$1" | head -n 1; }
core=$(get core/Cargo.toml 's/^version = "\(.*\)"/\1/p')
fail=0
for pair in \
  "clients/rust/Cargo.toml|s/^version = \"\(.*\)\"/\1/p" \
  "clients/ts/package.json|s/^  \"version\": \"\(.*\)\",/\1/p" \
  "clients/python/pyproject.toml|s/^version = \"\(.*\)\"/\1/p" \
  "r/DESCRIPTION|s/^Version: *//p" \
  "clients/ruby/lib/pacwiz.rb|s/^  VERSION = \"\(.*\)\"/\1/p" \
  "clients/dotnet/Pacwiz/Pacwiz.csproj|s/^ *<Version>\(.*\)<\/Version>/\1/p" \
  "CITATION.cff|s/^version: *//p" \
  "integrations/claude/.claude-plugin/plugin.json|s/^  \"version\": \"\(.*\)\",/\1/p" \
  ".claude-plugin/marketplace.json|s/^      \"version\": \"\(.*\)\"$/\1/p" \
  "integrations/codex/plugin.json|s/^  \"version\": \"\(.*\)\",/\1/p" \
  "gemini-extension.json|s/^  \"version\": \"\(.*\)\",/\1/p" \
  "integrations/vscode/package.json|s/^  \"version\": \"\(.*\)\",/\1/p" \
  "integrations/vscode/extension.js|s/.*\[\"serve\"], {}, \"\([^\"]*\)\").*/\1/p" \
  "packaging/community/t2/package/develop/pacwiz/pacwiz.desc|s/^\[V\] //p" \
  "packaging/community/aur/PKGBUILD|s/^pkgver=//p" \
  "packaging/brew/pacwiz.rb|s#^  url \"https://github.com/rootcoder007/pacwiz/releases/download/v\([0-9.]*\)/.*#\1#p" \
  "packaging/debian/changelog|s#^pacwiz (\([0-9.]*\)-[0-9]*) .*#\1#p" \
  "packaging/rpm/pacwiz.spec|s/^Version: *//p" \
  "packaging/scoop/pacwiz.json|s/^    \"version\": \"\(.*\)\",/\1/p"
do
  f=${pair%%|*}
  v=$(get "$f" "${pair#*|}")
  if [ "$v" != "$core" ]; then
    echo "version mismatch: $f has '$v', core/Cargo.toml has '$core'"
    fail=1
  fi
done
grep -qx "# pacwiz $core" NEWS.md || { echo "NEWS.md has no '# pacwiz $core' section"; fail=1; }
if [ $# -gt 0 ] && [ "$1" != "v$core" ]; then
  echo "tag $1 does not match the version $core"
  fail=1
fi
[ $fail = 0 ] && echo "version $core everywhere"
exit $fail
