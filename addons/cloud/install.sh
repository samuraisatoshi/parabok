#!/usr/bin/env bash
# Zero-sudo SHA-256 verified installer for cloud-agent VMs, containers, and Raspberry Pi.
set -euo pipefail

VERSION="${PARABOK_VERSION:-latest}"
INSTALL_DIR="${PARABOK_INSTALL_DIR:-${HOME}/.local/bin}"
REPO="${PARABOK_REPO:-samuraisatoshi/parabok}"
TARGET="${PARABOK_TARGET:-}"
LIBC="${PARABOK_LIBC:-musl}"
VARIANT="${PARABOK_VARIANT:-}"
BASE_URL="${PARABOK_BASE_URL:-}"
SETUP_RUNNER=""
SETUP_TRANSPORT=""
SETUP_URL=""
DRY_RUN=false

usage() {
    cat <<'EOF'
Usage: install.sh [options]

Options:
  --version <vX.Y.Z|latest>   Release tag to install (env: PARABOK_VERSION, default: latest)
  --dir <path>                Install directory (env: PARABOK_INSTALL_DIR, default: ~/.local/bin)
  --repo <owner/name>         GitHub repository (env: PARABOK_REPO, default: samuraisatoshi/parabok)
  --target <triple>           Explicit Rust target triple (env: PARABOK_TARGET)
  --libc <musl|gnu>           Linux C library preference (env: PARABOK_LIBC, default: musl)
  --variant <headless|full>   Binary variant (env: PARABOK_VARIANT, default: headless on Linux musl)
  --setup <runner>            Run `parabok setup <runner>` after install
  --transport <stdio|http>    Forward --transport to `parabok setup`
  --url <url>                 Forward --url to `parabok setup`
  --base-url <url>            Download directly from <base-url>/<asset> (mirrors/tests)
  --dry-run                   Print resolved URLs and exit without downloading
  --help                      Show this help text
EOF
}

fail() {
    echo "parabok install: $*" >&2
    exit 1
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --version) [ "$#" -ge 2 ] || fail "--version requires a value"; VERSION="$2"; shift 2 ;;
        --dir) [ "$#" -ge 2 ] || fail "--dir requires a value"; INSTALL_DIR="$2"; shift 2 ;;
        --repo) [ "$#" -ge 2 ] || fail "--repo requires a value"; REPO="$2"; shift 2 ;;
        --target) [ "$#" -ge 2 ] || fail "--target requires a value"; TARGET="$2"; shift 2 ;;
        --libc) [ "$#" -ge 2 ] || fail "--libc requires a value"; LIBC="$2"; shift 2 ;;
        --variant) [ "$#" -ge 2 ] || fail "--variant requires a value"; VARIANT="$2"; shift 2 ;;
        --setup) [ "$#" -ge 2 ] || fail "--setup requires a value"; SETUP_RUNNER="$2"; shift 2 ;;
        --transport) [ "$#" -ge 2 ] || fail "--transport requires a value"; SETUP_TRANSPORT="$2"; shift 2 ;;
        --url) [ "$#" -ge 2 ] || fail "--url requires a value"; SETUP_URL="$2"; shift 2 ;;
        --base-url) [ "$#" -ge 2 ] || fail "--base-url requires a value"; BASE_URL="$2"; shift 2 ;;
        --dry-run) DRY_RUN=true; shift ;;
        --help|-h) usage; exit 0 ;;
        *) fail "unknown option: $1" ;;
    esac
done

case "$REPO" in
    *[!A-Za-z0-9_./-]*|*/*/*|"") fail "invalid repository: $REPO" ;;
    */*) ;;
    *) fail "invalid repository: $REPO" ;;
esac

case "$LIBC" in
    musl|gnu) ;;
    *) fail "invalid --libc value '$LIBC' (expected musl or gnu)" ;;
esac

if [ -n "$VARIANT" ]; then
    case "$VARIANT" in
        headless|full) ;;
        *) fail "invalid --variant value '$VARIANT' (expected headless or full)" ;;
    esac
fi

if [ "$VERSION" != "latest" ]; then
    if ! printf '%s\n' "$VERSION" | grep -Eq '^v[0-9]+\.[0-9]+\.[0-9]+(-rc[0-9]+)?$'; then
        fail "invalid --version tag '$VERSION' (expected vX.Y.Z, vX.Y.Z-rcN, or latest)"
    fi
fi

detect_target() {
    local os arch
    os="${UNAME_S:-$(uname -s)}"
    arch="${UNAME_M:-$(uname -m)}"
    case "$os:$arch" in
        Linux:x86_64|Linux:amd64) echo "x86_64-unknown-linux-${LIBC}" ;;
        Linux:aarch64|Linux:arm64) echo "aarch64-unknown-linux-${LIBC}" ;;
        Linux:armv7*) echo "armv7-unknown-linux-musleabihf" ;;
        Darwin:arm64|Darwin:aarch64) echo "aarch64-apple-darwin" ;;
        Darwin:x86_64) echo "x86_64-apple-darwin" ;;
        *) fail "unsupported platform '${os}/${arch}'; supported: Linux (x86_64, aarch64, armv7), macOS (arm64, x86_64)" ;;
    esac
}

if [ -z "$TARGET" ]; then
    TARGET="$(detect_target)"
fi

is_musl_target() {
    case "$TARGET" in
        *-unknown-linux-musl*) return 0 ;;
        *) return 1 ;;
    esac
}

if [ -z "$VARIANT" ]; then
    if is_musl_target; then
        VARIANT="headless"
    else
        VARIANT="full"
    fi
elif [ "$VARIANT" = "headless" ] && ! is_musl_target; then
    fail "headless archives are built only for Linux static musl targets, not '$TARGET'"
fi

fetch_url() {
    local url="$1" dest="$2"
    if command -v curl >/dev/null 2>&1; then
        curl -fsSL "$url" -o "$dest"
    elif command -v wget >/dev/null 2>&1; then
        wget -qO "$dest" "$url"
    else
        fail "neither curl nor wget is available"
    fi
}

resolve_latest_tag() {
    local effective=""
    if command -v curl >/dev/null 2>&1; then
        effective="$(curl -fsSLI -o /dev/null -w '%{url_effective}' "https://github.com/${REPO}/releases/latest")" || fail "failed to resolve latest release tag"
    elif command -v wget >/dev/null 2>&1; then
        effective="$(wget --server-response --max-redirect=5 -qO /dev/null "https://github.com/${REPO}/releases/latest" 2>&1 | awk '/^  Location: /{loc=$2} END{print loc}' | tr -d '\r')" || fail "failed to resolve latest release tag"
    else
        fail "neither curl nor wget is available"
    fi
    local tag="${effective##*/}"
    tag="${tag%/}"
    if ! printf '%s\n' "$tag" | grep -Eq '^v[0-9]+\.[0-9]+\.[0-9]+$'; then
        fail "resolved invalid release tag '$tag' from '$effective'"
    fi
    echo "$tag"
}

if [ "$VERSION" = "latest" ]; then
    if [ -n "$BASE_URL" ]; then
        fail "--version must be explicit when --base-url is set"
    fi
    if [ "$DRY_RUN" = true ]; then
        TAG="latest"
    else
        TAG="$(resolve_latest_tag)"
    fi
else
    TAG="$VERSION"
fi

if [ "$VARIANT" = "headless" ]; then
    NAME="parabok-${TAG}-${TARGET}-headless"
else
    NAME="parabok-${TAG}-${TARGET}"
fi
ARCHIVE="${NAME}.tar.gz"

if [ -n "$BASE_URL" ]; then
    BASE="${BASE_URL%/}"
else
    BASE="https://github.com/${REPO}/releases/download/${TAG}"
fi
ARCHIVE_URL="${BASE}/${ARCHIVE}"
SUMS_URL="${BASE}/SHA256SUMS"

if [ "$DRY_RUN" = true ]; then
    printf 'target=%s\nvariant=%s\narchive=%s\nversion=%s\narchive_url=%s\nsums_url=%s\ninstall_dir=%s\n' \
        "$TARGET" "$VARIANT" "$ARCHIVE" "$TAG" "$ARCHIVE_URL" "$SUMS_URL" "$INSTALL_DIR"
    exit 0
fi

sha256_file() {
    local file="$1"
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$file" | awk '{print $1}'
    elif command -v shasum >/dev/null 2>&1; then
        shasum -a 256 "$file" | awk '{print $1}'
    else
        fail "neither sha256sum nor shasum is available"
    fi
}

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

fetch_url "$SUMS_URL" "$tmp/SHA256SUMS"
fetch_url "$ARCHIVE_URL" "$tmp/$ARCHIVE"

expected="$(awk -v name="$ARCHIVE" '{f=$2; sub(/^\*/, "", f); if (f == name) {print tolower($1); exit}}' "$tmp/SHA256SUMS")"
[ -n "$expected" ] || fail "missing SHA-256 entry for $ARCHIVE in SHA256SUMS"
printf '%s\n' "$expected" | grep -Eq '^[0-9a-f]{64}$' || fail "invalid SHA-256 digest '$expected' for $ARCHIVE"

actual="$(sha256_file "$tmp/$ARCHIVE" | tr '[:upper:]' '[:lower:]')"
[ "$actual" = "$expected" ] || fail "checksum mismatch for $ARCHIVE (expected $expected, got $actual)"

tar -xzf "$tmp/$ARCHIVE" -C "$tmp"
[ -f "$tmp/$NAME/parabok" ] || fail "binary missing in archive: $NAME/parabok"

mkdir -p "$INSTALL_DIR"
cp "$tmp/$NAME/parabok" "$INSTALL_DIR/.parabok.tmp.$$"
chmod 755 "$INSTALL_DIR/.parabok.tmp.$$"
mv -f "$INSTALL_DIR/.parabok.tmp.$$" "$INSTALL_DIR/parabok"
echo "installed $INSTALL_DIR/parabok ($TAG, $TARGET, $VARIANT)"

if [ -n "$SETUP_RUNNER" ]; then
    setup_args=(setup "$SETUP_RUNNER")
    [ -n "$SETUP_TRANSPORT" ] && setup_args+=(--transport "$SETUP_TRANSPORT")
    [ -n "$SETUP_URL" ] && setup_args+=(--url "$SETUP_URL")
    "$INSTALL_DIR/parabok" "${setup_args[@]}"
fi
