# Parabok Plugin CLI Contract

Canonical provider contract owned by the `parabok` workspace (`samuraisatoshi/parabok`).
Consumers (including Ukar or other orchestrators) integrate with Parabok strictly through this contract as an external process and never vendor its source code.

## Binary Discovery and Licensing

- **Binary name**: `parabok` (Windows: `parabok.exe`).
- **License boundary**: Parabok is 100% open source under `AGPL-3.0-only` (see `LICENSE` and `NOTICE`). Consumers integrating without copyleft obligations must invoke it strictly as an external binary/plugin. Any fork, modification, embedded product, or network/SaaS deployment of Parabok source must be licensed under `AGPL-3.0-only`, disclose corresponding source code, and preserve attribution to the original project (`samuraisatoshi/parabok`) and author (`Júlio Fábio Chagas (Samuraisatoshi)`) per `NOTICE`.
- **Discovery precedence**:
  1. Consumer-configured absolute path env var (for example `UKAR_PARABOK_BIN`). Reject relative paths or directories.
  2. `PATH` lookup for `parabok`.
- **Minimum compatible version**: `1.1.0` (semver `MAJOR.MINOR.PATCH`; prereleases of `1.1.0` do not satisfy the floor).
- **Invocation safety**: Execute directly via argv list (never through a shell).
- **Child environment**: Pass a minimal sanitized environment (`PATH`, `HOME`, `TMPDIR`, `LANG`).
- **Official distribution channels**:
  - macOS / Linux: `brew install samuraisatoshi/tap/parabok`
  - Windows (`64bit` + `arm64`): `scoop install samuraisatoshi/parabok`
  - Cloud-agent VMs / Raspberry Pi (zero-sudo verified): `install.sh` attached to each GitHub Release
  - Containers (`FROM scratch`, `linux/amd64` + `linux/arm64`, headless static `musl`): `ghcr.io/samuraisatoshi/parabok`
  - Archives & checksums: GitHub Releases (`SHA256SUMS`) for 9 base targets (`aarch64-apple-darwin`, `x86_64-apple-darwin`, `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`, `armv7-unknown-linux-musleabihf`, `x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc`) plus 3 headless static `musl` archives (`x86_64-unknown-linux-musl-headless`, `aarch64-unknown-linux-musl-headless`, `armv7-unknown-linux-musleabihf-headless`).

## Capabilities Contract

Consumers discover binary version, store schema, transports, and feature flags by invoking `parabok capabilities` (or MCP read-only tool `capabilities`). Output is a single JSON object matching this contract:

```json
{
  "name": "parabok",
  "version": "1.1.0",
  "store_schema_version": 2,
  "mcp_protocol_version": "2024-11-05",
  "transports": ["stdio", "http"],
  "cli_only": ["tui", "web", "serve", "obsidian", "mcp", "setup"],
  "tools": ["context", "frontier", "why", "recall", "compare", "file_diff", "campaign_list", "status", "guide", "capabilities", "doctor", "export", "assistant", "init", "campaign_create", "seed", "materialize", "record", "score", "reject", "backtrack", "pack", "push", "fetch", "promote", "spend"],
  "resources": [
    "parabok://contract",
    "parabok://contract/{part}",
    "parabok://campaign/{campaign}/frontier",
    "parabok://campaign/{campaign}/frontier?repo={repo}"
  ],
  "prompts": ["research_loop"],
  "harnesses": ["claude-code", "opencode", "antigravity", "cursor", "grok", "codex"],
  "features": [
    "capabilities",
    "doctor",
    "multi_workspace_roots",
    "six_harnesses",
    "refs",
    "export",
    "streamable_http"
  ]
}
```

Required fields for consumers targeting Parabok `>= 1.1.0`:
- `name` must equal `"parabok"`.
- `version` must be valid semver `>= 1.1.0`.
- `store_schema_version` is an integer (`2` as of `v1.1.0`, additive and backward-compatible with `v1.0.x` stores).
- `mcp_protocol_version` is `"2024-11-05"`.
- `transports` includes `"stdio"` and `"http"`.
- `cli_only` enumerates commands reserved strictly for human terminal use and refused under MCP (headless builds omit `"web"` and `"tui"` from `cli_only` while MCP continues to refuse both with `unknown_tool` / `reason: "cli_only"`).
- `harnesses` enumerates the 6 supported agent runners.
- `features` enumerates stable capability flags consumers can gate on (`capabilities`, `doctor`, `multi_workspace_roots`, `six_harnesses`, `refs`, `export`, `streamable_http`). Headless builds (`--no-default-features`, omitting the `web` server, web UI, and `tui`) append the additive `"headless"` flag.
- Consumers must tolerate additive fields and new tool/feature entries in future minor releases.

## Read-Only Health Contract

Consumers verify repository health by invoking `parabok [--repo <path>] doctor` (or MCP read-only tool `doctor`).

Response JSON:

```json
{
  "ok": true,
  "repo": "/abs/path/to/repo",
  "checks": [
    { "name": "repo_dir", "status": "ok", "detail": "/abs/path/to/repo/.parabok" },
    { "name": "sqlite", "status": "ok", "detail": "integrity ok, journal_mode=wal, schema_version=2" },
    { "name": "object_log", "status": "ok", "detail": "PRBKLOG2, 12 records, 4096 bytes" },
    { "name": "object_lock", "status": "ok", "detail": "lock available" },
    { "name": "shared_folder", "status": "ok", "detail": "local filesystem" }
  ]
}
```

Contract guarantees:
- `status` values per check are `"ok"`, `"warn"`, or `"fail"`.
- `ok` is `true` if and only if no check has status `"fail"`. `"warn"` does not make `ok` false.
- Required check names on an initialized repository: `repo_dir`, `sqlite`, `object_log`, `object_lock`, `shared_folder`. On an uninitialized or missing directory, `repo_dir` reports `"fail"` and `ok` is `false`.
- **Strict read-only invariant**: `doctor` never mutates, migrates, creates, truncates, or heals `.parabok/` files (SQLite opens with `SQLITE_OPEN_READ_ONLY`).
- **Exit code**: Exits `0` with structured JSON on stdout even when `"ok": false`, so both CLI consumers and MCP `outputSchema` callers always parse the diagnostic report.
- **Consumer integration note**: Optional plugin probes (such as a consumer's system healthcheck) should treat missing or outdated `parabok` as an optional plugin state (`not_installed` / `outdated`) without failing core system health.

## Error Contract

When a CLI command fails to execute (invalid arguments, missing repo, integrity failure, busy store, etc.), Parabok exits non-zero and writes a single JSON object to stderr:

```json
{
  "error": "human-readable message",
  "code": "campaign_not_found",
  "hint": "actionable hint or empty string",
  "retryable": false,
  "context": {
    "campaign": "missing"
  }
}
```

Guarantees:
- `code` is a stable snake_case identifier (for example `invalid_arguments`, `campaign_not_found`, `not_on_frontier`, `store_busy`, `idempotency_conflict`, `integrity_failure`, `unknown_tool`, `unknown_resource`, `unknown_prompt`).
- `context` is a JSON object mapping string keys to string values.
- `retryable` is a boolean indicating whether repeating the same call later may succeed.
- Over MCP, raw command-line parser text (`unexpected argument`, `Usage:`, `--help`) is never emitted; argument errors return `invalid_arguments` with `context.field`.
