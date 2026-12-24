#!/usr/bin/env python3
# Tests render-formula.py against the tap audit rules: obsidian-vault/12-Scope-Docs/CD-PRBK-27-homebrew-tap.md
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import unittest

SCRIPT = pathlib.Path(__file__).with_name("render-formula.py")
TAG = "v0.2.0"
TARGETS = [
    "aarch64-apple-darwin",
    "x86_64-apple-darwin",
    "aarch64-unknown-linux-gnu",
    "x86_64-unknown-linux-gnu",
]


def digest(seed: int) -> str:
    return f"{seed:064x}"


class RenderFormula(unittest.TestCase):
    def setUp(self) -> None:
        self.dir = pathlib.Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.dir)

    def sums(self, targets=TARGETS, extra="") -> pathlib.Path:
        lines = [f"{digest(i + 1)}  parabok-{TAG}-{t}.tar.gz" for i, t in enumerate(targets)]
        path = self.dir / "SHA256SUMS"
        path.write_text("\n".join(lines) + "\n" + extra, encoding="utf-8")
        return path

    def run_script(self, sums: pathlib.Path, tag: str = TAG, repo: str = "samuraisatoshi/parabok"):
        out = self.dir / "Formula" / "parabok.rb"
        proc = subprocess.run(
            [sys.executable, str(SCRIPT), "--repo", repo, "--tag", tag, "--sums", str(sums), "--out", str(out)],
            capture_output=True,
            text=True,
        )
        return proc, out

    def test_renders_all_four_targets_with_their_digests(self) -> None:
        proc, out = self.run_script(self.sums())
        self.assertEqual(proc.returncode, 0, proc.stderr)
        text = out.read_text(encoding="utf-8")
        for i, target in enumerate(TARGETS):
            url = f"https://github.com/samuraisatoshi/parabok/releases/download/{TAG}/parabok-{TAG}-{target}.tar.gz"
            self.assertIn(f'url "{url}"\n      sha256 "{digest(i + 1)}"', text)
        self.assertIn('version "0.2.0"', text)
        self.assertIn("class Parabok < Formula", text)
        self.assertIn('shell_output("#{bin}/parabok --version")', text)

    def test_passes_the_tap_audit_rules(self) -> None:
        proc, out = self.run_script(self.sums())
        self.assertEqual(proc.returncode, 0, proc.stderr)
        text = out.read_text(encoding="utf-8")
        for url in re.findall(r'url\s+"([^"]+)"', text):
            self.assertTrue(url.startswith("https://github.com/samuraisatoshi/"), url)
        digests = re.findall(r'sha256\s+"([^"]+)"', text)
        self.assertEqual(len(digests), 4)
        for d in digests:
            self.assertRegex(d, r"^[0-9a-f]{64}$")
        for bad in ('system "curl', "system 'curl", "`", "%x(", "eval("):
            self.assertNotIn(bad, text)

    def test_passes_ruby_syntax_check(self) -> None:
        ruby = shutil.which("ruby")
        if ruby is None:
            self.skipTest("ruby is not installed")
        proc, out = self.run_script(self.sums())
        self.assertEqual(proc.returncode, 0, proc.stderr)
        check = subprocess.run([ruby, "-c", str(out)], capture_output=True, text=True)
        self.assertEqual(check.returncode, 0, check.stderr)

    def test_missing_asset_fails_with_a_named_error_and_writes_nothing(self) -> None:
        proc, out = self.run_script(self.sums(TARGETS[:3]))
        self.assertNotEqual(proc.returncode, 0)
        self.assertIn(f"parabok-{TAG}-x86_64-unknown-linux-gnu.tar.gz", proc.stderr)
        self.assertFalse(out.exists())

    def test_release_candidate_tag_is_refused(self) -> None:
        proc, out = self.run_script(self.sums(), tag="v0.2.0-rc1")
        self.assertNotEqual(proc.returncode, 0)
        self.assertIn("release candidates never reach the tap", proc.stderr)
        self.assertFalse(out.exists())

    def test_invalid_digest_is_refused(self) -> None:
        proc, _ = self.run_script(self.sums(extra="notahash  parabok-v0.2.0-extra.tar.gz\n"))
        self.assertNotEqual(proc.returncode, 0)
        self.assertIn("invalid SHA-256 digest", proc.stderr)

    def test_invalid_repo_is_refused(self) -> None:
        proc, _ = self.run_script(self.sums(), repo="bad repo")
        self.assertNotEqual(proc.returncode, 0)
        self.assertIn("invalid GitHub repository", proc.stderr)


if __name__ == "__main__":
    unittest.main()
