# Parabok Governance Export and Refs Contract

Canonical provider contract owned by the `parabok` workspace (`samuraisatoshi/parabok`).
Defines external correlation tags (`--ref`), the deterministic `export` schema (JSON and TSV), and the immutable hypothesis status taxonomy for governance ledgers and anti-loop memory consumers.

## Correlation Refs Taxonomy

Correlation tags attach external orchestrator metadata to Parabok records without affecting experiment identity.

- **Accepted commands & MCP tools**: `seed`, `record`, `reject`, `promote`, and `spend`.
  - CLI: repeatable `--ref key=value`.
  - MCP: optional `refs` string array (each item formatted `key=value`).
- **Validation rules**:
  - `key`: trimmed, length `1..=64`, ASCII characters matching `[A-Za-z0-9._-]`.
  - `value`: trimmed, length `1..=256`, non-empty UTF-8 with no NUL, `\r`, `\n`, or `\t`.
  - Duplicates on the same entity are ignored idempotently.
- **Identity invariance**: Refs are stored in the additive SQLite `refs` table (`store_schema_version: 2`) and are strictly excluded from the BLAKE3 canonical hash of `Variant`. Adding or omitting `--ref` never alters hypothesis IDs.
- **Entity bindings**:
  - `seed`, `record` → `entity_kind = "variant"`, `entity_id = <64-hex variant id>`.
  - `reject` → `entity_kind = "rejection"`, `entity_id = <64-hex variant id>` (export merges `variant` + `rejection` refs).
  - `promote` → `entity_kind = "promotion"`, `entity_id = "<64-hex variant id>:<canonical-dest>"` (export merges `variant` + `promotion` refs).
  - `spend` → `entity_kind = "spend"`, `entity_id = "<sqlite spend id>"`.
- **Recommended cross-system keys**: `card`, `epic`, `session`, `sprint`, `release`.
- **Additive surfacing**: `parabok why` includes `"refs": [{"key": "...", "value": "..."}]` only when at least one ref is attached (preserving legacy output shapes when no refs exist).

## Export Contract

Command: `parabok [--repo <path>] export [--campaign <slug>] [--include all|frontier|rejections|promotions|spends] [--since <unix-ms|YYYY-MM-DDTHH:MM:SSZ>] [--ref key=value]... [--layout json|tsv]`

MCP read-only tool: `export` (accepts `repo`, `campaign`, `include`, `since`, `refs`; always returns structured JSON).

### JSON Payload Schema

```json
{
  "schema_version": 2,
  "repo": "/abs/path/to/repo",
  "campaigns": ["perf"],
  "frontier": [
    {
      "campaign": "perf",
      "variant": "<64-hex>",
      "claim": "hypothesis claim",
      "metrics": { "ms": 12.0 },
      "created_at": 1767225600000,
      "refs": [{ "key": "card", "value": "CD-123" }]
    }
  ],
  "rejections": [
    {
      "campaign": "perf",
      "variant": "<64-hex>",
      "claim": "hypothesis claim",
      "reason": "why it is a dead end",
      "created_at": 1767225600100,
      "refs": [{ "key": "card", "value": "CD-123" }]
    }
  ],
  "promotions": [
    {
      "campaign": "perf",
      "variant": "<64-hex>",
      "dest": "/abs/path/to/dest",
      "kind": "git",
      "phase": "done",
      "status": "on_frontier",
      "forced": false,
      "reason": null,
      "commit": "<commit-sha-or-null>",
      "created_at": 1767225600200,
      "refs": [{ "key": "card", "value": "CD-123" }]
    }
  ],
  "spends": [
    {
      "campaign": "perf",
      "id": 1,
      "agent": "agent-name",
      "tokens": 500,
      "note": "benchmark run",
      "created_at": 1767225600300,
      "refs": [{ "key": "card", "value": "CD-123" }, { "key": "epic", "value": "EP-01" }]
    }
  ]
}
```

Filter semantics:
- `--since` accepts Unix milliseconds or UTC ISO-8601 (`YYYY-MM-DDTHH:MM:SSZ`) and filters items with `created_at >= since`.
- Repeatable `--ref key=value` filters using logical AND (item must carry every requested tag).
- Omitting `--campaign` exports all campaigns in the repository.

### TSV Layout

When `--layout tsv` is passed, output uses header line:

```text
kind	campaign	id	created_at	detail	refs
```

- `kind`: `frontier`, `rejection`, `promotion`, or `spend`.
- `detail`: single-line text (tabs/CR/LF replaced with spaces).
- `refs`: comma-separated `key=value` pairs (empty if none).

### Recommended Consumer Ingestion Mapping

Consumers bridging Parabok exports into governance or memory ledgers should map:
- `rejections[]` → anti-loop failed-attempt records (keyed by `campaign` + `variant`, attributed via `refs[key=card]`).
- `spends[]` → token cost ledger (attributed via `refs[key=card]` and `refs[key=epic]`).
- `promotions[]` where `phase == "done"` → decision/ontology audit notes linking the promoted commit or directory to `refs[key=card]`.

## Canonical Hypothesis Status Taxonomy

These four JSON `status` values are immutable and locale-independent across all Parabok versions and locales:

| Status | Meaning |
|---|---|
| `on_frontier` | Measured completely and not dominated by any other unrejected hypothesis in the campaign. |
| `superseded` | Measured completely and strictly dominated by at least one hypothesis on the frontier. |
| `rejected` | Explicitly marked as a dead end with a recorded reason (`parabok reject`). |
| `unmeasured` | No complete trial matching the campaign metric schema has been recorded yet. |

Human-readable prose follows `LC_ALL`, `LC_MESSAGES`, then `LANG` (English fallback). Automated consumers must always branch on `status`, never on translated prose.
