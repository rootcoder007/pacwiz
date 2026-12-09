#!/bin/sh
# The sites list and key injection, end to end with the real sandbox (Linux: bubblewrap, macOS:
# Seatbelt, Windows: AppContainer with the loopback exemption, which this script grants and so
# needs administrator). Needs the network and Python.   sh core/tests/egress.sh PATH/TO/pacwiz
set -u
B=$1
export PACWIZ_HOME="$(mktemp -d)/home"; mkdir -p "$PACWIZ_HOME"; chmod 700 "$PACWIZ_HOME"
printf 'TEST_API_KEY=realvalue-ABCDEFGH123456\n' > "$PACWIZ_HOME/keys.env"; chmod 600 "$PACWIZ_HOME/keys.env"
export PACWIZ_APPROVALS=off PACWIZ_HOSTS=pypi.org,localhost PACWIZ_KEYHOSTS='TEST_API_KEY=httpbin.org'
fail=0
PY=python3; command -v python3 >/dev/null 2>&1 && python3 -c 1 2>/dev/null || PY=python
win=0; case $(uname -s) in MINGW*|MSYS*|CYGWIN*) win=1 ;; esac
if [ $win = 1 ]; then
  # the first sandboxed run makes the pacwiz.sandbox container; then let it reach loopback
  "$B" call run '{"lang":"python","code":"pass"}' >/dev/null 2>&1
  CheckNetIsolation LoopbackExempt -a -n=pacwiz.sandbox >/dev/null || { echo "FAIL loopback exemption (needs administrator)"; exit 1; }
fi
py() { "$B" call run "$($PY -c 'import json,sys; print(json.dumps({"lang":"python","code":sys.argv[1]}))' "$1")"; }
want() { # name, text that must appear, output
  if printf '%s' "$3" | grep -q -- "$2"; then echo "ok   $1"; else echo "FAIL $1: $3"; fail=1; fi
}
want "allowed site" '"text":"200"' "$(py 'import urllib.request as u; print(u.urlopen("https://pypi.org/simple/", timeout=30).status)')"
want "other site refused" 'blocked example.com' "$(py 'import urllib.request as u; u.urlopen("https://example.com/", timeout=30)')"
want "own machine refused" '502' "$(py 'import urllib.request as u
try: u.urlopen("http://localhost/", timeout=30)
except Exception as e: print(e)')"
if [ $win = 1 ]; then echo "skip keys (Windows has no CA bundle file for the sandbox)"; exit $fail; fi
want "code sees a stand-in" 'pacwiz 24 False' "$(py 'import os; v=os.environ.get("TEST_API_KEY",""); print(v[:6], len(v), "realvalue" in v)')"
# httpbin sometimes fails on its own; a failure to reach it is reported, not counted
k=$(py 'import os,urllib.request as u,gzip
r=u.urlopen(u.Request("https://httpbin.org/gzip",headers={"X-K":os.environ["TEST_API_KEY"]}), timeout=30).read()
print("reached:", b"realvalue-ABCDEFGH123456" in gzip.decompress(r))')
# a certificate the sandbox's code refuses is pacwiz's fault, not httpbin's: that fails
case $k in *CERTIFICATE_VERIFY_FAILED*|*"SSL:"*) echo "FAIL real key: the stand-in certificate was refused: $(printf '%s' "$k" | grep -o 'SSL[^>]*' | head -n 1)"; fail=1 ;; esac
case $k in *"reached: True"*) echo "ok   real key reaches its host" ;; *"reached: False"*) echo "FAIL real key: $k"; fail=1 ;; *) echo "skip real key (httpbin unreachable): $(printf '%s' "$k" | head -c 200)" ;; esac
# a request that writes goes without the real key (keys are for reading unless NAME:write)
k=$(py 'import os,urllib.request as u,gzip
r=u.urlopen(u.Request("https://httpbin.org/post",data=b"x",headers={"X-K":os.environ["TEST_API_KEY"]}), timeout=30).read()
print("posted:", b"realvalue-ABCDEFGH123456" in r)')
case $k in *CERTIFICATE_VERIFY_FAILED*|*"SSL:"*) echo "FAIL write check: the stand-in certificate was refused"; fail=1 ;; esac
case $k in *"posted: False"*) echo "ok   a write gets no key" ;; *"posted: True"*) echo "FAIL a write got the key: $k"; fail=1 ;; *) echo "skip write check (httpbin unreachable): $(printf '%s' "$k" | head -c 200)" ;; esac
exit $fail
