#!/bin/sh
# Install jarviz into ~/.local/bin (no sudo):
#   curl -fsSL https://raw.githubusercontent.com/rootcoder007/jarviz/main/install.sh | sh
# Downloads the release for this system and checks its SHA-256. With no release for it, builds
# from source when Rust is installed. Settings: JARVIZ_VERSION (default latest), JARVIZ_BIN_DIR.
set -eu

REPO=rootcoder007/jarviz
BIN_DIR=${JARVIZ_BIN_DIR:-$HOME/.local/bin}
VERSION=${JARVIZ_VERSION:-latest}

say() { printf '%s\n' "$*"; }
die() { printf 'jarviz install: %s\n' "$*" >&2; exit 1; }
have() { command -v "$1" >/dev/null 2>&1; }

case "$(uname -s)" in
  Linux) os=linux ;;
  Darwin) os=macos ;;
  *) die "this script is for Linux and macOS; on Windows use install.ps1" ;;
esac
case "$(uname -m)" in
  x86_64 | amd64) arch=x86_64 ;;
  aarch64 | arm64) arch=aarch64 ;;
  *) die "no build for $(uname -m) yet" ;;
esac
asset="jarviz-$os-$arch"
if [ "$VERSION" = latest ]; then
  url="https://github.com/$REPO/releases/latest/download/$asset"
else
  url="https://github.com/$REPO/releases/download/v${VERSION#v}/$asset"
fi

have curl || die "curl is needed"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT INT TERM
mkdir -p "$BIN_DIR"

sha() { if have sha256sum; then sha256sum "$1" | cut -d' ' -f1; else shasum -a 256 "$1" | cut -d' ' -f1; fi; }

say "Downloading $asset ..."
if curl -fsSL -o "$tmp/jarviz" "$url" 2>/dev/null && curl -fsSL -o "$tmp/sum" "$url.sha256" 2>/dev/null; then
  want=$(cut -d' ' -f1 < "$tmp/sum")
  got=$(sha "$tmp/jarviz")
  [ "$want" = "$got" ] || die "checksum mismatch: refusing to install"
  install -m 0755 "$tmp/jarviz" "$BIN_DIR/jarviz"
elif have cargo && have git; then
  say "No release for $asset yet: building from source (a minute or two) ..."
  git clone -q --depth 1 "https://github.com/$REPO" "$tmp/src"
  cargo build -q --release --manifest-path "$tmp/src/core/Cargo.toml"
  install -m 0755 "$tmp/src/core/target/release/jarviz" "$BIN_DIR/jarviz"
else
  die "no release for $asset yet, and building from source needs Rust (https://rustup.rs) and git"
fi
say "Installed $BIN_DIR/jarviz"

case ":$PATH:" in
  *":$BIN_DIR:"*) on_path=1 ;;
  *) on_path=0 ;;
esac
if [ $on_path = 0 ]; then
  for rc in "$HOME/.zshrc" "$HOME/.bashrc"; do
    [ -f "$rc" ] || continue
    # shellcheck disable=SC2016 # $PATH is meant literally: the shell expands it when the file runs
    grep -qs "$BIN_DIR" "$rc" || printf '\nexport PATH="%s:$PATH"  # jarviz\n' "$BIN_DIR" >> "$rc"
    say "Added $BIN_DIR to PATH in $rc"
  done
fi
say ""

# the banner: the program draws it (animated on a terminal)
"$BIN_DIR/jarviz" banner
[ $on_path = 1 ] || say "
Installed. Open a new terminal, then run:
  jarviz"
