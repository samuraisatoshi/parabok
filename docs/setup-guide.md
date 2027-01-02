# Setup Guide & Platform Fixes

[English](setup-guide.md) · [Português](setup-guide.pt-BR.md)

This guide covers full installation details, post-install verification, building from source, and common fixes for platform-specific environment issues.

For a quick overview of what Parabok does, see the [README](../README.md). To connect an AI coding agent via MCP after installing, continue to the [MCP & Harness Setup Guide](mcp-harnesses.md).

## 1. Verify your installation

Run these checks right after installing on any platform:

```bash
parabok --version
parabok capabilities
parabok assistant --part indice
```

Inside a project folder where you have initialized Parabok (`parabok init`), run a read-only health check:

```bash
parabok doctor
```

Expected result:
- `parabok --version` prints the installed version without warnings.
- `parabok capabilities` prints valid JSON listing `tools`, `transports`, and `features` (note `"headless"` on headless builds without `web`/`tui`).
- `parabok doctor` checks repository integrity without modifying any file.

## 2. macOS (Apple Silicon & Intel)

### Recommended install (Homebrew)

```bash
brew tap samuraisatoshi/tap
brew install samuraisatoshi/tap/parabok
```

Update later:

```bash
brew update && brew upgrade samuraisatoshi/tap/parabok
```

### Common macOS fixes

| Symptom | Cause | Fix |
| --- | --- | --- |
| `parabok: command not found` after Homebrew install | Homebrew bin dir missing from `PATH` | Apple Silicon: add `eval "$(/opt/homebrew/bin/brew shellenv)"` to `~/.zprofile`. Intel: `/usr/local/bin`. Open a new terminal. |
| `"parabok" cannot be opened because the developer cannot be verified` | Gatekeeper quarantine flag on a manually downloaded `.tar.gz` | Run `xattr -d com.apple.quarantine "$(command -v parabok)"` (or install via Homebrew). |
| Wrong architecture (`Bad CPU type` or Rosetta mismatch) | Intel binary on Apple Silicon or vice versa | Inspect with `file "$(command -v parabok)"`; reinstall the matching `aarch64-apple-darwin` or `x86_64-apple-darwin` archive. |
| Old version still runs after upgrade | Multiple installs (`~/.local/bin`, Homebrew, Conda) | Run `which -a parabok` and remove the stale copy or adjust `PATH` order. |

## 3. Linux (`x86_64`, `aarch64`, Raspberry Pi `armv7`)

### Recommended zero-sudo install (`install.sh`)

```bash
curl -fsSL https://github.com/samuraisatoshi/parabok/releases/latest/download/install.sh | bash
```

By default on Linux, `install.sh` picks the static `musl` **headless** build (no web UI or TUI). To include `parabok web` and `parabok tui`:

```bash
curl -fsSL https://github.com/samuraisatoshi/parabok/releases/latest/download/install.sh | \
  bash -s -- --variant full
```

To verify a manually downloaded release archive against `SHA256SUMS`:

```bash
sha256sum --ignore-missing -c SHA256SUMS
```

### Common Linux fixes

| Symptom | Cause | Fix |
| --- | --- | --- |
| `version 'GLIBC_2.35' not found` | Using a `gnu` archive on an older distro (e.g., Debian 11 / Ubuntu 20.04 / CentOS 7) | Reinstall with `--libc musl` (or download the `*-unknown-linux-musl*` static archive, which has zero `glibc` dependency). |
| `parabok: command not found` after `install.sh` | `~/.local/bin` not on `PATH` | Add `export PATH="$HOME/.local/bin:$PATH"` to `~/.bashrc` or `~/.zshrc` and reload your shell. |
| `parabok web` or `parabok tui` is unavailable | Installed the `headless` build | Confirm `"headless"` appears in `parabok capabilities`; reinstall with `--variant full`. |
| Permission denied when executing binary | Archive extracted without executable bit | Run `chmod +x ~/.local/bin/parabok`. |
| Raspberry Pi 32-bit OS fails to execute `aarch64` binary | 32-bit userland (`armv7l`) | Use `install.sh` (auto-detects) or download `armv7-unknown-linux-musleabihf`. |

For containers, Kubernetes sidecars, and cloud-agent VMs, see [Cloud-Agent VMs, Containers & Raspberry Pi](cloud-agents.md).

## 4. Windows (`x86_64` & `arm64`)

### Recommended install (Scoop)

```powershell
scoop bucket add samuraisatoshi https://github.com/samuraisatoshi/scoop-bucket
scoop install samuraisatoshi/parabok
```

Update later:

```powershell
scoop update parabok
```

### Common Windows fixes

| Symptom | Cause | Fix |
| --- | --- | --- |
| Scoop blocked by script execution policy | Default restricted PowerShell policy | Run `Set-ExecutionPolicy -ExecutionPolicy RemoteSigned -Scope CurrentUser`, then retry Scoop install. |
| `parabok` not recognized right after `scoop install` | Existing terminal has stale `PATH` | Close and reopen PowerShell / Windows Terminal (or VS Code integrated terminal). |
| SmartScreen / Defender prompt on manual `.zip` | Standalone unsigned binary downloaded in browser | Right-click the `.zip` → **Properties** → check **Unblock** before extracting, or install via Scoop. |
| Unexpected line-ending diffs in Git checkouts | `core.autocrlf=true` altering LF files | Use `git config --global core.autocrlf false` (or repo `.gitattributes`) when comparing cross-platform hypotheses. |
| POSIX executable bit not preserved | NTFS lacks Unix executable mode bits | Expected behavior: Parabok falls back to non-executable `0o100644` on Windows. |

## 5. Conda & Pixi

### Install from `prefix.dev` (`samuraisatoshi/tap`)

```bash
conda install -c https://prefix.dev/samuraisatoshi/tap -c conda-forge parabok
```

Or install globally with Pixi:

```bash
pixi global install -c https://prefix.dev/samuraisatoshi/tap -c conda-forge parabok
```

<sub>Upstream `conda-forge` status: [`conda-forge/staged-recipes#36472`](https://github.com/conda-forge/staged-recipes/pull/36472) (*under review*). Once merged, `conda install -c conda-forge parabok` will work without the `prefix.dev` channel.</sub>

### Common Conda / Pixi fixes

| Symptom | Cause | Fix |
| --- | --- | --- |
| Package not found in channel | Missing `-c https://prefix.dev/samuraisatoshi/tap` or stale cache | Pass both `-c https://prefix.dev/samuraisatoshi/tap -c conda-forge`, or clear cache with `conda clean --index-cache`. |
| Wrong `parabok` runs inside Conda env | Another binary (`~/.local/bin` or Homebrew) shadows the active env | Run `which -a parabok` (Linux/macOS) or `where parabok` (Windows) and verify the active env's `bin/` or `Scripts\` appears first. |
| Building a `.conda` package locally | Waiting on upstream channel or testing custom target | See [`addons/conda/README.md`](../addons/conda/README.md) for `rattler-build` instructions. |

## 6. Building from source (Rust)

Requires Rust **1.89 or newer** (`rustup update stable`):

```bash
git clone https://github.com/samuraisatoshi/parabok.git
cd parabok
# Full binary (CLI + MCP + TUI + Web)
cargo build --release --locked -p parabok-cli
# Headless binary (CLI + MCP only; no Web or TUI)
cargo build --release --locked -p parabok-cli --no-default-features
install -m 755 target/release/parabok ~/.local/bin/parabok
```

## 7. Runtime environment issues (all platforms)

### `shared_folder` warning
If `.parabok/` sits inside a cloud-synced folder (Dropbox, OneDrive, iCloud Drive, Google Drive) or network filesystem (NFS/SMB), every command emits a `shared_folder` warning. Synced folders can corrupt concurrent SQLite writes and object logs.

**Fix:** move the repository to a local disk path (for example `~/projects/my-repo`) and keep `.parabok/` out of synced folders.

### `store_busy` lock timeout
Parabok takes a file lock on the local object log during writes. If another command or hung MCP server holds the lock past the timeout, commands fail with `store_busy`.

**Fix:** wait for concurrent writes to finish, check for stale background `parabok` processes, and run `parabok doctor` once clear.

### Output language (locale)
Human-readable output (`--format text` and `parabok assistant`) follows `LC_ALL`, then `LC_MESSAGES`, then `LANG` (falling back to English). JSON status values (`on_frontier`, `superseded`, `rejected`, `unmeasured`) never change with locale.

```bash
LC_ALL=en_US.UTF-8 parabok --format text frontier
LC_ALL=pt_BR.UTF-8 parabok --format text frontier
```

## Next steps

- Connect your coding agent: **[MCP & Harness Setup Guide](mcp-harnesses.md)**
- Learn natural-language workflows: **[Best Practices & NLP Prompt Playbook](best-practices.md)**
- Walk through CLI cases A/B/C: **[CLI Walkthrough & Worked Cases](walkthrough.md)**
