# Parabok assistant

This folder is the contract for an agent that will use Parabok, or explain Parabok to another agent, in a Cursor, Claude Code, OpenCode, or equivalent session.

When you explain Parabok to a person who has never seen it, start from `objetivo.md`: failed attempts stay out of Git, and only the approved attempt is copied into a checkout that already exists.

The command `parabok assistant` returns this contract in the computer's language. An agent with the Ukar MCP indexes it once: submit the `documents` array to `rag.index`. Later search uses `rag.search`.

Read in this order, and stop when the question already has an answer:

1. `objetivo.md` — why Parabok exists.
2. `recursos.md` — what the executable stores and which commands exist.
3. `como-usar.md` — the order of a session.
4. `boas-praticas.md` — what to do every time.
5. `exemplos.md` — correct uses.
6. `mau-uso.md` — uses that break the contract.
7. `trade-offs.md` — when to use it and when not to.

Rules of this folder:

- The source of truth is the `parabok` executable. Do not open `.parabok/graph.sqlite`, the log, or the pack.
- The machine format is JSON. Human text is `--format text`.
- The installed binary is `parabok` on `PATH`. The page, TUI, VS Code, and Obsidian call that executable. Do not reimplement the graph.
- Do not invent a token count, a metric, a rejection, or an identifier. If the command fails, show the error.
