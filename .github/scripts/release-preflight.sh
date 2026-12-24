#!/usr/bin/env bash
# Gate a release tag before any build: obsidian-vault/12-Scope-Docs/CD-PRBK-29-release-train.md
set -euo pipefail

tag="${TAG:-${GITHUB_REF_NAME:?GITHUB_REF_NAME is required}}"
out="${GITHUB_OUTPUT:-/dev/stdout}"

fail() {
    echo "release preflight: $*" >&2
    exit 1
}

version="${tag#v}"
base="${version%%-rc*}"
if ! [[ "$base" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    fail "tag $tag is not vX.Y.Z or vX.Y.Z-rcN"
fi
if [ "$base" = "$version" ]; then
    prerelease=false
elif [[ "$version" =~ ^${base}-rc[0-9]+$ ]]; then
    prerelease=true
else
    fail "tag $tag is not vX.Y.Z or vX.Y.Z-rcN"
fi

cargo_version="$(awk -F'"' '/^version = /{print $2; exit}' Cargo.toml)"
[ "$cargo_version" = "$base" ] ||
    fail "Cargo.toml version $cargo_version does not match tag base $base"

notes="docs/releases/v${base}.md"
[ -s "$notes" ] || fail "missing release notes $notes"

git fetch --no-tags origin '+refs/heads/*:refs/remotes/origin/*'
sha="${GITHUB_SHA:-$(git rev-parse HEAD)}"
major_minor="${base%.*}"
if [ "$prerelease" = true ]; then
    git merge-base --is-ancestor "$sha" "origin/rc/v${base}" ||
        fail "$tag is not reachable from origin/rc/v${base}"
else
    git merge-base --is-ancestor "$sha" origin/main ||
        git merge-base --is-ancestor "$sha" "origin/stable/v${major_minor}" ||
        fail "$tag is reachable from neither origin/main nor origin/stable/v${major_minor}"
fi

{
    echo "notes=$notes"
    echo "prerelease=$prerelease"
} >> "$out"
