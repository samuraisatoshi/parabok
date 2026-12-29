#!/usr/bin/env bash
# Tests release-checksums.sh on a throwaway dist directory.
set -euo pipefail

script="$(cd "$(dirname "$0")/.." && pwd)/release-checksums.sh"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
tag=v0.2.0
targets="x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu x86_64-unknown-linux-musl aarch64-unknown-linux-musl armv7-unknown-linux-musleabihf x86_64-unknown-linux-musl-headless aarch64-unknown-linux-musl-headless armv7-unknown-linux-musleabihf-headless aarch64-apple-darwin x86_64-apple-darwin x86_64-pc-windows-msvc aarch64-pc-windows-msvc"

fill() { # dir targets
  mkdir -p "$1"
  for t in $2; do
    ext=tar.gz
    [[ "$t" == *-windows-* ]] && ext=zip
    echo "$t" >"$1/parabok-$tag-$t.$ext"
  done
}

without() { # targets drop
  local out=""
  for t in $1; do
    [[ "$t" == "$2" ]] && continue
    out="$out $t"
  done
  echo "${out# }"
}

failed=0
check() { # name expected(ok|fail) needle dir [env...]
  local name="$1" expected="$2" needle="$3" dir="$4" status=0
  "$script" "$dir" "$tag" >"$work/out" 2>"$work/err" || status=$?
  if [[ "$expected" == ok && $status -ne 0 ]]; then
    echo "FAIL $name: expected ok"; cat "$work/err"; failed=1
  elif [[ "$expected" == fail ]] && { [[ $status -eq 0 ]] || ! grep -qF -- "$needle" "$work/err"; }; then
    echo "FAIL $name: expected failure naming '$needle'"; cat "$work/err"; failed=1
  else
    echo "ok   $name"
  fi
}

fill "$work/all" "$targets"
check "twelve archives" ok "" "$work/all"
[[ "$(wc -l <"$work/all/SHA256SUMS" | tr -d ' ')" == 12 ]] || { echo "FAIL twelve lines"; failed=1; }
(cd "$work/all" && sha256sum -c SHA256SUMS >/dev/null) || { echo "FAIL sha256sum -c"; failed=1; }

fill "$work/missing" "$(without "$targets" x86_64-apple-darwin)"
check "missing macOS x86_64" fail "parabok-$tag-x86_64-apple-darwin.tar.gz" "$work/missing"

fill "$work/nowin" "$(without "$targets" x86_64-pc-windows-msvc)"
check "missing Windows x86_64 zip" fail "parabok-$tag-x86_64-pc-windows-msvc.zip" "$work/nowin"

fill "$work/nowinarm" "$(without "$targets" aarch64-pc-windows-msvc)"
check "missing Windows ARM64 zip" fail "parabok-$tag-aarch64-pc-windows-msvc.zip" "$work/nowinarm"

fill "$work/nomuslarm" "$(without "$targets" aarch64-unknown-linux-musl)"
check "missing Linux ARM64 musl" fail "parabok-$tag-aarch64-unknown-linux-musl.tar.gz" "$work/nomuslarm"

fill "$work/noarmv7" "$(without "$targets" armv7-unknown-linux-musleabihf)"
check "missing RPi armv7 musl" fail "parabok-$tag-armv7-unknown-linux-musleabihf.tar.gz" "$work/noarmv7"

fill "$work/noheadless" "$(without "$targets" x86_64-unknown-linux-musl-headless)"
check "missing Linux x86_64 musl headless" fail "parabok-$tag-x86_64-unknown-linux-musl-headless.tar.gz" "$work/noheadless"

fill "$work/empty" "$targets"
: >"$work/empty/parabok-$tag-aarch64-apple-darwin.tar.gz"
check "empty archive" fail "aarch64-apple-darwin" "$work/empty"

exit "$failed"
