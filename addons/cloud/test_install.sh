#!/usr/bin/env bash
# Offline test suite for addons/cloud/install.sh.
set -euo pipefail

script="$(cd "$(dirname "$0")" && pwd)/install.sh"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

sha256_of() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | awk '{print $1}'
    else
        shasum -a 256 "$1" | awk '{print $1}'
    fi
}

failed=0
assert_eq() {
    local name="$1" got="$2" want="$3"
    if [ "$got" != "$want" ]; then
        echo "FAIL $name: got '$got', want '$want'"
        failed=1
    else
        echo "ok   $name"
    fi
}

assert_dry() {
    local name="$1" want_target="$2" want_variant="$3"
    shift 3
    local out
    out="$("$@" "$script" --version v1.1.0 --dry-run)" || { echo "FAIL $name: non-zero exit"; failed=1; return; }
    local got_target got_variant
    got_target="$(printf '%s\n' "$out" | awk -F= '/^target=/{print $2}')"
    got_variant="$(printf '%s\n' "$out" | awk -F= '/^variant=/{print $2}')"
    assert_eq "$name (target)" "$got_target" "$want_target"
    assert_eq "$name (variant)" "$got_variant" "$want_variant"
}

assert_fail() {
    local name="$1" needle="$2"
    shift 2
    local status=0
    "$@" >"$work/out" 2>"$work/err" || status=$?
    if [ "$status" -eq 0 ] || ! grep -qF -- "$needle" "$work/err"; then
        echo "FAIL $name: expected failure naming '$needle' (status=$status)"
        cat "$work/err"
        failed=1
    else
        echo "ok   $name"
    fi
}

assert_dry "Linux x86_64 default" "x86_64-unknown-linux-musl" "headless" env UNAME_S=Linux UNAME_M=x86_64
assert_dry "Linux x86_64 full" "x86_64-unknown-linux-musl" "full" env UNAME_S=Linux UNAME_M=x86_64 PARABOK_VARIANT=full
assert_dry "Linux x86_64 gnu" "x86_64-unknown-linux-gnu" "full" env UNAME_S=Linux UNAME_M=x86_64 PARABOK_LIBC=gnu
assert_dry "Linux aarch64 default" "aarch64-unknown-linux-musl" "headless" env UNAME_S=Linux UNAME_M=aarch64
assert_dry "RPi armv7l default" "armv7-unknown-linux-musleabihf" "headless" env UNAME_S=Linux UNAME_M=armv7l
assert_dry "macOS arm64 default" "aarch64-apple-darwin" "full" env UNAME_S=Darwin UNAME_M=arm64
assert_dry "macOS x86_64 default" "x86_64-apple-darwin" "full" env UNAME_S=Darwin UNAME_M=x86_64

assert_fail "gnu + headless refused" "headless archives are built only" \
    env UNAME_S=Linux UNAME_M=x86_64 "$script" --version v1.1.0 --libc gnu --variant headless --dry-run
assert_fail "unsupported platform refused" "unsupported platform" \
    env UNAME_S=FreeBSD UNAME_M=mips "$script" --version v1.1.0 --dry-run
assert_fail "invalid repo refused" "invalid repository" \
    "$script" --version v1.1.0 --repo "bad repo" --dry-run
assert_fail "invalid version refused" "invalid --version" \
    "$script" --version 1.1.0 --dry-run
assert_fail "invalid libc refused" "invalid --libc" \
    "$script" --version v1.1.0 --libc diet --dry-run
assert_fail "invalid variant refused" "invalid --variant" \
    "$script" --version v1.1.0 --variant tiny --dry-run

# End-to-end local install using a synthetic headless archive.
fixture="$work/fixture"
pkg="parabok-v1.1.0-x86_64-unknown-linux-musl-headless"
mkdir -p "$fixture/$pkg"
cat >"$fixture/$pkg/parabok" <<'EOF'
#!/usr/bin/env bash
if [ "${1:-}" = "--version" ]; then
    echo "parabok 1.1.0"
    exit 0
fi
printf '%s\n' "$*" >"${SETUP_LOG:?}"
EOF
chmod 755 "$fixture/$pkg/parabok"
echo "AGPL-3.0-only" >"$fixture/$pkg/LICENSE"
tar -czf "$fixture/$pkg.tar.gz" -C "$fixture" "$pkg"
digest="$(sha256_of "$fixture/$pkg.tar.gz")"
printf '%s  %s.tar.gz\n' "$digest" "$pkg" >"$fixture/SHA256SUMS"

dest="$work/bin"
SETUP_LOG="$work/setup.log" UNAME_S=Linux UNAME_M=x86_64 \
    "$script" --version v1.1.0 --base-url "file://$fixture" --dir "$dest" --setup grok >/dev/null
[ -x "$dest/parabok" ] || { echo "FAIL installed binary not executable"; failed=1; }
assert_eq "installed version" "$("$dest/parabok" --version)" "parabok 1.1.0"
assert_eq "setup forwarding" "$(cat "$work/setup.log")" "setup grok"

# Tampered archive must fail and leave destination untouched.
tamper="$work/tamper"
dest2="$work/bin2"
mkdir -p "$tamper"
cp "$fixture/SHA256SUMS" "$tamper/SHA256SUMS"
echo "corrupted" >"$tamper/$pkg.tar.gz"
assert_fail "checksum mismatch refused" "checksum mismatch" \
    env UNAME_S=Linux UNAME_M=x86_64 "$script" --version v1.1.0 --base-url "file://$tamper" --dir "$dest2"
if [ -e "$dest2/parabok" ]; then
    echo "FAIL tampered install wrote binary"
    failed=1
fi

# Missing SHA256SUMS entry must fail.
missing="$work/missing"
mkdir -p "$missing"
cp "$fixture/$pkg.tar.gz" "$missing/$pkg.tar.gz"
printf '%064d  other.tar.gz\n' 0 >"$missing/SHA256SUMS"
assert_fail "missing SHA256SUMS entry refused" "missing SHA-256 entry" \
    env UNAME_S=Linux UNAME_M=x86_64 "$script" --version v1.1.0 --base-url "file://$missing" --dir "$dest2"

exit "$failed"
