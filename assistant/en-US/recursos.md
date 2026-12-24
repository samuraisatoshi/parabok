# Resources

A person who has never seen Parabok needs one sentence before these names. Parabok keeps the attempts that should not become commits. Each attempt is the idea, the files, and the numbers. The attempts nobody has beaten on every number still compete. `promote --dest` materializes the approved files in a directory; `--git` also creates a commit in an existing Git worktree. The names below are what the commands and the JSON use.

## What a hypothesis is

The identifier is the BLAKE3 hash of the canonical bytes: tree, parents, edge, premise, causes, revision, intent, and agent. The campaign name, the date, the measurements, and the token spend do not enter the hash. The same hypothesis is the same node.

Edges:

- `seed` — the only origin.
- `mutate` — the files changed and the belief stands. This is the default for `record`.
- `revert` — the step goes back to an earlier hypothesis.
- `revise_premise` — the belief itself changed.
- `synthesize` — two or more parents.

Status, as JSON values:

- `on_frontier` — measured, and no other hypothesis beats it.
- `superseded` — measured, and another one on the frontier is better.
- `rejected` — someone recorded the motive.
- `unmeasured` — there is no complete trial yet for the campaign schema.

Leaving the frontier does not record a rejection. If there is no motive, the reading says the motive was not recorded (for `superseded`, it also names who won and the metric; for `unmeasured`, no winner is listed). In en-US that sentence is `Motive was not recorded.`

The text a person sees follows the computer language (`LC_ALL`, then `LC_MESSAGES`, then `LANG`). The four JSON values above do not change. An agent reads the `status` field, not the translated sentence.

## Where the files live

The store is `.parabok/` in the `--repo` directory: an append-only log, a pack, and SQLite. The seeded folder keeps `.parabok-workspace` and `.parabok-index`.

Keep `.parabok/` on a local disk. A store on a network folder, or in a Dropbox, OneDrive, iCloud Drive, or similar synced folder, makes every command under `--format json` add a `warnings` item with `code` `shared_folder` (a list result keeps its shape and the warning goes to stderr; `--format text` prints the warning to stdout). Processes on one machine take a file lock on the object log and wait a bounded time, then fail with `store_busy`.

The scan does not read `.gitignore`. It skips `.git`, `.parabok`, `target`, `node_modules`, `.build`, and `DerivedData`. A `.parabokignore` at the root of the seeded folder lists relative prefixes; that file, `.parabok-workspace`, and `.parabok-index` do not enter the hash. A symlink during the scan is an error. Avoid hardlinks between trees (the scanner does not detect them).

## Commands

`--repo` points at the store. `--format` is `json` (the default) or `text`.

Read, before acting:

- `context` — the campaign map: problem, causes, agents, interactions, tokens, age, and branches. `--view summary` is the first read: frontier, dead ends, what lacks a number, short ids. `--view tree` is one table of every hypothesis. `--view full` is the whole map and is large (CLI default is `full`; MCP `context` defaults to `summary`). A table gives `cols` once and one array per row; `n` is its true length and `omitted` the rows cut (`--limit`, `--depth` for tree, `--ids full` for 64-hex ids).
- `guide` — the commands plus the map of the open repository.
- `capabilities` — machine-readable binary metadata (version, store schema, MCP transports, tools, resources, prompts, harnesses, and features).
- `doctor` — read-only repository health checks (SQLite integrity and WAL, `objects.log` boundaries, lock availability, and shared folder risk).
- `export` — deterministic JSON or TSV (`--layout tsv`) snapshot of frontier, rejections, promotions, and spends with correlation tags (`--campaign`, `--include`, `--since`, `--ref`).
- `frontier` — what still competes.
- `why` — one hypothesis: cause, measurement, who beat it, parents, and children. Accepts several ids and lists the promotions of each.
- `recall` — search by the premise via SQLite FTS5 (`unicode61`). Returns status and parent. Latin accents are folded; Greek tonos is matched literally.
- `compare` — two measured hypotheses: which stays and which files changed.
- `file-diff` — the text of one path between two hypotheses.
- `status` — the working folder against the materialized hypothesis.
- `backtrack` — return to a parent.

Write:

- `init` — creates the store.
- `campaign create NAME --metric name:higher|lower` — the schema. There can be more than one metric.
- `seed` — the first hypothesis of the campaign. A second origin is refused. The next path is `record`.
- `record` — the folder changed. Without `--parent`, the parent is the hypothesis the workspace points at, and the workspace then points at the new hypothesis. Default edge: `mutate` (`synthesize` requires two or more `--parent` flags; `revise_premise` accepts `--revises`, defaulting to the first parent). Every write (`record`, `score`, `reject`) answers with `status`, and with `next`: a JSON array of the next step (empty when none applies), for example `[{"do":"score","variant":ID,"metrics":[...]}]` or `[{"do":"record","parent":ID}]`. `score` also says `entered` (the frontier now holds this hypothesis) and `beat` (the ids it pushed off the frontier). Follow `next` instead of reading the campaign again; a replayed `score` reports no change.
- `score --key KEY --metric name=number` — appends a trial on the same variant. The identifier does not change. It does not erase the earlier trials. `--key` is required without `--from-trace` (1 to 128 characters from `A-Za-z0-9._:-`). The same key with the same numbers answers `duplicate: true` and writes nothing. The same key with other numbers fails with `idempotency_conflict`. `score --from-trace FILE` (or `-` for stdin) reads a `tlcrs.trace.v1` file written by `tlc-rs --tlcrs-trace-json=FILE` and derives `violations` (0 or 1), `proof` (0 or 1), `dead_actions` and `states`; it keeps the ones the campaign declares and may be combined with `--metric` for the rest. Without `--key` the key is `tlc:` plus a hash of the verdict, so reading the same result twice is a `duplicate`. A run that did not decide the claim (`CONFIG_ERROR`, `SYNTAX_OR_SEMA_ERROR`) is refused with `context.field`. Parabok never runs tlc-rs.
- `reject --reason "..."` — an explicit act. The motive stays in the graph.
- `spend --tokens N` — a side ledger. It does not enter the hash, it is not a metric, and it does not lock `record`. Zero tokens is refused.
- `materialize` — copies the hypothesis into a folder.
- `promote` — `--dest` materializes the winning variant in a folder; `--git` requires a Git worktree and creates a commit. Neither mode merges or removes destination paths absent from the variant. Only a variant on the frontier is promoted; any other gets `not_on_frontier`, naming its status and listing frontier ids. `--force --reason <text>` is a human override that the policy in `PARABOK_FORCE_PROMOTE` (`deny` by default, `tty`, `allow`) may refuse with `force_denied`; the MCP `promote` has no force. Repeating a promote to the same destination returns `already_promoted`.
- `pack` — compacts cold blobs. It does not change the reading of status or record.

Viewers, all of them call the executable:

- `web` — page at `127.0.0.1:9420`.
- `tui` — terminal.
- `mcp` — MCP server on stdio by default, or Streamable HTTP via `--http <bind>` (`POST /mcp`, `GET /mcp` SSE, `DELETE /mcp`, `GET /healthz`, optional `--bearer-env` and `--allow-remote`). Tools run in-process. `tui`, `web`, `serve`, `obsidian`, `mcp` and `setup` are not listed and refuse. Every input schema is closed: an unknown field, a wrong type or a value outside the choices fails with `invalid_arguments` and `context.field`, never with command-line text. A result comes as text and as `structuredContent` (an array is `{"items": [...]}`); the read tools publish an `outputSchema`. The prompt `research_loop` (`prompts/list`, `prompts/get`, optional arguments `campaign` and `repo`) starts the loop: its text is the `como-usar` and `boas-praticas` documents of this contract, in the language of this computer. The resource `parabok://campaign/<name>/frontier` (or `?repo=<urlencoded>`) is the frontier of one campaign; MCP `roots/list` and `PARABOK_REPO` support multiple workspaces. `resources/subscribe` sends `notifications/resources/updated` within 2 seconds of a change in that frontier (`resources/unsubscribe` stops it). The contract itself is exposed at `parabok://contract` and `parabok://contract/{part}` (`resources/list`, `resources/templates/list`, `resources/read`).
- `setup <runner>` — writes project MCP config for `claude-code` (`.mcp.json`), `opencode` (`opencode.json`), `antigravity` (`.agents/plugins/parabok/mcp_config.json`), `cursor` (`.cursor/mcp.json`), `grok` (`.grok/mcp.json`), `codex` (`.codex/config.toml` managed block), or `all`, supporting `--transport stdio|http` and `--url`. In `stdio` mode it verifies the command (`--command`, default `parabok`) before writing. Other entries stay; `--dry-run` writes nothing. A person runs it; it is not an MCP tool.
- `obsidian` — installs the viewer in the vault. The Obsidian command is Open Parabok.

Remote: `serve`, `push`, `fetch`. The remote does not check out or merge. It does not resend an object the other side already has.

## Frontier

Every complete measurement that nobody beats enters. Two incomparable measurements of the same hypothesis both stay. A strictly worse measurement leaves the frontier and remains in the history. Do not mix a metric from one trial with a metric from another. A rejected hypothesis stays out. Two incomparable hypotheses both remain. Do not merge the campaign to force a winner.
