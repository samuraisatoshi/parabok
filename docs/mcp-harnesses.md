# MCP & Harness Setup Guide (Global vs. Project & Leak Prevention)

[English](mcp-harnesses.md) · [Português](mcp-harnesses.pt-BR.md)

This guide shows how to connect **Parabok** to all six supported AI coding harnesses — both **per-project** and **globally** — and how to prevent cross-workspace leaks.

Once connected, users do **not** need to remember tool names: prompt naturally with **`mcp parabok <request>`** (see [Best Practices & NLP Prompt Playbook](best-practices.md)).

## 1. Global vs. per-project MCP: which should you pick?

| Scope | Where it lives | Best for | Leak risk |
| --- | --- | --- | --- |
| **Per-project (recommended default)** | Config inside each repository (e.g., `.mcp.json`, `.cursor/mcp.json`) | Teams, multi-repo work, strict isolation | **Lowest** — each project binds its own session and directory. |
| **Global (user-level)** | Home config (e.g., `~/.cursor/mcp.json`, `~/.codex/config.toml`) | Solo convenience across many repos | **Higher if misconfigured** — relies on MCP `roots` or explicit `repo` on every call. |

> **Rule of thumb:** prefer **per-project** setup when running multiple agents or working in unrelated repos. If you choose **global** setup, never pin `PARABOK_REPO` in the global configuration (see [Section 4](#4-preventing-cross-workspace-leaks)).

## 2. Automatic project-level setup (`parabok setup`)

Parabok can configure any supported harness idempotently at the **project level**, verifying the binary and MCP contract before writing:

```bash
# Preview without writing any file
parabok setup claude-code --dry-run

# Configure a single harness (stdio, default)
parabok setup <claude-code|cursor|codex|antigravity|grok|opencode>

# Configure all six harnesses in the current project
parabok setup all

# Optional: custom binary path or Streamable HTTP sidecar
parabok setup cursor --command /path/to/parabok
parabok setup claude-code --transport http --url http://127.0.0.1:6589/mcp
```

Safety guarantees of `parabok setup`:
- Existing foreign MCP server entries and keys are always preserved.
- In `.codex/config.toml`, Parabok writes strictly inside `# BEGIN PARABOK-MCP MANAGED` / `# END PARABOK-MCP MANAGED` so neighboring managed blocks stay untouched.
- Non-plain JSON (comments/trailing commas), OpenCode `mcp.servers` nesting, or unmanaged `[mcp_servers.parabok]` TOML blocks are refused without modifying the file.

`parabok setup` is CLI-only (for a person); it is intentionally unavailable as an MCP tool.

## 3. Manual how-to by harness (project & global)

For the exact wire specification, see [MCP Transport and Workspace Contract](contracts/mcp-transport-and-workspace-contract.md).

### 3.1 Claude Code
- **Project file:** `.mcp.json` (run `parabok setup claude-code`)
- **Global (user) file:** `~/.claude.json` (or use `claude mcp add --scope user parabok -- parabok mcp`)

Stdio entry (`mcpServers.parabok`):
```json
{
  "mcpServers": {
    "parabok": {
      "type": "stdio",
      "command": "parabok",
      "args": ["mcp"]
    }
  }
}
```

Streamable HTTP entry:
```json
{
  "mcpServers": {
    "parabok": {
      "type": "http",
      "url": "http://127.0.0.1:6589/mcp"
    }
  }
}
```

### 3.2 Cursor
- **Project file:** `.cursor/mcp.json` (run `parabok setup cursor`)
- **Global (user) file:** `~/.cursor/mcp.json`

Stdio entry:
```json
{
  "mcpServers": {
    "parabok": {
      "command": "parabok",
      "args": ["mcp"]
    }
  }
}
```

Streamable HTTP entry:
```json
{
  "mcpServers": {
    "parabok": {
      "type": "http",
      "url": "http://127.0.0.1:6589/mcp"
    }
  }
}
```

### 3.3 OpenAI Codex
- **Project file:** `.codex/config.toml` (run `parabok setup codex`)
- **Global (user) file:** `~/.codex/config.toml`

Stdio managed block:
```toml
# BEGIN PARABOK-MCP MANAGED
[mcp_servers.parabok]
command = "parabok"
args = ["mcp"]
# END PARABOK-MCP MANAGED
```

Streamable HTTP managed block:
```toml
# BEGIN PARABOK-MCP MANAGED
[mcp_servers.parabok]
url = "http://127.0.0.1:6589/mcp"
# END PARABOK-MCP MANAGED
```

### 3.4 Google Antigravity
- **Project file:** `.agents/plugins/parabok/mcp_config.json` + `plugin.json` (run `parabok setup antigravity`)
- **Global (user) file:** user-level Antigravity MCP config (`mcp_config.json`) using the same `mcpServers.parabok` object

Stdio entry:
```json
{
  "mcpServers": {
    "parabok": {
      "command": "parabok",
      "args": ["mcp"]
    }
  }
}
```

Streamable HTTP entry:
```json
{
  "mcpServers": {
    "parabok": {
      "serverUrl": "http://127.0.0.1:6589/mcp"
    }
  }
}
```

### 3.5 xAI Grok / GrokBot
- **Project file:** `.grok/mcp.json` (run `parabok setup grok`)
- **Global (user) file:** `~/.grok/mcp.json`

Stdio entry:
```json
{
  "mcpServers": {
    "parabok": {
      "command": "parabok",
      "args": ["mcp"]
    }
  }
}
```

Streamable HTTP entry:
```json
{
  "mcpServers": {
    "parabok": {
      "type": "http",
      "url": "http://127.0.0.1:6589/mcp"
    }
  }
}
```

### 3.6 OpenCode
- **Project file:** `opencode.json` (run `parabok setup opencode`)
- **Global (user) file:** `~/.config/opencode/opencode.json`

Stdio entry (`mcp.parabok` — note: **never** nest under `mcp.servers`):
```json
{
  "mcp": {
    "parabok": {
      "type": "local",
      "command": ["parabok", "mcp"]
    }
  }
}
```

Streamable HTTP entry:
```json
{
  "mcp": {
    "parabok": {
      "type": "remote",
      "url": "http://127.0.0.1:6589/mcp",
      "enabled": true
    }
  }
}
```

## 4. Preventing cross-workspace leaks

Parabok resolves which repository store (`.parabok/graph.sqlite`) to read or write using this strict precedence order:

1. **Explicit `repo` argument** on a tool call (or `?repo=<percent-encoded-path>` on resource URIs).
2. **Client-declared MCP `roots`** (when unambiguous single root; refreshes on `notifications/roots/list_changed`).
3. **`PARABOK_REPO` environment variable.**
4. **Upward `.parabok/graph.sqlite` scan** starting from the server's current working directory (`cwd`).

### What NOT to do

| Anti-pattern | Why it leaks or breaks isolation | Do this instead |
| --- | --- | --- |
| Setting `PARABOK_REPO=/path/to/repo-a` in a **global** harness config or `~/.zshrc` / `~/.bashrc` | Silently forces **every** project session to read and write `repo-a`'s hypothesis store. | Omit `PARABOK_REPO` from global configs; use per-project configs or MCP `roots`. |
| Running `parabok init` inside `$HOME` or a parent folder like `~/projects/` | Upward discovery finds the parent `.parabok/` from any child directory without its own store, mixing unrelated projects together. | Run `parabok init` only inside each individual repository root. |
| Sharing one global `stdio` MCP process across multiple repos when the client does **not** advertise `roots` | Calls without `repo` fall back to the server's launch `cwd` instead of the active project. | Use per-project config, or pass explicit `repo` / use a harness that supports MCP `roots`. |
| Putting `.parabok/` inside a cloud-synced folder (iCloud, Dropbox, OneDrive, Google Drive) | Concurrent edits from multiple machines can mix or corrupt store state and trigger `shared_folder` warnings. | Keep repositories and `.parabok/` on local disk. |
| Binding Streamable HTTP to `0.0.0.0` without auth | Exposes hypothesis stores on the network. | Keep loopback `127.0.0.1:6589` locally; non-loopback binds fail closed unless **both** `--allow-remote` and `--bearer-env <VAR>` are set. |
| Expecting CLI-only commands (`tui`, `web`, `serve`, `obsidian`, `mcp`, `setup`) or `promote --force` under MCP | They are deliberately blocked in MCP for safety and isolation. | Run interactive viewers, setup, and `--force` overrides directly from a human terminal. |

### Quick isolation check across two projects

Inside `repo-a` and `repo-b` separately:

```bash
parabok doctor
parabok --format text campaign list
```

Verify that campaigns created in `repo-a` never appear in `repo-b`, and that neither directory inherits a parent `.parabok/` store.

## 5. Multi-workspace subscriptions (`resources/subscribe`)

When a client advertises `capabilities.roots`, a single `parabok mcp` server watches each subscribed repository independently and emits `notifications/resources/updated` only when that repository's frontier changes. The notice is a hint — read `parabok://campaign/<name>/frontier` (or `?repo=<urlencoded-path>` in multi-workspace sessions) for the current frontier.

## Next steps

- Learn how to drive Parabok in natural language: **[Best Practices & NLP Prompt Playbook](best-practices.md)**
- Troubleshoot local environments: **[Setup Guide & Platform Fixes](setup-guide.md)**
