#!/usr/bin/env python3
"""Generate and verify THIRD-PARTY-NOTICES from Cargo.lock via cargo metadata."""

import argparse
import hashlib
import json
import pathlib
import re
import subprocess
import sys

COMPATIBLE_SPDX = frozenset({
    "MIT",
    "MIT-0",
    "Apache-2.0",
    "Apache-2.0 WITH LLVM-exception",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "ISC",
    "Zlib",
    "Unlicense",
    "0BSD",
    "CC0-1.0",
    "BSL-1.0",
    "WTFPL",
    "Unicode-3.0",
    "Unicode-DFS-2016",
    "MPL-2.0",
    "LGPL-2.1-or-later",
    "LGPL-3.0-or-later",
    "GPL-3.0-or-later",
    "AGPL-3.0-only",
    "AGPL-3.0-or-later",
})

LICENSE_PREFIXES = ("LICENSE", "COPYING", "UNLICENSE")
NOTICE_PREFIX = "NOTICE"

TOKEN_RE = re.compile(
    r"\(|\)|\bAND\b|\bOR\b|/|Apache-2\.0\s+WITH\s+LLVM-exception|[^\s()/]+"
)


def tokenize_spdx(expr: str) -> list[str]:
    return [tok for tok in TOKEN_RE.findall(expr.strip()) if tok]


class SpdxParser:
    def __init__(self, tokens: list[str]) -> None:
        self.tokens = tokens
        self.pos = 0

    def peek(self) -> str | None:
        return self.tokens[self.pos] if self.pos < len(self.tokens) else None

    def consume(self) -> str:
        tok = self.tokens[self.pos]
        self.pos += 1
        return tok

    def parse_or(self) -> bool:
        val = self.parse_and()
        while self.peek() in ("OR", "/"):
            self.consume()
            rhs = self.parse_and()
            val = val or rhs
        return val

    def parse_and(self) -> bool:
        val = self.parse_primary()
        while self.peek() == "AND":
            self.consume()
            rhs = self.parse_primary()
            val = val and rhs
        return val

    def parse_primary(self) -> bool:
        tok = self.peek()
        if tok is None:
            raise ValueError("unexpected end of SPDX expression")
        if tok == "(":
            self.consume()
            val = self.parse_or()
            if self.peek() != ")":
                raise ValueError("unclosed parenthesis in SPDX expression")
            self.consume()
            return val
        self.consume()
        normalized = " ".join(tok.split())
        return normalized in COMPATIBLE_SPDX


def is_agpl_compatible(expr: str | None) -> tuple[bool, str]:
    if not expr or not expr.strip():
        return False, "missing SPDX license expression"
    tokens = tokenize_spdx(expr)
    if not tokens:
        return False, "empty SPDX license expression"
    parser = SpdxParser(tokens)
    try:
        ok = parser.parse_or()
        if parser.pos != len(tokens):
            return False, f"unexpected trailing token {tokens[parser.pos]!r} in {expr!r}"
    except ValueError as exc:
        return False, f"{exc}: {expr!r}"
    if not ok:
        return False, f"no AGPL-3.0-only compatible option in {expr!r}"
    return True, "ok"


def normalize_text(raw: str) -> str:
    lines = [line.rstrip() for line in raw.replace("\r\n", "\n").replace("\r", "\n").splitlines()]
    return "\n".join(lines).strip() + "\n"


def load_metadata() -> dict:
    proc = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--locked"],
        capture_output=True,
        text=True,
        check=False,
    )
    if proc.returncode != 0:
        sys.stderr.write(f"Error running cargo metadata: {proc.stderr}\n")
        sys.exit(1)
    return json.loads(proc.stdout)


def render_notices() -> tuple[str, int, int, int]:
    meta = load_metadata()
    ws_ids = set(meta["workspace_members"])
    crates = [p for p in meta["packages"] if p["id"] not in ws_ids]
    crates.sort(key=lambda p: (p["name"].lower(), p["version"]))

    missing_dirs: list[str] = []
    incompatible: list[str] = []
    notice_entries: list[tuple[str, str, str, str]] = []
    license_groups: dict[str, dict] = {}

    for pkg in crates:
        name = pkg["name"]
        version = pkg["version"]
        label = f"{name}@{version}"
        spdx = pkg.get("license")
        ok, reason = is_agpl_compatible(spdx)
        if not ok:
            incompatible.append(f"  - {label}: {reason}")
        crate_dir = pathlib.Path(pkg["manifest_path"]).parent
        if not crate_dir.is_dir():
            missing_dirs.append(f"  - {label}: {crate_dir}")
            continue
        files = sorted(f for f in crate_dir.iterdir() if f.is_file())
        for f in files:
            upper = f.name.upper()
            if upper.startswith(NOTICE_PREFIX):
                content = normalize_text(f.read_text(encoding="utf-8", errors="replace"))
                notice_entries.append((name, version, f.name, content))
            elif upper.startswith(LICENSE_PREFIXES):
                content = normalize_text(f.read_text(encoding="utf-8", errors="replace"))
                digest = hashlib.sha256(content.encode("utf-8")).hexdigest()
                if digest not in license_groups:
                    license_groups[digest] = {"crates": [], "text": content}
                if label not in license_groups[digest]["crates"]:
                    license_groups[digest]["crates"].append(label)

    if missing_dirs:
        sys.stderr.write("Error: missing crate directories (run `cargo fetch --locked` first):\n")
        sys.stderr.write("\n".join(missing_dirs) + "\n")
        sys.exit(1)

    if incompatible:
        sys.stderr.write("Error: incompatible or missing SPDX licenses for AGPL-3.0-only:\n")
        sys.stderr.write("\n".join(incompatible) + "\n")
        sys.exit(1)

    groups = sorted(
        license_groups.values(),
        key=lambda g: (g["crates"][0].lower(), g["crates"]),
    )

    out: list[str] = []
    out.append("THIRD-PARTY-NOTICES")
    out.append("===================")
    out.append("")
    out.append(
        "Parabok is 100% open source under the GNU Affero General Public License v3.0"
    )
    out.append("(SPDX-License-Identifier: AGPL-3.0-only). See LICENSE and NOTICE.")
    out.append("")
    out.append(
        "This file consolidates copyright notices, upstream NOTICE files, and license"
    )
    out.append(
        "texts for third-party open-source components statically linked into or bundled"
    )
    out.append(
        "with Parabok binary releases, archives, and container images."
    )
    out.append("")
    out.append("Generated deterministically by .github/scripts/generate-third-party-notices.py")
    out.append("from Cargo.lock.")
    out.append("")
    out.append("------------------------------------------------------------------------------")
    out.append("1. Non-Cargo Bundled / Statically Linked Components")
    out.append("------------------------------------------------------------------------------")
    out.append("")
    out.append("- SQLite (bundled via rusqlite / libsqlite3-sys)")
    out.append("  License: Public Domain")
    out.append("  Source:  https://www.sqlite.org/copyright.html")
    out.append("")
    out.append("- Rust Standard Library (std, core, alloc)")
    out.append("  License: MIT OR Apache-2.0 (with LLVM-exception)")
    out.append("  Authors: The Rust Project Developers")
    out.append("  Source:  https://github.com/rust-lang/rust")
    out.append("")
    out.append("- musl libc (statically linked in Linux musl / -headless builds and OCI image)")
    out.append("  License: MIT")
    out.append("  Source:  https://musl.libc.org/")
    out.append("  Copyright (c) 2005-2020 Rich Felker, et al.")
    out.append("  Distributed under the standard MIT License terms (see Section 4).")
    out.append("")
    out.append("------------------------------------------------------------------------------")
    out.append(f"2. Rust Crate Inventory (Cargo.lock) — {len(crates)} external crates")
    out.append("------------------------------------------------------------------------------")
    out.append("")
    for pkg in crates:
        repo = pkg.get("repository") or pkg.get("homepage") or "-"
        lic = pkg.get("license") or "-"
        out.append(f"- {pkg['name']}@{pkg['version']} | {lic} | {repo}")
    out.append("")
    out.append("------------------------------------------------------------------------------")
    out.append(f"3. Upstream NOTICE Files ({len(notice_entries)})")
    out.append("------------------------------------------------------------------------------")
    out.append("")
    for name, version, fname, content in notice_entries:
        out.append(f"=== {name}@{version} ({fname}) ===")
        out.append(content.rstrip("\n"))
        out.append("")
    out.append("------------------------------------------------------------------------------")
    out.append(
        f"4. Third-Party License & Copyright Texts ({len(groups)} unique texts)"
    )
    out.append("------------------------------------------------------------------------------")
    out.append("")
    for idx, group in enumerate(groups, start=1):
        out.append(f"=== [{idx}] {', '.join(group['crates'])} ===")
        out.append(group["text"].rstrip("\n"))
        out.append("")

    rendered = "\n".join(out).rstrip("\n") + "\n"
    return rendered, len(crates), len(notice_entries), len(groups)


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Generate or verify THIRD-PARTY-NOTICES from Cargo.lock."
    )
    parser.add_argument(
        "--output",
        default="THIRD-PARTY-NOTICES",
        help="Path to write or verify (default: THIRD-PARTY-NOTICES)",
    )
    parser.add_argument(
        "--check",
        action="store_true",
        help="Exit non-zero if the output file does not match the generated text.",
    )
    args = parser.parse_args()

    target = pathlib.Path(args.output)
    rendered, n_crates, n_notices, n_groups = render_notices()

    if args.check:
        if not target.is_file():
            sys.stderr.write(
                f"Error: {target} is missing. Run "
                "python3 .github/scripts/generate-third-party-notices.py\n"
            )
            return 1
        existing = target.read_text(encoding="utf-8")
        if existing != rendered:
            sys.stderr.write(
                f"Error: {target} is out of date with Cargo.lock. Run "
                "python3 .github/scripts/generate-third-party-notices.py\n"
            )
            return 1
        print(
            f"[third-party-notices] OK: {target} up to date "
            f"({n_crates} crates, {n_notices} notices, {n_groups} unique license texts)"
        )
        return 0

    target.write_text(rendered, encoding="utf-8")
    print(
        f"[third-party-notices] wrote {target} "
        f"({n_crates} crates, {n_notices} notices, {n_groups} unique license texts, "
        f"{len(rendered.encode('utf-8'))} bytes)"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
