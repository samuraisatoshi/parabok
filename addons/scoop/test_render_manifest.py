#!/usr/bin/env python3
# Tests render-manifest.py against the bucket audit rules: obsidian-vault/12-Scope-Docs/CD-PRBK-28-scoop-bucket.md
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
ZIP = f"parabok-{TAG}-x86_64-pc-windows-msvc.zip"
DIGEST = f"{7:064x}"


class RenderManifest(unittest.TestCase):
    def setUp(self) -> None:
        self.dir = pathlib.Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.dir)

    def sums(self, with_zip=True, extra="") -> pathlib.Path:
        lines = [f"{1:064x}  parabok-{TAG}-x86_64-unknown-linux-gnu.tar.gz"]
        if with_zip:
            lines.append(f"{DIGEST}  {ZIP}")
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

    def test_renders_the_windows_zip_with_its_digest(self) -> None:
        proc, out = self.run_script(self.sums())
        self.assertEqual(proc.returncode, 0, proc.stderr)
        manifest = json.loads(out.read_text(encoding="utf-8"))
        arch = manifest["architecture"]["64bit"]
        self.assertEqual(manifest["version"], "0.2.0")
        self.assertEqual(arch["url"], f"https://github.com/samuraisatoshi/parabok/releases/download/{TAG}/{ZIP}")
        self.assertEqual(arch["hash"], DIGEST)
        self.assertEqual(arch["extract_dir"], f"parabok-{TAG}-x86_64-pc-windows-msvc")
        self.assertEqual(manifest["bin"], "parabok.exe")

    def test_autoupdate_mirrors_the_release_layout(self) -> None:
        proc, out = self.run_script(self.sums())
        self.assertEqual(proc.returncode, 0, proc.stderr)
        auto = json.loads(out.read_text(encoding="utf-8"))["autoupdate"]
        arch = auto["architecture"]["64bit"]
        self.assertTrue(arch["url"].endswith("/v$version/parabok-v$version-x86_64-pc-windows-msvc.zip"))
        self.assertEqual(arch["extract_dir"], "parabok-v$version-x86_64-pc-windows-msvc")
        self.assertTrue(auto["hash"]["url"].endswith("/v$version/SHA256SUMS"))

    def test_passes_the_bucket_audit_rules(self) -> None:
        proc, out = self.run_script(self.sums())
        self.assertEqual(proc.returncode, 0, proc.stderr)
        text = out.read_text(encoding="utf-8")
        for url in re.findall(r'"url":\s*"([^"]+)"', text):
            self.assertTrue(url.startswith("https://github.com/samuraisatoshi/"), url)
        self.assertRegex(json.loads(text)["architecture"]["64bit"]["hash"], r"^[0-9a-f]{64}$")
        for field in ("installer", "uninstaller", "pre_install", "post_install", "pre_uninstall", "post_uninstall"):
            self.assertNotIn(field, text)

    def test_missing_zip_fails_with_a_named_error_and_writes_nothing(self) -> None:
        proc, out = self.run_script(self.sums(with_zip=False))
        self.assertNotEqual(proc.returncode, 0)
        self.assertIn(ZIP, proc.stderr)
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

