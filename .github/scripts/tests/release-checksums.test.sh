#!/usr/bin/env bash
# Tests release-checksums.sh on a throwaway dist directory. Rules: CD-PRBK-27 scope doc.
set -euo pipefail

script="$(cd "$(dirname "$0")/.." && pwd)/release-checksums.sh"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
tag=v0.2.0
targets="x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu aarch64-apple-darwin x86_64-apple-darwin x86_64-pc-windows-msvc"

fill() { # dir targets
  mkdir -p "$1"
  for t in $2; do
    ext=tar.gz
    [[ "$t" == *-windows-* ]] && ext=zip
    echo "$t" >"$1/parabok-$tag-$t.$ext"
  done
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
check "five archives" ok "" "$work/all"
[[ "$(wc -l <"$work/all/SHA256SUMS" | tr -d ' ')" == 5 ]] || { echo "FAIL five lines"; failed=1; }
(cd "$work/all" && sha256sum -c SHA256SUMS >/dev/null) || { echo "FAIL sha256sum -c"; failed=1; }

fill "$work/missing" "x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu aarch64-apple-darwin x86_64-pc-windows-msvc"
check "missing macOS x86_64" fail "parabok-$tag-x86_64-apple-darwin.tar.gz" "$work/missing"

fill "$work/nowin" "x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu aarch64-apple-darwin x86_64-apple-darwin"
check "missing Windows zip" fail "parabok-$tag-x86_64-pc-windows-msvc.zip" "$work/nowin"

fill "$work/empty" "$targets"
: >"$work/empty/parabok-$tag-aarch64-apple-darwin.tar.gz"
check "empty archive" fail "aarch64-apple-darwin" "$work/empty"

exit "$failed"
