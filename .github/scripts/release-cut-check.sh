#!/usr/bin/env bash
# Gate the rc cut from next: obsidian-vault/12-Scope-Docs/CD-PRBK-29-release-train.md
set -euo pipefail

version="${VERSION:?VERSION is required}"
branch="rc/v${version}"

fail() {
    echo "release cut: $*" >&2
    exit 1
}

[[ "$version" =~ ^[0-9]+\.[0-9]+\.0$ ]] ||
    fail "version $version is not X.Y.0; patch releases come from stable/vX.Y"

cargo_version="$(awk -F'"' '/^version = /{print $2; exit}' Cargo.toml)"
[ "$cargo_version" = "$version" ] ||
    fail "Cargo.toml version $cargo_version on next does not equal $version"

[ -s "docs/releases/v${version}.md" ] ||
    fail "missing release notes docs/releases/v${version}.md on next"

! git ls-remote --exit-code --heads origin "$branch" >/dev/null 2>&1 ||
    fail "$branch already exists"
! git ls-remote --exit-code --tags origin "refs/tags/v${version}" >/dev/null 2>&1 ||
    fail "tag v${version} already exists"
