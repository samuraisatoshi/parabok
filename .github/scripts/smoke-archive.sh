#!/usr/bin/env bash
# Unpacks a release archive and runs its binary.
set -euo pipefail

tag="${1:?usage: smoke-archive.sh <tag> <target>}"
target="${2:?usage: smoke-archive.sh <tag> <target>}"
name="parabok-${tag}-${target}"
version="${tag#v}"
want="parabok ${version%%-rc*}"
out=smoke-out

fail() {
    echo "smoke test: $*" >&2
    exit 1
}

rm -rf "$out"
mkdir "$out"
case "$target" in
*windows*)
    pwsh -NoProfile -Command "Expand-Archive -Path '$name.zip' -DestinationPath '$out'"
    bin="$out/$name/parabok.exe"
    ;;
*)
    tar -xzf "$name.tar.gz" -C "$out"
    bin="$out/$name/parabok"
    [ -x "$bin" ] || fail "$bin is not executable"
    ;;
esac

[ -f "$out/$name/LICENSE" ] || fail "LICENSE is missing from the archive"
[ -f "$out/$name/NOTICE" ] || fail "NOTICE is missing from the archive"
[ -f "$out/$name/THIRD-PARTY-NOTICES" ] || fail "THIRD-PARTY-NOTICES is missing from the archive"
[ -f "$bin" ] || fail "binary is missing from the archive: $bin"
if [ -n "${SMOKE_RUNNER:-}" ]; then
    got="$("$SMOKE_RUNNER" "$bin" --version | tr -d '\r')"
else
    got="$("$bin" --version | tr -d '\r')"
fi
[ "$got" = "$want" ] || fail "expected '$want', got '$got'"

case "$target" in
*-headless)
    if [ -n "${SMOKE_RUNNER:-}" ]; then
        caps="$("$SMOKE_RUNNER" "$bin" capabilities | tr -d '\r')"
        if "$SMOKE_RUNNER" "$bin" web --help >/dev/null 2>&1; then
            fail "headless binary must not expose web subcommand"
        fi
    else
        caps="$("$bin" capabilities | tr -d '\r')"
        if "$bin" web --help >/dev/null 2>&1; then
            fail "headless binary must not expose web subcommand"
        fi
    fi
    printf '%s\n' "$caps" | grep -qF '"headless"' || fail "headless binary missing headless capability"
    ;;
esac
rm -rf "$out"
echo "smoke test passed: $got"
