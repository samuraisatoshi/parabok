#!/usr/bin/env bash
# Writes SHA256SUMS for a release and refuses a missing target.
set -euo pipefail

dir="${1:?usage: release-checksums.sh <dist-dir> <tag>}"
tag="${2:?usage: release-checksums.sh <dist-dir> <tag>}"
targets="${TARGETS:-x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu x86_64-unknown-linux-musl aarch64-unknown-linux-musl armv7-unknown-linux-musleabihf x86_64-unknown-linux-musl-headless aarch64-unknown-linux-musl-headless armv7-unknown-linux-musleabihf-headless aarch64-apple-darwin x86_64-apple-darwin x86_64-pc-windows-msvc aarch64-pc-windows-msvc}"

cd "$dir"
for target in $targets; do
    ext=tar.gz
    [[ "$target" == *-windows-* ]] && ext=zip
    archive="parabok-${tag}-${target}.${ext}"
    [ -s "$archive" ] || {
        echo "release checksums: missing archive $archive" >&2
        exit 1
    }
done
sha256sum parabok-*.tar.gz parabok-*.zip >SHA256SUMS
sha256sum -c SHA256SUMS
