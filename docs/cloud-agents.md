# Cloud-Agent VMs, Containers, and Raspberry Pi

Parabok ships static `musl` Linux builds and a **headless** runtime-only binary (`--no-default-features`: no web server, no web UI, no TUI) built specifically for ephemeral cloud-agent VMs, containers, and Raspberry Pi devices.

## Which build to pick

| Environment | Recommended artifact / channel | Notes |
| :--- | :--- | :--- |
| Cloud-agent VMs (Linux `x86_64`) | `parabok-<tag>-x86_64-unknown-linux-musl-headless.tar.gz` | Static, zero `glibc`, no web/TUI |
| Cloud-agent VMs & RPi 64-bit (`aarch64`) | `parabok-<tag>-aarch64-unknown-linux-musl-headless.tar.gz` | Static, zero `glibc`, Pi 3/4/5/Zero 2 W 64-bit |
| Raspberry Pi 32-bit OS (`armv7`) | `parabok-<tag>-armv7-unknown-linux-musleabihf-headless.tar.gz` | Static, zero `glibc`, smoke-tested via `qemu-arm-static` |
| Containers / K8s / Cursor Builds | `ghcr.io/samuraisatoshi/parabok:<tag>` (`linux/amd64`, `linux/arm64`) | `FROM scratch` image packaging the headless static binary |
| Standard Linux with `web` + `tui` | `*-unknown-linux-gnu` (glibc >= 2.35) or `*-unknown-linux-musl` | Full interactive + HTTP MCP + CLI binary |
| macOS (Apple Silicon / Intel) | `brew install samuraisatoshi/tap/parabok` or `.tar.gz` | Full binary |
| Windows (`x86_64` / `arm64`) | `scoop install samuraisatoshi/parabok` or `.zip` | Full binary, both `64bit` and `arm64` |

Headless builds advertise `"headless"` in `parabok capabilities` features, omit the `web` and `tui` CLI subcommands, and keep MCP refusal of `web`/`tui` intact (`unknown_tool`, `reason: "cli_only"`).

## Zero-sudo verified installer (`install.sh`)

Every GitHub Release includes `install.sh`. It auto-detects OS/architecture, defaults to `musl` + `headless` on Linux, verifies `SHA256SUMS`, and installs into `~/.local/bin` without `sudo`:

```bash
curl -fsSL https://github.com/samuraisatoshi/parabok/releases/latest/download/install.sh | bash
```

Pass flags to pin a version, install the full binary, or auto-configure an agent harness:

```bash
curl -fsSL https://github.com/samuraisatoshi/parabok/releases/latest/download/install.sh | \
  bash -s -- --version v1.2.0 --setup grok
```

Useful options: `--variant headless|full`, `--libc musl|gnu`, `--dir <path>`, `--setup <claude-code|opencode|antigravity|cursor|grok|codex|all>`, `--transport stdio|http`, `--url <url>`, and `--dry-run`.

## Multi-arch OCI image (`FROM scratch`)

Stable releases push `ghcr.io/samuraisatoshi/parabok:<tag>` and `:latest` (`linux/amd64` and `linux/arm64`) containing only `/parabok` (headless static `musl`), `/LICENSE`, `/NOTICE`, and `/THIRD-PARTY-NOTICES`:

```dockerfile
COPY --from=ghcr.io/samuraisatoshi/parabok:latest /parabok /usr/local/bin/parabok
```

## Recipes by cloud agent

### Google Gemini / Antigravity Cloud
```bash
curl -fsSL https://github.com/samuraisatoshi/parabok/releases/latest/download/install.sh | \
  bash -s -- --setup antigravity
export PATH="$HOME/.local/bin:$PATH"
```

### xAI Grok / GrokBot (Landlock / seccomp)
Parabok CLI and `parabok mcp` (stdio) require zero outbound network access and write only inside `<repo>/.parabok/`, so they run cleanly under Grok `workspace` and `strict` sandbox profiles:
```bash
curl -fsSL https://github.com/samuraisatoshi/parabok/releases/latest/download/install.sh | \
  bash -s -- --setup grok
```

### Claude Code Web / Cloud
```bash
curl -fsSL https://github.com/samuraisatoshi/parabok/releases/latest/download/install.sh | \
  bash -s -- --setup claude-code
```

### OpenAI Codex Cloud (setup phase before egress restriction)
Run during environment setup while network egress is open:
```bash
curl -fsSL https://github.com/samuraisatoshi/parabok/releases/latest/download/install.sh | \
  bash -s -- --setup codex
```

### Cursor Cloud Agents
Add to the build Dockerfile used by `.cursor/environment.json`:
```dockerfile
COPY --from=ghcr.io/samuraisatoshi/parabok:latest /parabok /usr/local/bin/parabok
```
Then run `parabok setup cursor` in the workspace (or commit `.cursor/mcp.json`).

### GitHub Copilot Coding Agent (`copilot-setup-steps.yml`)
```yaml
- name: Install Parabok (headless)
  run: |
    curl -fsSL https://github.com/samuraisatoshi/parabok/releases/latest/download/install.sh | bash
    echo "$HOME/.local/bin" >> "$GITHUB_PATH"
```

### Kubernetes MCP HTTP sidecar
```yaml
image: ghcr.io/samuraisatoshi/parabok:latest
args: ["mcp", "--http", "0.0.0.0:6589", "--allow-remote", "--bearer-env", "PARABOK_TOKEN"]
env:
  - name: PARABOK_TOKEN
    valueFrom:
      secretKeyRef:
        name: parabok-mcp
        key: token
ports:
  - containerPort: 6589
```

### Raspberry Pi (64-bit & 32-bit OS)
```bash
curl -fsSL https://github.com/samuraisatoshi/parabok/releases/latest/download/install.sh | bash
```
`install.sh` picks `aarch64-unknown-linux-musl-headless` on 64-bit Raspberry Pi OS and `armv7-unknown-linux-musleabihf-headless` on 32-bit OS. Pass `--variant full` if you also want `parabok web` and `parabok tui`.

## Building headless from source

```bash
cargo build --release --locked -p parabok-cli --no-default-features
```
