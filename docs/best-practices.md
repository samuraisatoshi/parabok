# Best Practices & NLP Prompt Playbook

[English](best-practices.md) · [Português](best-practices.pt-BR.md)

With Parabok connected over MCP ([MCP & Harness Setup Guide](mcp-harnesses.md)), you do **not** need to memorize tool names (`seed`, `record`, `score`, `frontier`, `reject`, `promote`) or CLI flags.

## 1. The golden shortcut: natural language with `mcp parabok <request>`

Simply describe what you want in plain language prefixed by **`mcp parabok`**:

```text
mcp parabok <what you want to accomplish>
```

Your coding agent consults Parabok's operational contract (`assistant` / `research_loop`) and chooses the right reads, writes, lineage edges, and frontier checks automatically.

## 2. Copy-paste prompt playbook

### Start or resume a session
```text
mcp parabok orient me on the active campaign, what's still on the frontier, and what failed so far
```
```text
mcp parabok find earlier hypotheses mentioning caching or fallback and explain why they won or lost
```

### Design a campaign and baseline
```text
mcp parabok create a campaign for our search reranker optimizing p95_ms (lower) and recall (higher), then seed from this folder
```

### Record a new attempt (mutation)
```text
mcp parabok record this cache-layer change as a mutation of the baseline, noting our premise that skipping cold entries reduces p95 without hurting recall
```

### Attach real benchmark measurements
```text
mcp parabok score the current hypothesis with p95_ms=18.5 and recall=0.92 from our benchmark run
```
*(Tip: if your run produces a `tlc-rs` trace, ask: `mcp parabok score the current hypothesis from the trace file trace.json`.)*

### Compare competing trade-offs on the frontier
```text
mcp parabok compare the remaining frontier candidates and explain the trade-offs in plain language
```

### Revise a broken premise vs. synthesize two ideas
```text
mcp parabok revise the premise — our earlier assumption about uniform keys failed; record this new approach as a premise revision
```
```text
mcp parabok synthesize the fast cache hypothesis and the exact reranker hypothesis into one combined candidate
```

### Close a path explicitly with a reason
```text
mcp parabok reject the shortcut heuristic because it breaks tenant isolation
```

### Promote cleanly into Git
```text
mcp parabok promote the winning frontier hypothesis into a clean Git commit on this worktree
```

### Track external tickets & export for review
```text
mcp parabok tag this experiment with ticket=PERF-42 and export the frontier and rejections summary for architecture review
```

## 3. Core engineering best practices

| Practice | Why it matters |
| --- | --- |
| **Declare metrics before exploring** | Keeps every attempt comparable under one clear campaign contract. |
| **Record real measurements only** | Never invent or copy old scores onto a new hypothesis; incomplete trials stay `unmeasured` until all metrics arrive. |
| **Let the Pareto frontier keep trade-offs** | Avoid collapsing conflicting goals (speed vs. accuracy, cost vs. durability) into arbitrary weighted scores. |
| **Separate `superseded` from `rejected`** | Losing a benchmark is an observation (`superseded`). Rejecting an idea is a deliberate decision (`rejected`) that always deserves a human reason. |
| **Use `--key` on automated scores** | Retrying a timed-out score call with the same key replays safely (`duplicate: true`) instead of duplicating trials. |
| **Maintain `.parabokignore`** | Exclude build caches, temporary logs, and large generated artifacts so Merkle hashes reflect meaningful code only. |
| **Log only observed tokens in `spend`** | Token spending is a neutral side ledger — never a metric, budget, or estimate. |
| **Keep one `.parabok/` per repository** | Prevents cross-workspace pollution; see [MCP & Harness Setup Guide](mcp-harnesses.md#4-preventing-cross-workspace-leaks). |

## 4. Anti-patterns to avoid

- **Opening `.parabok/graph.sqlite`, `objects.log`, or `objects.pack` directly:** the `parabok` executable (and its MCP server) is the sole public contract.
- **Forcing promotions routinely:** `promote` refuses off-frontier hypotheses by default (`not_on_frontier`). Override `--force --reason` only intentionally from a human terminal when `PARABOK_FORCE_PROMOTE` allows it (never available on MCP).
- **Skipping the premise:** a bare snapshot without *why* you tried it forces future sessions to reverse-engineer your intent.
- **Using Git branches as an experiment diary alongside Parabok:** let Parabok hold the exploration; let Git hold the promoted, reviewed decision.

## Next steps

- Inspect the full CLI workflow and Cases A/B/C: **[CLI Walkthrough & Worked Cases](walkthrough.md)**
- Check multi-workspace MCP setup: **[MCP & Harness Setup Guide](mcp-harnesses.md)**
