#!/bin/sh
# Install jarwiz into ~/.local/bin (no sudo):
#   curl -fsSL https://jarwiz.crimlab.dev/install.sh | sh
# Downloads the release for this system (or, until there is one, the newest build of main: the
# dev pre-release) and checks its SHA-256 (about a second). With neither, builds from source when Rust and git are installed (under a minute), with a progress bar.
# Settings: JARWIZ_VERSION (latest, dev or a version; default latest), JARWIZ_BIN_DIR (default
# ~/.local/bin), JARWIZ_FROM_SOURCE=1 (compile even when a build exists).
set -eu

REPO=rootcoder007/jarwiz
BIN_DIR=${JARWIZ_BIN_DIR:-$HOME/.local/bin}
VERSION=${JARWIZ_VERSION:-latest}

# ---- looks: colour and animation only on a terminal, never with NO_COLOR
if [ -t 1 ] && [ -z "${NO_COLOR:-}" ]; then
  TTY=1; A=$(printf '\033[38;5;203m'); I=$(printf '\033[38;5;230m'); D=$(printf '\033[2m'); O=$(printf '\033[0m')
else
  TTY=0; A=; I=; D=; O=
fi
say() { printf '%s\n' "$*"; }
die() { printf '%s\n' "${A}jarwiz install:${O} $*" >&2; exit 1; }
have() { command -v "$1" >/dev/null 2>&1; }
now() { date +%s; }
spin_char() {
  case $(($1 % 10)) in
    0) c='⠋' ;; 1) c='⠙' ;; 2) c='⠹' ;; 3) c='⠸' ;; 4) c='⠼' ;; 5) c='⠴' ;; 6) c='⠦' ;; 7) c='⠧' ;; 8) c='⠇' ;; *) c='⠏' ;;
  esac
  printf '%s' "$c"
}
cols() {
  c=$(stty size 2>/dev/null < /dev/tty | cut -d' ' -f2)
  case ${c} in '' | *[!0-9]*) c=80 ;; esac
  printf '%s' "${c}"
}
# bar DONE TOTAL WIDTH: filled part in the accent colour, the rest dim (all variables in braces:
# macOS /bin/sh reads "$s━" as one name)
bar() {
  tot=${2}; [ "${tot}" -gt 0 ] || tot=1
  n=$((${1} * ${3} / tot)); [ "${n}" -gt "${3}" ] && n=${3}
  f=''; e=''; j=0
  while [ "${j}" -lt "${n}" ]; do f="${f}━"; j=$((j + 1)); done
  while [ "${j}" -lt "${3}" ]; do e="${e}━"; j=$((j + 1)); done
  printf '%s%s%s%s%s' "${A}" "${f}" "${D}" "${e}" "${O}"
}
mb() { printf '%d.%d MB' $((${1} / 1048576)) $((${1} % 1048576 * 10 / 1048576)); }
# step TITLE LOG TOTAL KIND FILE -- command...
#   KIND crates: TOTAL crates, counted from cargo's "Compiling" lines in LOG
#   KIND bytes: TOTAL bytes, counted from the size of FILE
#   KIND none: a spinner and the time
step() {
  title=${1}; log=${2}; total=${3}; kind=${4}; file=${5}; shift 6
  t0=$(now)
  "$@" > "${log}" 2>&1 &
  pid=$!
  if [ "${TTY}" = 1 ]; then
    k=0; w=$(cols); bw=$((w - 62)); [ "${bw}" -gt 36 ] && bw=36; [ "${bw}" -lt 10 ] && bw=10
    printf '\033[?25l'
    while kill -0 "${pid}" 2>/dev/null; do
      el=$(($(now) - t0))
      case ${kind} in
        crates)
          done=$(grep -c '^ *Compiling ' "${log}" 2>/dev/null || true)
          cur=$(sed -n 's/^ *Compiling \([^ ]*\).*/\1/p' "${log}" 2>/dev/null | tail -n 1 | cut -c1-18)
          pct=$((done * 100 / (total > 0 ? total : 1)))
          info=$(printf '%3d%%  %s/%s  %s%-18s%s' "${pct}" "${done}" "${total}" "${D}" "${cur}" "${O}")
          ;;
        bytes)
          done=$(wc -c < "${file}" 2>/dev/null | tr -d ' ' || echo 0); [ -n "${done}" ] || done=0
          pct=$((done * 100 / (total > 0 ? total : 1)))
          info=$(printf '%3d%%  %s / %s' "${pct}" "$(mb "${done}")" "$(mb "${total}")")
          ;;
        *) info='' ;;
      esac
      if [ "${kind}" = none ]; then
        printf '\r\033[2K  %s%s%s %s  %s%ss%s' "${A}" "$(spin_char "${k}")" "${O}" "${title}" "${D}" "${el}" "${O}"
      else
        printf '\r\033[2K  %s%s%s %-16s %s  %s  %s%ss%s' "${A}" "$(spin_char "${k}")" "${O}" "${title}" "$(bar "${done}" "${total}" "${bw}")" "${info}" "${D}" "${el}" "${O}"
      fi
      k=$((k + 1))
      sleep 0.1
    done
    printf '\r\033[2K\033[?25h'
  fi
  if wait "${pid}"; then
    say "  ${A}✓${O} ${title} ${D}($(($(now) - t0))s)${O}"
  else
    say "  ${A}✗${O} ${title}"
    tail -n 15 "${log}" >&2
    exit 1
  fi
}

# ---- what to fetch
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
asset="jarwiz-$os-$arch"
case $VERSION in
  latest) url="https://github.com/$REPO/releases/latest/download/$asset" ;;
  dev) url="https://github.com/$REPO/releases/download/dev/$asset" ;;
  *) url="https://github.com/$REPO/releases/download/v${VERSION#v}/$asset" ;;
esac

have curl || die "curl is needed"
tmp=$(mktemp -d)
trap 'printf "\033[?25h" 2>/dev/null; rm -rf "$tmp"' EXIT INT TERM
mkdir -p "$BIN_DIR"
sha() { if have sha256sum; then sha256sum "$1" | cut -d' ' -f1; else shasum -a 256 "$1" | cut -d' ' -f1; fi; }

say ""
say "  ${I}jarwiz${O} ${D}installer · $os $arch${O}"
say ""
start=$(now)

# no real release yet: the newest build of main (the dev pre-release) is the next best thing
if [ "$VERSION" = latest ] && ! curl -fsSIL -o /dev/null "$url" 2>/dev/null; then
  url="https://github.com/$REPO/releases/download/dev/$asset"
  say "  ${D}No release yet: taking the newest build of main (the dev pre-release).${O}"
fi
if [ -z "${JARWIZ_FROM_SOURCE:-}" ] && curl -fsSIL -o /dev/null "${url}" 2>/dev/null; then
  # a build exists: about a second
  size=$(curl -fsSIL "${url}" 2>/dev/null | tr -d '\r' | awk 'tolower($1) == "content-length:" { n = $2 } END { print n + 0 }')
  step "Downloading" "${tmp}/dl.log" "${size}" bytes "${tmp}/jarwiz" -- curl -fsSL -o "${tmp}/jarwiz" "${url}"
  curl -fsSL -o "${tmp}/sum" "${url}.sha256" || die "no checksum file for ${asset}"
  [ "$(cut -d' ' -f1 < "${tmp}/sum")" = "$(sha "${tmp}/jarwiz")" ] || die "checksum mismatch: refusing to install"
  say ""
  printf '  %s%-28s %-10s %s%s\n' "${I}" "File" "Size" "Check" "${O}"
  printf '  %-28s %-10s %s%s%s\n' "${asset}" "$(mb "$(wc -c < "${tmp}/jarwiz" | tr -d ' ')")" "${A}" "sha256 ok" "${O}"
  say ""
  install -m 0755 "${tmp}/jarwiz" "${BIN_DIR}/jarwiz"
elif have cargo && have git; then
  say "  ${D}No build for ${asset} to download, so jarwiz is compiled from source (under a minute).${O}"
  step "Fetching source" "${tmp}/clone.log" 0 none - -- git clone -q --depth 1 "https://github.com/$REPO" "$tmp/src"
  # crates this machine will compile (the lock file also lists other platforms' crates)
  total=$(cargo tree -q --manifest-path "$tmp/src/core/Cargo.toml" -e normal,build --prefix none 2>/dev/null | sed 's/ (\*)$//' | sort -u | wc -l | tr -d ' ')
  step "Building" "${tmp}/build.log" "${total}" crates - -- cargo build --profile quick --manifest-path "$tmp/src/core/Cargo.toml"
  install -m 0755 "$tmp/src/core/target/quick/jarwiz" "$BIN_DIR/jarwiz"
else
  die "no release for $asset yet, and building from source needs Rust (https://rustup.rs) and git"
fi
say "  ${A}✓${O} Installed $BIN_DIR/jarwiz ${D}($(($(now) - start))s in all)${O}"

case ":$PATH:" in
  *":$BIN_DIR:"*) on_path=1 ;;
  *) on_path=0 ;;
esac
if [ $on_path = 0 ]; then
  for rc in "$HOME/.zshrc" "$HOME/.bashrc"; do
    [ -f "$rc" ] || continue
    # shellcheck disable=SC2016 # $PATH is meant literally: the shell expands it when the file runs
    grep -qs "$BIN_DIR" "$rc" || printf '\nexport PATH="%s:$PATH"  # jarwiz\n' "$BIN_DIR" >> "$rc"
    say "  ${A}✓${O} Added $BIN_DIR to PATH in $rc"
  done
fi
say ""

# the banner: the program draws it (animated on a terminal)
"$BIN_DIR/jarwiz" banner
[ $on_path = 1 ] || say "
Installed. Open a new terminal, then run:
  jarwiz"
