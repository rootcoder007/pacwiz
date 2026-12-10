#!/bin/sh
# Install pacwiz into ~/.local/bin (no sudo):
#   curl -fsSL https://pacwiz.crimlab.dev/install.sh | sh
# Downloads the release for this system (or, until there is one, the newest build of main: the
# dev pre-release) and checks its SHA-256 (about a second). With neither, builds from source when Rust is installed (with git, or the source archive without it) (under a minute), with a progress bar.
# Settings: PACWIZ_VERSION (latest, dev or a version; default latest), PACWIZ_BIN_DIR (default
# ~/.local/bin), PACWIZ_FROM_SOURCE=1 (compile even when a build exists).
set -eu

REPO=rootcoder007/pacwiz
BIN_DIR=${PACWIZ_BIN_DIR:-$HOME/.local/bin}
VERSION=${PACWIZ_VERSION:-latest}

# ---- looks: colour and animation only on a terminal, never with NO_COLOR
if [ -t 1 ] && [ -z "${NO_COLOR:-}" ]; then
  TTY=1; A=$(printf '\033[38;5;203m'); I=$(printf '\033[38;5;230m'); D=$(printf '\033[2m'); O=$(printf '\033[0m')
else
  TTY=0; A=; I=; D=; O=
fi
say() { printf '%s\n' "$*"; }
die() { printf '%s\n' "${A}pacwiz install:${O} $*" >&2; exit 1; }
have() { command -v "$1" >/dev/null 2>&1; }
# BIN_DIR is written into ~/.bashrc and ~/.zshrc inside double quotes: one of these there would run
# as code at every shell start
nl='
'
case $BIN_DIR in
  *[\"\`\$\\]* | *"$nl"*) die "PACWIZ_BIN_DIR may not contain \" \` \$ \\ or a newline: $BIN_DIR" ;;
esac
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
# the pacwiz mark (Hermes Trismegistus raising a neural network), 36 x 20 braille cells; the red
# path is between { and }. It is engraved a row at a time as the first download or build moves on.
plate_small() {
  cat <<'PLATE'
     ⣀⠤⡤⢤⠤⣀
  ⢀⣔⣉⢀⣰⣶⣶⣅⡀⣉⣦
  ⡎⣘⢻⡵⡾⣥⣬⡷⣦⢟⣃⢱
 ⠐⣍{⢰⢿⣽⣿⣉⣩⣾⣯⢷⢇}⢹              ⢀⣠⠠⡆⢅
  ⢇⣡⣵⡛⢾{⡛⢛}⡷⠫⣧⣍⡸            ⢠⢎⢯⣢⡿⡘⠠
   ⠫⣁⠈⠙⡿⢟⠏⠁⡩⠝            ⣰⡳⡕⣹⣿⢘⠌⠌⡀
    ⠠⢭⢶⢷⠾⢖⠭⠄           ⢀⣾⠸⠖⡥⡯⢎⡢⠡⠡
       ⢡⠈             ⢌⣺⡾⢸⣾⢩⢛⢂⠹⡆⢅
     ⢰⣗⢕⢅⢠           ⠠⡱⣾⣿⣯⡏⠺⡰⡡⠡⡩⡐
    ⢀⣿⢞⡐⣕⠨           ⢌⣌⣿⡡⡡⣫⢮⢂⠪⢐⠬⡐⡀
    ⢐⣿⠃⣾⡂⡂          ⣨⣸⣝⢟⠺⣿⢗⢼⠪⢐⡁⡪⢐
   ⢀⢸⢃⣣⡩⡐          ⢀⢮⢾⣯⣿⡫⡴⢸⣊⠼⣡⠂⠜⡔
 ⠠⣨⢔⢮⢟⢋⣐⠄         ⡠⢂⢌⢗⡏⢍⠊⠄⣅⣭⢂⢒⢌⠌⡢⠡
⠐⠟⡁⡒⣭⣰⣐⢑⠄      ⢠⢴⢝⣎⡔⢜⢧⢣⢻⣿⣯⣿⣿⢂⣆⠯⣪⢢⢡⢂
   ⢘⢸⣿⡷⡁⡂⡀ ⢀⡄⡦⡻⣼⣶⣙⡏⣮⢭⡿⣪⣯⡛⡟⡍⠗⡹⣼⢏⡮⢽⠁⡂⢅
    ⡗⣿⣽⢂⠅⡪⢌⢇⡟⣕⣳⡽⣞⣯⣽⣮⢎⣿⡵⠡⢫⢪⢝⢆⠛⠄⢢⡓⡇⠢⡈⠢
   ⠐⣽⢱⣿⣎⠢⡈⠆⠝⢾⣺⡷⣞⣾⢆⢮⡿⣓⢎⣯⡊⣧⢘⠯⡸⡌⠌⢜⢜⠬⡨⢂⠅
    ⢿⡨⡿⡪⡐⠄⡻⡌⠪⢳⣞⣽⣯⣼⣫⣗⣵⢣⠗⡇⡳⡑⡕⡕⡅⡑⢸⢱⢑⠅⡕⡐
    ⢸⢧⢫⠢⢊⢂⠢⡣⠡⠡⡕⣏⡾⣾⣣⣕⣧⣓⢍⡇⣚⢔⢕⢸⢮⠐⡨⢎⠆⡅⢕⠠
    ⢸⡇⢑⠌⡂⡂⡪⡘⠨⡮⣶⣊⡳⣟⣱⢽⣇⡭⣧⠇⡮⡦⡫⡆⣯⠢⡂⣳⠡⡃⢕⡁
PLATE
}
plate_big() {
  cat <<'PLATE'



        ⢀⡠⠴⠒⡲⠓⢺⠒⠦⢤⡀
      ⢀⠔⠉  ⢠⣣⣶⣦⣃  ⠈⠓⣄
     ⣰⠫⣿⣿⡒⡉⡹⡼⠋⢳⢽⠁⡓⣾⣿⡎⢧
    ⢠⢇⣀⠬⠼⡶⡝⣟⣳⣾⣶⢻⣛⢶⠯⠬⣀⡈⣇
    ⢸⠁⠠{⣾⣷⣝⣞}⡧⡎⠉⢙⢼⣹{⣚⣵⣿⡆}⠈⣳                        ⢤⠢
    ⠸⡝⠢⠭⢍⣮{⣏⣟⣻⣿⣿⣺⣙⣽}⡥⠭⠔⠊⡗                   ⢀⡤⣚⠙⢂⡅⠮
     ⢳⡠⣾⣾⡕⡊⢫⢧⡁⣰⢽⠉⡒⣽⣾⡆⡸⠁                  ⠴⡳⠌⣣⢺⡝⡇
      ⠱⢍⠁ ⠉⢙⡺⣿⡟⡞⠉ ⠈⣉⠞⠁                 ⢀⢺⠴⡁⠄⣻⢽⡃⡊⠈
       ⠈⠙⠢⢤⣀⣣⣀⣰⣁⢤⠴⠚⠁                 ⢀⡄⢋⡇⢱⠡⠊⡗⢟⠠⡂
        ⠐⠑⠧⡙⡍⡯⠋⠙⠂⠃⠁                  ⡢⣯⠠⠋⢁⣔⣻⡑⠲⢄
             ⡀                      ⢇⢏⡗⢀⡾⣱⢈⠚⡌⠂⠈⢳⡀
          ⢠⣄⢄⡃                     ⣘⣊⢿⣤⡼⣹⢣⠅⡆⡀⠡⡀⠈⢇
          ⣯⠖⠆⠜⠂⠄⠔                 ⢀⠻⣿⣿⣾⣾⣾⡀⠈⠂⢡⠂⡀ ⠰
         ⣚⣧⠞⠁⢈⡁ ⠄                 ⡀⣁⢽⠃ ⠄⢀⣇⢔⢆ ⠠ ⠄⢨
         ⣿⣇⡏⠉⡪⠅                   ⡿⣵⡿⣣⣳⣾⣲⡅⢩⢔⠂   ⢰
        ⢈⡿⢣⠂⢸⡏⠂                ⢀⢴⢶⡶⡦⣅⣄⠙⠻⠋⢨⢸⠑⣀⠠⠰ ⢐
        ⢰⠙⠂⡀⡘⡀                 ⠐⡆⣵⣯⣵⣎⢿⠡⣴⠂⢻⡀ ⢵⢀⡀  ⠇
       ⢀⡠⣗⡯⠟⠃⠁                  ⠘⣦⡽⡫⠻⠋⠂⠁ ⠈⠳⠂ ⢁   ⠣
    ⢀⣤⠞⠁⣧⠋ ⠂⣄⠤              ⡀⡀⡀⠄⢄⠎⣬ ⣂⣂⢀ ⣄⣶⣿⠄⠂ ⢹⠠⢀⠠⠁
  ⠐⠻⠋  ⢊⣁⣀⡦ ⠄⠰           ⣤⣂⡵⢝⢄⠠⠄⠎⢧⠩⡠⢹⣿⣿⣪⣿⣿⡻⡅⢀⢄⢪⠪⡂⡢⠄⣀⡀
       ⢌⢐⣿⡽⣞⠠         ⠴⣔⢠⢤⢤⠰⡯⡳⢱⡰⢒⣚⣇⢹⠦⢭⡻⡿⣛⠝⡏⣢⠮⡣⡧⠕⣕⢓⠦⠃ ⢀
       ⠅⢸⢺⡿⣏⠆  ⣀ ⢀⢠⠲⣡⡺⢁⠙⢷⡹⡧⣵⡤⣆⠷⡘⡝⣽⣸⡨⡷⠷⢨⢁⡭⢄⠁⢠⡘⠳⠓⢨⠇⢱⠃
        ⠇⣿⣟⣼⠁⠠⠁⠈⡢⢈⡢⠜⠺⠂⡋⢏⡮⢻⡜⣷⢬⣫⡦⣲⢸⢩⣥⢇ ⠚⢡⢸⢠⢱⠠⠐⠉  ⢸⠉⢜    ⢁⠂ ⠂
       ⢸⢨⠗⢕⣿⡂⡜   ⣈ ⢻⢔⣫⣾⢏⣡⢤⡻⡄⠁⣝⣾⢗⠅⡇⠵⢝ ⣱ ⠈⣲⠃⡂⢅  ⡀⢝⠈⡆⠠ ⠂ ⢀    ⢀
       ⠨⣷⠅⢼⢽⢗⡂   ⣀⡈ ⠟⣼⠟⢋⣥⢫⡷⠹⣄⢳⣋⢳⢃⠜⠾⢞⡄⢸⢑⠄⡌⡁⡎⢸   ⢼ ⡇⠸ ⡐⢀ ⢁⠠ ⠄⡃
        ⢿⡄⢪⡏⡗⢀  ⠠⢹⡀⠈⠃⠰⣇⢟⢡⣿⣃⣴⣜⢧⢻⡨⡮⡊⡓⠃⡇⢘⢊⠐⠌⡄⡣⠰ ⠁ ⢸⠄⡃⢘ ⠨  ⠠⠂ ⠈⠰
        ⡪⡧⡘⢥⠂⡂⠒   ⡨⠂  ⠘⠣⠞⢏⣱⣎⣿⠈⠳⣜⠁⠮⢸⠁⢇⢈⠤⡄⡅⠂⢸⣜⡀  ⢘⠄⡣ ⠅⠘⡀ ⢐  ⠈⠂
        ⢸⡜⠃⡊⠄    ⢁⠇⡂ ⢀⢘⠃⠫⣚⠋⣼⣧⡶⢳⢯⠛⢵⡸ ⡗ ⢥⢀⢪⡂⠈⢮⡢  ⠈⠆⡊ ⡂⠐⡄  ⠁  ⠁
        ⢨⡇⢀⠈  ⠂⠁ ⣀⠄⠁ ⣶⡱⡼⣃⠈⡣⢟⠉⣰⠇⣿⢁⡴⢜⣧⠇⠰⡵⡰⠄⣏⠆⢹⢔⠐⡀ ⢽⠁ ⡅⠐⡠  ⡄⠐ ⠁
        ⠐⣿⡀⠨⠂⠐⠔⡔⣁⠸⠱⡀⢢⢈⠐⣣⣵⠏⠁⢈⡙⣋⡐⣿⡾⢋⡇⠷⠂⢸⠁⡃⢫⠨⡇⠨⡊⢇⠂ ⣛⡀ ⡂⡸⣘  ⠅
         ⢀⡷ ⢘⢠⣷⣇⠩⠤⡃⠁⣵⠃⠆⣻⡟  ⢐⣮⠈⣑⢫⡴⢼⢁⢛⠃⡈⢔⠔⢨⡊⣇ ⢱⢪⠐ ⢨⡅ ⠰⢕⡲  ⡁ ⢀
         ⢾⣿⣆⡀⢄⡻⡇⠐⠹ ⣸⣿  ⣽  ⢐⢸⠏⢄⡉ ⠨⠉⠓⠎⠡⢨⣝⣁⣆⠨⡈⣇⠄⠭⠆⠄ ⠄ ⣑⢎⢜  ⠄  ⣰
         ⢽⣿⣿⡅⠈⢿⡡⠪⢀⠦⢹⣽⡦ ⣁⠠ ⢐⠨⠠  ⠑⣑⠄⡀ ⢀ ⠐    ⠂ ⠙ ⠈   ⢰⠱⡑⡀ ⠅  ⣺
         ⢺⣿⡏⠱⠘⠙⣗⠽⡆⣄⡌⠻⢳⠨⡂⠠ ⢢⠅⡢⢀⠑⢔⢎⡣⡘⡂⠕⠠⢠⢆⠇⠢⡀  ⠂     ⢘⢎⢍  ⡂⠈ ⠦
          ⠛⢁⢀⡺⣠⡡⠐⣳⡛⠁⠐⠐⠊⠄⢀ ⢐⣕⠄⢰⡔⢱⢱⢣⡹⡀⢀⠘⠎⡔⠁⢁ ⠩⢀⠈     ⠨⢌⢔     ⠁
         ⠰⡀⠩⠈⡂⢳⢀⡀⡀⢸⣶ ⢈ ⠁ ⡄⠈⢶⣷⡨⣁⠴ ⢣⠁⠡ ⠡⠥⠃⠂ ⢈       ⡰ ⢁⢡ ⠐
         ⠈⠸⡐ ⢚⠭⠃⠂⠂ ⣇ ⠁⢔⡆⢢⠸⣄⣕⣿⣷⡈⢷⡄ ⠁ ⠁⢀ ⠂⠁   ⠂ ⠄⠴⢊⢄  ⡃⠅ ⠐   ⠸
         ⠈   ⠐⣢⠡⠐⡀⢐⣿⡟ ⢑⠈⠸⣇⡹⣿⠺⣿⣷ ⢻⣆⡘⠶⣶⣐⡞⠟⢷⣦⡄ ⠦⣔⠶⣦⡶⠖⠊⠁⠊⠔ ⢲  ⡀
PLATE
}
# the big plate on terminals wide enough for it
if [ "$(tput cols 2>/dev/null || echo 80)" -ge 68 ]; then
  plate() { plate_big; }
  ROWS=40
else
  plate() { plate_small; }
  ROWS=20
fi
ENGRAVE=0
if [ "${TTY}" = 1 ]; then
  r=$(stty size 2>/dev/null < /dev/tty | cut -d' ' -f1)
  case ${r} in '' | *[!0-9]*) r=0 ;; esac
  [ "${r}" -ge 32 ] && ENGRAVE=1
fi
cut_row() { plate | sed -n "${1}p" | tr -d '{}'; }
# light the path: back up over the plate and draw it again with the red in place
light() {
  printf '\033[%dA' "${ROWS}"
  plate | sed "s/{/${A}/g; s/}/${I}/g" | while IFS= read -r l; do printf '\r\033[2K  %s%s%s\n' "${I}" "${l}" "${O}"; done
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
  drawn=0; eng=0
  [ "${ENGRAVE}" = 1 ] && [ "${kind}" != none ] && eng=1 && ENGRAVE=0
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
          done=0; [ -f "${file}" ] && done=$(wc -c < "${file}" | tr -d ' ')
          pct=$((done * 100 / (total > 0 ? total : 1)))
          info=$(printf '%3d%%  %s / %s' "${pct}" "$(mb "${done}")" "$(mb "${total}")")
          ;;
        *) info='' ;;
      esac
      if [ "${eng}" = 1 ]; then
        want=$((pct * ROWS / 100))
        while [ "${drawn}" -lt "${want}" ] && [ "${drawn}" -lt "${ROWS}" ]; do
          drawn=$((drawn + 1))
          printf '\r\033[2K  %s%s%s\n' "${I}" "$(cut_row "${drawn}")" "${O}"
        done
      fi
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
    if [ "${eng}" = 1 ]; then
      while [ "${drawn}" -lt "${ROWS}" ]; do
        drawn=$((drawn + 1))
        printf '\r\033[2K  %s%s%s\n' "${I}" "$(cut_row "${drawn}")" "${O}"
      done
      light
      ENGRAVED=1
    fi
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
asset="pacwiz-$os-$arch"
case $VERSION in
  latest) url="https://github.com/$REPO/releases/latest/download/$asset" ;;
  dev) url="https://github.com/$REPO/releases/download/dev/$asset" ;;
  *) url="https://github.com/$REPO/releases/download/v${VERSION#v}/$asset" ;;
esac

# downloads with curl, else wget (busybox's too): minimal systems often have only one
if have curl; then
  head_ok() { curl -fsSIL -o /dev/null "$1" 2>/dev/null; }
  headers() { curl -fsSIL "$1" 2>/dev/null; }
  get() { curl -fsSL -o "$1" "$2"; } # get FILE URL; FILE - is stdout
  # the HTTP status after redirects; 000 when there was no answer
  status() { curl -sIL -o /dev/null -w '%{http_code}' "$1" 2>/dev/null || true; }
elif have wget; then
  head_ok() { wget -q --spider "$1" 2>/dev/null; }
  headers() { wget -q -S --spider "$1" 2>&1 | sed 's/^ *//'; }
  get() { wget -q -O "$1" "$2"; }
  status() { wget -S --spider "$1" 2>&1 | sed -n 's/^ *HTTP\/[0-9.]* \([0-9][0-9][0-9]\).*/\1/p' | tail -n 1; }
else
  die "curl or wget is needed"
fi
tmp=$(mktemp -d)
trap 'printf "\033[?25h" 2>/dev/null; rm -rf "$tmp"' EXIT INT TERM
mkdir -p "$BIN_DIR"
# The signature, when cosign is here (or required with PACWIZ_REQUIRE_SIGNATURE=1): Sigstore's
# record that the file was built by this repository's own workflow. The checksum alone comes from
# the same place as the file, so it shows the download is whole, not who made it.
signed() {
  if ! have cosign; then
    [ -n "${PACWIZ_REQUIRE_SIGNATURE:-}" ] && die "cosign is needed to check the signature (PACWIZ_REQUIRE_SIGNATURE is set): https://docs.sigstore.dev/cosign/system_config/installation/"
    check="sha256 ok"
    return 0
  fi
  issuer=https://token.actions.githubusercontent.com
  # dots escaped: each would match any character in a regular expression
  wf="^https://github\.com/$(printf '%s' "$REPO" | sed 's/\./\\./g')/\.github/workflows"
  case $url in
    */releases/download/dev/*)
      get "${tmp}/bundle" "${url}.sigstore.json" || die "no signature for ${asset}"
      cosign verify-blob --bundle "${tmp}/bundle" --certificate-oidc-issuer "$issuer" \
        --certificate-identity-regexp "${wf}/dev\.yml@refs/heads/main\$" "${tmp}/pacwiz" > "${tmp}/cosign.log" 2>&1 ||
        die "the signature does not match: refusing to install"
      ;;
    *)
      # a release signs its SHA256SUMS; the file must be in it
      get "${tmp}/SUMS" "${url%/*}/SHA256SUMS" && get "${tmp}/SUMS.bundle" "${url%/*}/SHA256SUMS.sigstore.json" ||
        die "no signed SHA256SUMS for this release"
      cosign verify-blob --bundle "${tmp}/SUMS.bundle" --certificate-oidc-issuer "$issuer" \
        --certificate-identity-regexp "${wf}/release\.yml@refs/tags/v[0-9]+\.[0-9]+\.[0-9]+\$" "${tmp}/SUMS" > "${tmp}/cosign.log" 2>&1 ||
        die "the signature of SHA256SUMS does not match: refusing to install"
      grep -q "^$(sha "${tmp}/pacwiz")  *\*\{0,1\}$(printf '%s' "$asset" | sed 's/\./\\./g')\$" "${tmp}/SUMS" ||
        die "${asset} is not in the signed SHA256SUMS: refusing to install"
      ;;
  esac
  check="sha256 + signature ok"
}

sha() { if have sha256sum; then sha256sum "$1" | cut -d' ' -f1; else shasum -a 256 "$1" | cut -d' ' -f1; fi; }

say ""
say "  ${I}pacwiz${O} ${D}installer · $os $arch${O}"
say ""
start=$(now)

# no real release yet: the newest build of main (the dev pre-release) is the next best thing.
# The download's 404 cannot tell that from a release without this platform, so GitHub's API is
# asked: a release there means the build is missing (built from its tag below, or an error),
# never dev. Any other failure is an error: a network fault must not swap the release for dev.
rel=0
if [ "$VERSION" = latest ]; then
  code=$(status "$url")
  case ${code:-000} in
    2??) rel=1 ;;
    404)
      api=$(status "https://api.github.com/repos/$REPO/releases/latest")
      case ${api:-000} in
        404)
          url="https://github.com/$REPO/releases/download/dev/$asset"
          say "  ${A}Note:${O} no release yet, so this installs the newest build of main (the dev pre-release)."
          ;;
        2??) rel=1 ;;
        *) die "could not ask GitHub whether there is a release (HTTP ${api:-000})" ;;
      esac
      ;;
    *) die "could not reach ${url} (HTTP ${code:-000})" ;;
  esac
fi
# the dev build's files are replaced on every push, each missing for a few seconds while it is
# swapped: look again for up to 30 seconds before giving up on it
found() {
  n=0
  until head_ok "$1"; do
    n=$((n + 1))
    [ "$n" -gt 3 ] && return 1
    sleep 10
  done
}
if [ -z "${PACWIZ_FROM_SOURCE:-}" ] && found "${url}"; then
  # a build exists: about a second
  # the last Content-Length of the redirects (plain sh: minimal systems may have no awk)
  size=$(headers "${url}" | tr -d '\r' | while read -r k v; do
    case $k in ([Cc][Oo][Nn][Tt][Ee][Nn][Tt]-[Ll][Ee][Nn][Gg][Tt][Hh]:) echo "${v%%[!0-9]*}" ;; esac
  done | tail -n 1)
  size=${size:-0}
  step "Downloading" "${tmp}/dl.log" "${size}" bytes "${tmp}/pacwiz" -- get "${tmp}/pacwiz" "${url}"
  get "${tmp}/sum" "${url}.sha256" || die "no checksum file for ${asset}"
  # the dev build is replaced on every push: the file and its checksum can come from two builds
  # if one lands in between, so a mismatch is fetched once more, both together, before refusing
  if [ "$(cut -d' ' -f1 < "${tmp}/sum")" != "$(sha "${tmp}/pacwiz")" ]; then
    get "${tmp}/pacwiz" "${url}" && get "${tmp}/sum" "${url}.sha256" || die "download failed"
    [ "$(cut -d' ' -f1 < "${tmp}/sum")" = "$(sha "${tmp}/pacwiz")" ] || die "checksum mismatch: refusing to install"
  fi
  signed
  say ""
  printf '  %s%-28s %-10s %s%s\n' "${I}" "File" "Size" "Check" "${O}"
  printf '  %-28s %-10s %s%s%s\n' "${asset}" "$(mb "$(wc -c < "${tmp}/pacwiz" | tr -d ' ')")" "${A}" "${check}" "${O}"
  say ""
  install -m 0755 "${tmp}/pacwiz" "${BIN_DIR}/pacwiz"
elif have cargo; then
  # a local build is not the signed release: it cannot stand in for a pinned version or a
  # required signature
  [ -n "${PACWIZ_REQUIRE_SIGNATURE:-}" ] && die "no signed build for ${asset} to download (PACWIZ_REQUIRE_SIGNATURE is set), and a build from source is not signed"
  case $VERSION in
    latest | dev) ;;
    *) die "no build of pacwiz ${VERSION} for ${asset} to download; building a pinned version from source is not done here" ;;
  esac
  ref=
  if [ "$rel" = 1 ]; then
    # the release's own tag, from where releases/latest redirects to
    ref=$(headers "https://github.com/$REPO/releases/latest" | tr -d '\r' | sed -n 's|^[Ll]ocation: .*/releases/tag/||p' | tail -n 1)
    case $ref in
      *[!0-9A-Za-z.-]*) die "the latest release's tag looks wrong: ${ref}" ;;
      v[0-9]*.[0-9]*.[0-9]*) ;;
      *) die "could not tell the tag of the latest release, so there is nothing safe to build" ;;
    esac
  fi
  if [ -n "$ref" ]; then
    say "  ${D}No build for ${asset} to download, so pacwiz ${ref} is compiled from source (under a minute).${O}"
  else
    say "  ${A}Note:${O} no build for ${asset} to download, so pacwiz is compiled from main, the default branch: unreleased and unsigned (under a minute)."
  fi
  if have git; then
    step "Fetching source" "${tmp}/clone.log" 0 none - -- git clone -q --depth 1 ${ref:+--branch "$ref"} "https://github.com/$REPO" "$tmp/src"
  else
    # no git: the same source as an archive
    mkdir -p "$tmp/src"
    # into $tmp/src (this unpacked into /src, at the root, before)
    fetch_src() { get - "https://codeload.github.com/$REPO/tar.gz/${ref:-HEAD}" | tar -xz -C "$tmp/src" --strip-components=1; }
    step "Fetching source" "${tmp}/clone.log" 0 none - -- fetch_src
  fi
  # crates this machine will compile (the lock file also lists other platforms' crates)
  total=$(cargo tree -q --manifest-path "$tmp/src/core/Cargo.toml" -e normal,build --prefix none 2>/dev/null | sed 's/ (\*)$//' | sort -u | wc -l | tr -d ' ')
  step "Building" "${tmp}/build.log" "${total}" crates - -- cargo build --locked --profile quick --manifest-path "$tmp/src/core/Cargo.toml"
  install -m 0755 "$tmp/src/core/target/quick/pacwiz" "$BIN_DIR/pacwiz"
else
  die "no release for $asset yet, and building from source needs Rust (https://rustup.rs)"
fi
say "  ${A}✓${O} Installed $BIN_DIR/pacwiz ${D}($(($(now) - start))s in all)${O}"

case ":$PATH:" in
  *":$BIN_DIR:"*) on_path=1 ;;
  *) on_path=0 ;;
esac
if [ $on_path = 0 ]; then
  for rc in "$HOME/.zshrc" "$HOME/.bashrc"; do
    [ -f "$rc" ] || continue
    # shellcheck disable=SC2016 # $PATH is meant literally: the shell expands it when the file runs
    grep -qs "$BIN_DIR" "$rc" || printf '\nexport PATH="%s:$PATH"  # pacwiz\n' "$BIN_DIR" >> "$rc"
    say "  ${A}✓${O} Added $BIN_DIR to PATH in $rc"
  done
fi
say ""

# the words (the plate is already engraved above), or the whole banner when it was not
if [ "${ENGRAVED:-0}" = 1 ]; then "$BIN_DIR/pacwiz" banner words; else "$BIN_DIR/pacwiz" banner; fi
# a first install in a real terminal goes straight into setup; scripts and CI do not
# (PACWIZ_NO_SETUP=1 skips it too)
if [ -z "${CI:-}${PACWIZ_NO_SETUP:-}" ] && [ -t 1 ] && (: </dev/tty) 2>/dev/null; then
  say ""
  "$BIN_DIR/pacwiz" setup --if-new </dev/tty || true
fi
say "
Next: ${I}pacwiz${O} to ask; ${I}pacwiz setup${O} picks or changes the model any time."
[ $on_path = 1 ] || say "Open a new terminal first, so ${BIN_DIR} is on your PATH."
