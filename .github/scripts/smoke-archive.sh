#!/usr/bin/env bash
# Unpacks a release archive and runs its binary: obsidian-vault/12-Scope-Docs/CD-PRBK-27-homebrew-tap.md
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
[ -f "$bin" ] || fail "binary is missing from the archive: $bin"
got="$("$bin" --version | tr -d '\r')"
[ "$got" = "$want" ] || fail "expected '$want', got '$got'"
rm -rf "$out"
echo "smoke test passed: $got"
