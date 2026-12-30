#!/usr/bin/env python3
# Renders Formula/parabok.rb from SHA256SUMS.
import argparse
import pathlib
import re
import sys

TAG_RE = re.compile(r"^v([0-9]+\.[0-9]+\.[0-9]+)$")
REPO_RE = re.compile(r"^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$")
SHA_RE = re.compile(r"^[0-9a-f]{64}$")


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


def require(sums: dict[str, str], asset: str) -> str:
    if asset not in sums:
        raise ValueError(f"missing release asset in SHA256SUMS: {asset}")
    return sums[asset]


def render(repo: str, tag: str, version: str, sums: dict[str, str]) -> str:
    base = f"https://github.com/{repo}/releases/download/{tag}"

    def asset(target: str) -> str:
        return f"parabok-{tag}-{target}.tar.gz"

    mac_arm = asset("aarch64-apple-darwin")
    mac_x64 = asset("x86_64-apple-darwin")
    lin_arm = asset("aarch64-unknown-linux-gnu")
    lin_x64 = asset("x86_64-unknown-linux-gnu")
    return f'''class Parabok < Formula
  desc "Records hypotheses, trials and the frontier of an agent's work outside Git"
  homepage "https://github.com/{repo}"
  version "{version}"
  license "AGPL-3.0-only"

  on_macos do
    if Hardware::CPU.arm?
      url "{base}/{mac_arm}"
      sha256 "{require(sums, mac_arm)}"
    else
      url "{base}/{mac_x64}"
      sha256 "{require(sums, mac_x64)}"
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "{base}/{lin_arm}"
      sha256 "{require(sums, lin_arm)}"
    else
      url "{base}/{lin_x64}"
      sha256 "{require(sums, lin_x64)}"
    end
  end

  def install
    bin.install "parabok"
    prefix.install "LICENSE"
    prefix.install "NOTICE" if File.exist?("NOTICE")
    prefix.install "THIRD-PARTY-NOTICES" if File.exist?("THIRD-PARTY-NOTICES")
  end

  test do
    output = shell_output("#{{bin}}/parabok --version")
    assert_match version.to_s, output
  end
end
'''


def main() -> int:
    parser = argparse.ArgumentParser(description="Render Formula/parabok.rb from SHA256SUMS.")
    parser.add_argument("--repo", default="samuraisatoshi/parabok")
    parser.add_argument("--tag", required=True)
    parser.add_argument("--sums", required=True)
    parser.add_argument("--out", required=True)
    args = parser.parse_args()

    tag = args.tag.strip()
    match = TAG_RE.match(tag)
    if not match:
        sys.stderr.write(f"Error: '{tag}' is not a stable vX.Y.Z tag; release candidates never reach the tap\n")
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
    print(f"[render-formula] wrote {out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
