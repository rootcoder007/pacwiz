#!/bin/sh
# SPDX-License-Identifier: Apache-2.0 OR BSD-3-Clause OR MIT
# Builds the pacwiz T2 package the way T2 builds packages, inside a T2 userland
# (as root, in a container made from a T2 ISO's root file system): the T2 tree
# is the one mounted at /t2, this tree at /pw, and /src/pacwiz-VERSION.tar.gz
# the source archive (until a release, this commit packed as GitHub packs a
# tag). It checks the .desc with T2's Check-PkgFormat, puts the archive where
# T2's Download would, with the checksum T2 computes, builds and installs the
# package with Build-Pkg, and runs the installed program.
#
# Rust: T2 builds rustc and cargo from source with LLVM, which takes hours, so
# here they come from rustup (on a T2 system, from T2's rustc and cargo
# packages, the .cache's [DEP] lines). The recipe under test is pacwiz's.
#   sh /pw/packaging/community/t2/ci.sh
set -eu
s=/usr/src/t2-src
p=/pw/packaging/community/t2/package/develop/pacwiz
v=$(sed -n 's/^\[V\] //p' "$p/pacwiz.desc")

update-ca-certificates >/dev/null 2>&1 || true
cp -a /t2/. "$s/"
[ -f "$s/misc/luabash/build/top.make" ] ||
  svn export -q https://svn.exactcode.de/exact-build/trunk/build@75 \
    "$s/misc/luabash/build"
mkdir -p "$s/package/develop/pacwiz"
cp "$p"/* "$s/package/develop/pacwiz/"
cd "$s"

echo "== Rust from rustup (T2's own takes hours to build)"
a=$(uname -m)-unknown-linux-gnu
curl -sSfL -o /tmp/rustup-init "https://static.rust-lang.org/rustup/dist/$a/rustup-init"
curl -sSfL "https://static.rust-lang.org/rustup/dist/$a/rustup-init.sha256" |
  sed 's| .*|  /tmp/rustup-init|' | sha256sum -c -
sh -c 'chmod +x /tmp/rustup-init && /tmp/rustup-init -y -q --profile minimal --default-toolchain stable' >/dev/null
for b in cargo rustc; do ln -sf "$HOME/.cargo/bin/$b" "/usr/bin/$b"; done
cargo --version

echo "== Check-PkgFormat"
out=$(scripts/Check-PkgFormat pacwiz)
if [ -n "$out" ]; then
  echo "$out"
  exit 1
fi

echo "== the source archive, with the checksum T2 computes (SHA-224 of the tar)"
mkdir -p download/mirror/p
cp "/src/pacwiz-$v.tar.gz" download/mirror/p/
c=$(gzip -dc "download/mirror/p/pacwiz-$v.tar.gz" | sha224sum | cut -d' ' -f1)
sed -i "s|^\[D\] 0 pacwiz-$v.tar.gz|[D] $c pacwiz-$v.tar.gz|" package/develop/pacwiz/pacwiz.desc
grep '^\[D\]' package/develop/pacwiz/pacwiz.desc

echo "== Config"
scripts/Config -oldconfig >/dev/null
scripts/Config PARALLEL="$(nproc)"
grep -q ' pacwiz ' config/default/packages

echo "== Build-Pkg pacwiz"
scripts/Build-Pkg pacwiz || { tail -n 60 /var/adm/logs/*-pacwiz.err 2>/dev/null; exit 1; }
head -n 3 /var/adm/packages/pacwiz
grep -v ' var/adm/' /var/adm/flists/pacwiz

echo "== use"
command -v pacwiz
pacwiz version
PACWIZ_HOME=/tmp/pwh pacwiz doctor | head -n 12
echo "== t2 ok"
