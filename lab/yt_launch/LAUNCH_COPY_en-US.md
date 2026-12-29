# Parabok — US English (`en-US`) Launch Copy Pack (YouTube + X + Instagram Reels + TikTok)

## 1. Top 3 YouTube Titles & Thumbnail Headlines

1. **Anthropic / Scion Anchor (Recommended):**
   - **Title:** `Anthropic Left Git at 30,401 Merges/Day — And Even Scion Doesn't Fix THIS`
   - **Thumbnail (4 words):** `MANY ATTEMPTS. 1 COMMIT.` *(badge: `1 CLEAN COMMIT` · `POLLUTED git log`)*
2. **Direct Agent Pain / Context Poisoning Angle:**
   - **Title:** `Your Coding Agents Are Trashing Git (and Poisoning Their Own Context) — Meet Parabok`
   - **Thumbnail:** `STOP COMMITTING FAILED TRIALS`
3. **Hardcore Systems / Rust + TLA+ Angle:**
   - **Title:** `I Built a Rust + TLA+ Hypothesis Graph to Keep AI Agent Experiments Out of Git`
   - **Thumbnail:** `GIT ISN'T FOR EXPERIMENTS`

## 2. YouTube Description Template (`en-US`)

```text
In October 2026, Anthropic published how autonomous coding loops pushed their monorepo from ~2,500 to 30,401 merges in a single day — ~100 GB of history, ~25M CI checkouts/day — forcing them to build Scion, an internal closed-source VCS.

Even if Scion were open source, it wouldn't solve the exploration problem. Git and Scion live on the integration plane. When a coding agent explores dozens of approaches, you either pollute Git history with dead branches and throwaway commits, or squash everything and watch the next LLM session burn tokens repeating the exact same dead ends.

Parabok (Old Tupi, root of Amazonian Nheengatu: "to select, sift the good from the flawed") is a local, pure-Rust hypothesis graph with a TLA+/TLC-checked Pareto frontier built for the exploration plane BEFORE Git — and serves as Stage 2 (Measured R&D before locking a design) inside a multi-agent software factory like Ukar:
• BLAKE3 Merkle hypothesis store + bundled SQLite (FTS5) in .parabok/
• Bounded LLM memory: `parabok context --view summary` returns a compact snapshot of active contenders, rejection reasons, unmeasured gaps, and `next` actions — scaling with what still competes instead of every discarded trial
• Hard Git boundary: `promote --git` commits ONLY the approved frontier tree — non-frontier promotion fails with `not_on_frontier`, and MCP has no `--force` override
• Software Factory Stage 2: export decisions, rejections, and token spend (`parabok export --ref`) back so parallel worktree bots never repeat a failed experiment
• MCP (stdio + Streamable HTTP) with 1-command setup for 6 harnesses: Claude Code, Cursor, Codex, Antigravity, Grok, OpenCode
• Single zero-dependency Rust binary (AGPL-3.0-only + optional Commercial Dual License), 9 base targets, 3 static musl `-headless` builds, `FROM scratch` OCI image (`ghcr.io/samuraisatoshi/parabok`), and zero-sudo `install.sh` for cloud-agent VMs & Raspberry Pi

Links:
• Parabok Repo (AGPL-3.0-only + Commercial): https://github.com/samuraisatoshi/parabok
• Architecture Note (PAPER.md): https://github.com/samuraisatoshi/parabok/blob/main/PAPER.md
• TLA+/TLC Frontier Verification (TLA.md): https://github.com/samuraisatoshi/parabok/blob/main/TLA.md
• Ukar Software Factory Swarm — Stage 2 (Measured R&D with Parabok): https://github.com/samuraisatoshi/ukar/wiki/Software-Factory-Swarm#stage-2--measured-rd-with-parabok-before-locking-a-design
• Cloud-Agent VMs, Containers & Raspberry Pi: https://github.com/samuraisatoshi/parabok/blob/main/docs/cloud-agents.md
• Anthropic Engineering — "Redesigning source control at Anthropic" (Oct 13, 2026): https://www.anthropic.com/engineering/redesigning-source-control

Quick install:
# macOS / Linux (Homebrew)
brew tap samuraisatoshi/tap && brew install samuraisatoshi/tap/parabok

# Windows x64 / ARM64 (Scoop)
scoop bucket add samuraisatoshi https://github.com/samuraisatoshi/scoop-bucket
scoop install samuraisatoshi/parabok

# Cloud-agent VMs / Linux headless / Raspberry Pi (zero-sudo, SHA256SUMS verified)
curl -fsSL https://github.com/samuraisatoshi/parabok/releases/latest/download/install.sh | bash

# Wire up your agent harness (claude-code, cursor, codex, antigravity, grok, opencode, or all)
parabok setup all

Chapters:
00:00 Opening
00:06 The Real Problem
01:04 The Parabok Idea
01:48 Pareto Frontier & LLM Memory
02:52 In Practice & Where It Runs
04:27 Get Started

Transparency note: Scion figures (~2,500 -> 30,401 daily merges, ~100 GB history, ~25M CI checkouts/day, 19 ms status) come from Anthropic Engineering's Oct 13, 2026 post and were not measured by Parabok. Parabok's TLA+/TLC model checks the frontier rule on a bounded state space (2 variants, 2 metrics, MaxTrials = 2, 0 invariant errors — see TLA.md), not the full Rust binary. No controlled user study or large-monorepo benchmark is claimed. Parabok does not replace Git or ship a Scion client.
```

### SEO Tags
`parabok, git, coding agents, ai agents, anthropic scion, redesigning source control, software factory, agent swarm, claude code, cursor mcp, openai codex, grok mcp, model context protocol, mcp server, rust, blake3, tla+, formal verification, pareto frontier, llm context window, context poisoning, software engineering, devops, open source, agpl-3.0, dual licensing, static musl, cloud agents, raspberry pi`

## 3. Social Cut Copy (`en-US`)

### Cut 1 — X / Twitter (`parabok-cut1-x-en-US.mp4`)
- **Hook (0–3s):** "Anthropic reported over 30,000 merges/day and built Scion. Even if Scion were open source, it wouldn't solve this."
- **Post copy:** Git and Scion own the integration plane. Coding agents also need an exploration plane before `git commit` — competing hypotheses, Pareto tradeoffs, and explicit rejection reasons. Meet Parabok (Rust, AGPL-3.0-only + optional Commercial Dual License, TLA+/TLC-checked frontier rule, bounded context summary): https://github.com/samuraisatoshi/parabok

### Cut 2 — Instagram Reels (`parabok-cut2-reels-en-US.mp4`)
- **Hook (0–3s):** "Your agent isn't getting worse — your `git log` is poisoning its context window."
- **Caption:** Stop committing failed trials or throwing away why they died. Parabok keeps your active frontier and rejection reasons in a compact summary (`context --view summary`) outside Git and commits only the approved frontier tree. Grab the AGPL-3.0-only repo (+ optional Commercial Dual License) at the link in bio or run `brew install samuraisatoshi/tap/parabok`.

### Cut 3 — TikTok (`parabok-cut3-tiktok-en-US.mp4`)
- **Hook (0–3s):** "Many agent attempts. One clean Git commit. Stage 2 of a real software factory."
- **Caption:** Inside a multi-agent software factory like Ukar, Parabok runs measured R&D before locking a design — rejections + token spend export back so parallel worktree bots never repeat a failed experiment. Pure Rust, zero runtime deps, static `musl` headless builds: `github.com/samuraisatoshi/parabok`
