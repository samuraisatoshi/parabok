# Parabok MCP Transport and Workspace Contract

Canonical provider contract owned by the `parabok` workspace (`samuraisatoshi/parabok`).
Defines the wire transports, multi-workspace scoping rules, security invariants, and harness configuration shapes exposed to MCP clients and orchestrators.

## Transports

Parabok supports two MCP transports speaking JSON-RPC 2.0 (`protocolVersion: "2024-11-05"`):

### Stdio (default)

- Command: `parabok mcp`
- Framing: newline-delimited JSON-RPC or LSP-style `Content-Length` frames (max frame 8 MiB).
- Execution model: tool calls execute in-process with thread-local output and warning isolation (no per-call subprocess spawn).

### Streamable HTTP (optional)

- Command: `parabok mcp --http <bind> [--bearer-env <ENV_VAR>] [--allow-remote]`
- Example loopback sidecar: `parabok mcp --http 127.0.0.1:6589`
- Endpoints:
  - `POST /mcp`: Accepts a single JSON-RPC object or batch array.
    - `initialize` without `Mcp-Session-Id` allocates a session and returns `Mcp-Session-Id` in the response header.
    - Responses return `200 OK` (`application/json`) for requests and `202 Accepted` (empty body) for notifications.
    - Unknown or deleted `Mcp-Session-Id` returns `404 Not Found`.
    - Malformed JSON returns `400 Bad Request` with JSON-RPC error code `-32700`.
  - `GET /mcp`: Opens an SSE stream (`text/event-stream`) scoped to the required `Mcp-Session-Id` header (`400` if missing, `404` if unknown).
    - Emits `event: message\ndata: <json-rpc>\n\n` for server notifications (`notifications/resources/updated`).
    - Emits `: ping\n\n` keepalive frames every 15 seconds.
  - `DELETE /mcp`: Requires `Mcp-Session-Id` (`400` if missing, `404` if unknown); closes the session, clears subscriptions, terminates its watcher thread, and returns `204 No Content`.
  - `GET /healthz`: Returns `200 OK` with `{"ok": true, "name": "parabok", "version": "<semver>", "transport": "http", "sessions": <count>}`.
- Limits: max header size 16 KiB (`431`), max request body size 8 MiB (`413`).
- Security invariants:
  - Loopback-only by default. Binding a non-loopback address fails closed unless **both** `--allow-remote` and `--bearer-env <ENV_VAR>` are provided.
  - If `Origin` header is present, only `http://` or `https://` origins targeting `localhost`, `127.0.0.1`, or `[::1]` are allowed (`403 Forbidden` otherwise).
  - When `--bearer-env` is configured, `/mcp` requires `Authorization: Bearer <token>` compared in constant time (`401 Unauthorized` otherwise). The env var must be set and non-empty at startup.

## Multi-Workspace Scoping

One `parabok mcp` server (stdio or HTTP) can serve multiple repositories without mutating process `cwd`.

- **Client `roots` support**: When a client advertises `capabilities.roots` in `initialize`, the server sends `roots/list` after `notifications/initialized` and refreshes on `notifications/roots/list_changed`. `file://` URIs are decoded into local paths.
- **Resource URIs**:
  - `parabok://contract` — full canonical operational contract (`text/markdown`).
  - `parabok://contract/{part}` — one section (`indice`, `objetivo`, `recursos`, `como-usar`, `boas-praticas`, `exemplos`, `mau-uso`, `trade-offs`).
  - `parabok://campaign/{campaign}/frontier` — frontier for the resolved single repository (`application/json`).
  - `parabok://campaign/{campaign}/frontier?repo={repo}` — frontier for a specific percent-encoded repository path (`application/json`).
- **Repository resolution precedence**:
  1. Explicit `repo` argument (on `tools/call` or `prompts/get research_loop`) or `?repo=` query parameter (on resource URIs).
  2. Client-declared MCP root (when unambiguous single repository for unqualified URIs).
  3. `PARABOK_REPO` environment variable.
  4. Upward `.parabok/graph.sqlite` discovery from server `cwd`.
- **Subscriptions & watcher isolation**: `resources/subscribe` tracks each repository's `.parabok/` directory signature independently (polling every 500 ms, ignoring `-shm` files). `notifications/resources/updated` is emitted only when the frontier value actually changes; the notice is a hint and clients read the resource or call `frontier` for truth.
- **Tool annotations & schemas**:
  - Every tool input schema has `additionalProperties: false`.
  - Every read-only tool (`readOnlyHint: true`) publishes an `outputSchema`.
  - Every successful call returns matching JSON text and `structuredContent` (arrays are wrapped as `{"items": [...]}`).
  - Failed calls set `isError: true` and omit `structuredContent`.
- **CLI-only refusal**: `tui`, `web`, `serve`, `obsidian`, `mcp`, and `setup` are omitted from `tools/list` and refused if invoked directly (`unknown_tool` with `context.reason = "cli_only"`). They also refuse to start when `PARABOK_MCP` is set.

## Harness Configuration Contract

`parabok setup <runner|all> [--dir <project>] [--command <bin>] [--transport stdio|http] [--url <url>] [--dry-run]` writes idempotent project-level MCP configuration for all 6 supported harnesses (and consumers configuring user-level equivalents should match the same entry shape):

| Harness | Project File | Key Path | Stdio Entry | HTTP Entry |
|---|---|---|---|---|
| `claude-code` | `.mcp.json` | `mcpServers.parabok` | `{"type":"stdio","command":"parabok","args":["mcp"]}` | `{"type":"http","url":"<url>"}` |
| `opencode` | `opencode.json` | `mcp.parabok` | `{"type":"local","command":["parabok","mcp"]}` | `{"type":"remote","url":"<url>","enabled":true}` |
| `antigravity` | `.agents/plugins/parabok/mcp_config.json` (+ `plugin.json`) | `mcpServers.parabok` | `{"command":"parabok","args":["mcp"]}` | `{"serverUrl":"<url>"}` |
| `cursor` | `.cursor/mcp.json` | `mcpServers.parabok` | `{"command":"parabok","args":["mcp"]}` | `{"type":"http","url":"<url>"}` |
| `grok` | `.grok/mcp.json` | `mcpServers.parabok` | `{"command":"parabok","args":["mcp"]}` | `{"type":"http","url":"<url>"}` |
| `codex` | `.codex/config.toml` | `[mcp_servers.parabok]` | managed block with `command`, `args = ["mcp"]` | managed block with `url = "<url>"` |

Merge invariants:
- Foreign server entries and keys are always preserved.
- Codex `.codex/config.toml` writes strictly inside `# BEGIN PARABOK-MCP MANAGED` / `# END PARABOK-MCP MANAGED` so neighboring managed blocks (such as `# BEGIN UKAR-MCP MANAGED`) remain untouched.
- Unmanaged `[mcp_servers.parabok]` sections, incomplete managed blocks, non-plain JSON (comments/trailing commas), or OpenCode `mcp.servers` nesting are refused without modifying the file.
- Consumers must never pin a global workspace ID environment variable in shared harness configurations.
