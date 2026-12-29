#!/usr/bin/env python3
# Renders bucket/parabok.json from SHA256SUMS.
import argparse
import json
import pathlib
import re
import sys

TAG_RE = re.compile(r"^v([0-9]+\.[0-9]+\.[0-9]+)$")
REPO_RE = re.compile(r"^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$")
SHA_RE = re.compile(r"^[0-9a-f]{64}$")
TARGETS = {
    "64bit": "x86_64-pc-windows-msvc",
    "arm64": "aarch64-pc-windows-msvc",
}


def parse_sums(path: pathlib.Path) -> dict[str, str]:
    sums: dict[str, str] = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        parts = line.strip().split()
        if len(parts) < 2:
            continue
        digest, name = parts[0].lower(), parts[1].lstrip("*")
        if not SHA_RE.match(digest):
            raise ValueError(f"invalid SHA-256 digest for {name}: {digest}")
        sums[name] = digest
    return sums


def render(repo: str, tag: str, version: str, sums: dict[str, str]) -> str:
    home = f"https://github.com/{repo}"
    architecture = {}
    auto_architecture = {}
    for arch, target in TARGETS.items():
        asset = f"parabok-{tag}-{target}.zip"
        if asset not in sums:
            raise ValueError(f"missing release asset in SHA256SUMS: {asset}")
        architecture[arch] = {
            "url": f"{home}/releases/download/{tag}/{asset}",
            "hash": sums[asset],
            "extract_dir": f"parabok-{tag}-{target}",
        }
        auto_architecture[arch] = {
            "url": f"{home}/releases/download/v$version/parabok-v$version-{target}.zip",
            "extract_dir": f"parabok-v$version-{target}",
        }
    manifest = {
        "version": version,
        "description": "Records hypotheses, trials and the frontier of an agent's work outside Git",
        "homepage": home,
        "license": "AGPL-3.0-only",
        "architecture": architecture,
        "bin": "parabok.exe",
        "checkver": {"github": home},
        "autoupdate": {
            "architecture": auto_architecture,
            "hash": {"url": f"{home}/releases/download/v$version/SHA256SUMS"},
        },
    }
    return json.dumps(manifest, indent=4) + "\n"


def main() -> int:
    parser = argparse.ArgumentParser(description="Render bucket/parabok.json from SHA256SUMS.")
    parser.add_argument("--repo", default="samuraisatoshi/parabok")
    parser.add_argument("--tag", required=True)
    parser.add_argument("--sums", required=True)
    parser.add_argument("--out", required=True)
    args = parser.parse_args()

    tag = args.tag.strip()
    match = TAG_RE.match(tag)
    if not match:
        sys.stderr.write(f"Error: '{tag}' is not a stable vX.Y.Z tag; release candidates never reach the bucket\n")
        return 1
    if not REPO_RE.match(args.repo.strip()):
        sys.stderr.write(f"Error: invalid GitHub repository '{args.repo}'\n")
        return 1
    out = pathlib.Path(args.out)
    if out.is_symlink():
        sys.stderr.write(f"Error: output must not be a symlink: {out}\n")
        return 1
    try:
        text = render(args.repo.strip(), tag, match.group(1), parse_sums(pathlib.Path(args.sums)))
    except ValueError as exc:
        sys.stderr.write(f"Error: {exc}\n")
        return 1
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(text, encoding="utf-8")
    print(f"[render-manifest] wrote {out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

