#!/usr/bin/env python3
# Tests render-manifest.py against the bucket audit rules.
import json
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import unittest

SCRIPT = pathlib.Path(__file__).with_name("render-manifest.py")
TAG = "v0.2.0"
ZIP_X64 = f"parabok-{TAG}-x86_64-pc-windows-msvc.zip"
ZIP_ARM64 = f"parabok-{TAG}-aarch64-pc-windows-msvc.zip"
DIGEST_X64 = f"{7:064x}"
DIGEST_ARM64 = f"{8:064x}"


class RenderManifest(unittest.TestCase):
    def setUp(self) -> None:
        self.dir = pathlib.Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.dir)

    def sums(self, with_x64=True, with_arm64=True, extra="") -> pathlib.Path:
        lines = [f"{1:064x}  parabok-{TAG}-x86_64-unknown-linux-gnu.tar.gz"]
        if with_x64:
            lines.append(f"{DIGEST_X64}  {ZIP_X64}")
        if with_arm64:
            lines.append(f"{DIGEST_ARM64}  {ZIP_ARM64}")
        path = self.dir / "SHA256SUMS"
        path.write_text("\n".join(lines) + "\n" + extra, encoding="utf-8")
        return path

    def run_script(self, sums: pathlib.Path, tag: str = TAG, repo: str = "samuraisatoshi/parabok"):
        out = self.dir / "bucket" / "parabok.json"
        proc = subprocess.run(
            [sys.executable, str(SCRIPT), "--repo", repo, "--tag", tag, "--sums", str(sums), "--out", str(out)],
            capture_output=True,
            text=True,
        )
        return proc, out

    def test_renders_both_windows_zips_with_their_digests(self) -> None:
        proc, out = self.run_script(self.sums())
        self.assertEqual(proc.returncode, 0, proc.stderr)
        manifest = json.loads(out.read_text(encoding="utf-8"))
        self.assertEqual(manifest["version"], "0.2.0")
        self.assertEqual(manifest["bin"], "parabok.exe")
        x64 = manifest["architecture"]["64bit"]
        self.assertEqual(x64["url"], f"https://github.com/samuraisatoshi/parabok/releases/download/{TAG}/{ZIP_X64}")
        self.assertEqual(x64["hash"], DIGEST_X64)
        self.assertEqual(x64["extract_dir"], f"parabok-{TAG}-x86_64-pc-windows-msvc")
        arm = manifest["architecture"]["arm64"]
        self.assertEqual(arm["url"], f"https://github.com/samuraisatoshi/parabok/releases/download/{TAG}/{ZIP_ARM64}")
        self.assertEqual(arm["hash"], DIGEST_ARM64)
        self.assertEqual(arm["extract_dir"], f"parabok-{TAG}-aarch64-pc-windows-msvc")

    def test_autoupdate_mirrors_the_release_layout(self) -> None:
        proc, out = self.run_script(self.sums())
        self.assertEqual(proc.returncode, 0, proc.stderr)
        auto = json.loads(out.read_text(encoding="utf-8"))["autoupdate"]
        x64 = auto["architecture"]["64bit"]
        self.assertTrue(x64["url"].endswith("/v$version/parabok-v$version-x86_64-pc-windows-msvc.zip"))
        self.assertEqual(x64["extract_dir"], "parabok-v$version-x86_64-pc-windows-msvc")
        arm = auto["architecture"]["arm64"]
        self.assertTrue(arm["url"].endswith("/v$version/parabok-v$version-aarch64-pc-windows-msvc.zip"))
        self.assertEqual(arm["extract_dir"], "parabok-v$version-aarch64-pc-windows-msvc")
        self.assertTrue(auto["hash"]["url"].endswith("/v$version/SHA256SUMS"))

    def test_passes_the_bucket_audit_rules(self) -> None:
        proc, out = self.run_script(self.sums())
        self.assertEqual(proc.returncode, 0, proc.stderr)
        text = out.read_text(encoding="utf-8")
        for url in re.findall(r'"url":\s*"([^"]+)"', text):
            self.assertTrue(url.startswith("https://github.com/samuraisatoshi/"), url)
        parsed = json.loads(text)
        for arch in ("64bit", "arm64"):
            self.assertRegex(parsed["architecture"][arch]["hash"], r"^[0-9a-f]{64}$")
        for field in ("installer", "uninstaller", "pre_install", "post_install", "pre_uninstall", "post_uninstall"):
            self.assertNotIn(field, text)

    def test_missing_x64_zip_fails_with_a_named_error_and_writes_nothing(self) -> None:
        proc, out = self.run_script(self.sums(with_x64=False))
        self.assertNotEqual(proc.returncode, 0)
        self.assertIn(ZIP_X64, proc.stderr)
        self.assertFalse(out.exists())

    def test_missing_arm64_zip_fails_with_a_named_error_and_writes_nothing(self) -> None:
        proc, out = self.run_script(self.sums(with_arm64=False))
        self.assertNotEqual(proc.returncode, 0)
        self.assertIn(ZIP_ARM64, proc.stderr)
        self.assertFalse(out.exists())

    def test_release_candidate_tag_is_refused(self) -> None:
        proc, out = self.run_script(self.sums(), tag="v0.2.0-rc1")
        self.assertNotEqual(proc.returncode, 0)
        self.assertIn("release candidates never reach the bucket", proc.stderr)
        self.assertFalse(out.exists())

    def test_invalid_digest_is_refused(self) -> None:
        proc, _ = self.run_script(self.sums(extra="notahash  parabok-v0.2.0-extra.zip\n"))
        self.assertNotEqual(proc.returncode, 0)
        self.assertIn("invalid SHA-256 digest", proc.stderr)

    def test_invalid_repo_is_refused(self) -> None:
        proc, _ = self.run_script(self.sums(), repo="bad repo")
        self.assertNotEqual(proc.returncode, 0)
        self.assertIn("invalid GitHub repository", proc.stderr)

    def test_symlink_output_is_refused(self) -> None:
        out = self.dir / "bucket" / "parabok.json"
        out.parent.mkdir()
        out.symlink_to(self.dir / "elsewhere")
        proc, _ = self.run_script(self.sums())
        self.assertNotEqual(proc.returncode, 0)
        self.assertIn("must not be a symlink", proc.stderr)


if __name__ == "__main__":
    unittest.main()

