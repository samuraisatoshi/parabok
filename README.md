<p align="center">
  <img src="docs/assets/parabok-banner.svg" alt="Parabok — Hypothesis Graph and Pareto Frontier Outside Git" width="760" />
</p>

<p align="center">
  <a href="https://doi.org/10.5281/zenodo.25841280"><img src="https://img.shields.io/badge/Zenodo-DOI%2010.5281%2Fzenodo.25841280-0e6b74" alt="Zenodo Preprint DOI" /></a>
  <a href="https://youtu.be/5locc7rBlzg"><img src="https://img.shields.io/badge/YouTube-Walkthrough-cc0000" alt="YouTube Walkthrough" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-AGPL--3.0--only-0f2942" alt="AGPL-3.0-only License" /></a>
</p>

**Parabok** (*parabok*, transitive verb: "to select, separate the good from the flawed" — from Old Tupi, a classical Indigenous language of Brazil from the Tupian family, ancestor of Amazonian Nheengatu) keeps experimental attempts out of Git while preserving the evidence behind every decision.

# Parabok

[English](README.md) · [Português](README.pt-BR.md)

Coding agents and engineers test many alternatives before arriving at one clean change. Git forces an uncomfortable bargain: commit every tentative trial and bury real decisions under experimental noise, or squash everything away and erase why other ideas lost.

**Parabok adds a local Exploration Plane beside Git — without replacing it.**

Every attempt is recorded outside Git history as a **hypothesis** combining a plain-language premise, assumptions, lineage, a content-addressed Merkle file tree, and real measurements. A **Pareto frontier** keeps every non-dominated trade-off visible side by side, while explicit **rejections** preserve a written reason. Only the approved hypothesis is promoted into a clean Git commit or target directory.

- **Same record for humans and agents:** explore visually with `parabok web` or `parabok tui`, script via JSON CLI, or connect any coding agent through MCP (`parabok mcp`).
- **No tool names to memorize:** once MCP is configured, prompt your agent naturally with **`mcp parabok <request>`** (see [Best Practices & NLP Prompt Playbook](docs/best-practices.md)).
- **Formal foundation & paper:** read the [Preprint on Zenodo (EN + PT-BR)](https://doi.org/10.5281/zenodo.25841280), watch the [video walkthrough](https://youtu.be/5locc7rBlzg), or inspect the bounded [TLA+/TLC frontier model](TLA.md).

## Core concepts

| Concept | Meaning |
| --- | --- |
| **Campaign** | One comparable question and the metrics declared in advance (`lower` or `higher` is better). |
| **Hypothesis** | A candidate file tree paired with its premise, assumptions, intent, and parent relationship. |
| **Trial (`score`)** | Real measurements attached to a hypothesis without changing its identity. |
| **Pareto frontier** | All complete hypotheses that no other non-rejected hypothesis beats on every metric. |
| **Promote** | Materialize the approved frontier hypothesis into a folder (`--dest`) or a clean Git commit (`--git`). |

## Install by platform

### macOS & Linux (Homebrew)

```bash
brew tap samuraisatoshi/tap
brew install samuraisatoshi/tap/parabok
```

### Windows (Scoop)

```powershell
scoop bucket add samuraisatoshi https://github.com/samuraisatoshi/scoop-bucket
scoop install samuraisatoshi/parabok
```

### Conda & Pixi (`prefix.dev` + `conda-forge`)

```bash
conda install -c https://prefix.dev/samuraisatoshi/tap -c conda-forge parabok
```

Or globally with Pixi:

```bash
pixi global install -c https://prefix.dev/samuraisatoshi/tap -c conda-forge parabok
```

<sub>Upstream `conda-forge` recipe: [`conda-forge/staged-recipes#36472`](https://github.com/conda-forge/staged-recipes/pull/36472) (*under review* — once merged, `conda install -c conda-forge parabok` will work directly).</sub>

### Linux, Raspberry Pi & Cloud-Agent VMs (zero-sudo `install.sh` / OCI)

```bash
curl -fsSL https://github.com/samuraisatoshi/parabok/releases/latest/download/install.sh | bash
```

Container image (`linux/amd64`, `linux/arm64`, `FROM scratch` headless static binary):

```dockerfile
COPY --from=ghcr.io/samuraisatoshi/parabok:latest /parabok /usr/local/bin/parabok
```

> Need troubleshooting, architecture notes, `SHA256SUMS` verification, or building from source? Go straight to the **[Setup Guide](docs/setup-guide.md)**.

## Quick start with natural language (MCP)

Once Parabok is registered in your coding agent ([MCP & Harness Setup Guide](docs/mcp-harnesses.md)), you do **not** need to memorize tool names or CLI flags — just write:

```text
mcp parabok create a campaign for this search reranker tracking p95_ms (lower) and recall (higher), then seed from this folder
mcp parabok record this cache layer as a mutation of the baseline and explain why we expect lower latency
mcp parabok compare the current frontier candidates and explain the trade-offs
mcp parabok reject the shortcut approach because it violates tenant isolation
mcp parabok promote the winning frontier hypothesis into a clean Git commit
```

## Documentation index

| Document | What it covers |
| --- | --- |
| **[Setup Guide](docs/setup-guide.md)** ([pt-BR](docs/setup-guide.pt-BR.md)) | Post-install verification (`doctor`, `capabilities`), building from source, and platform-specific fixes (macOS, Linux, Windows, Conda/Pixi, Raspberry Pi, synced folders). |
| **[MCP & Harness Setup Guide](docs/mcp-harnesses.md)** ([pt-BR](docs/mcp-harnesses.pt-BR.md)) | Step-by-step global vs. per-project MCP setup for Claude Code, Cursor, Codex, Antigravity, Grok, and OpenCode — plus how to prevent cross-workspace leaks. |
| **[Best Practices & NLP Prompt Playbook](docs/best-practices.md)** ([pt-BR](docs/best-practices.pt-BR.md)) | Everyday prompts with `mcp parabok <request>`, multi-objective frontier discipline, honest measurement, and anti-patterns to avoid. |
| **[CLI Walkthrough & Worked Cases](docs/walkthrough.md)** ([pt-BR](docs/walkthrough.pt-BR.md)) | Complete CLI workflow, Cases A/B/C (math, image stitching, SQL vs. document store), `score --from-trace`, `tui`, and `web`. |
| **[Cloud-Agent VMs, Containers & Raspberry Pi](docs/cloud-agents.md)** | Static `musl` headless builds, `FROM scratch` OCI image, and cloud-agent recipes (Gemini/Antigravity, Grok, Claude Code Web, Codex, Cursor, Copilot, K8s). |
| **[Conda Packaging](addons/conda/README.md)** | CEP 13 v1 recipes for `prefix.dev` (`samuraisatoshi/tap`) and `conda-forge`. |
| **Canonical Contracts** | [Plugin CLI](docs/contracts/plugin-cli-contract.md) · [MCP Transport & Workspace](docs/contracts/mcp-transport-and-workspace-contract.md) · [Governance Export & Refs](docs/contracts/governance-export-and-refs-contract.md) |
| **[Architecture Paper](PAPER.md)** ([pt-BR](PAPER.pt-BR.md)) | Design rationale, composition with high-throughput monorepo VCS (Scion), and [Zenodo Preprint DOI](https://doi.org/10.5281/zenodo.25841280). |
| **[Formal Verification (`TLA+/TLC`)](TLA.md)** ([pt-BR](TLA.pt-BR.md)) | Bounded formal model checking of frontier dominance and rejection rules ([specs/frontier](specs/frontier)). |
| **[Contributing](CONTRIBUTING.md)** ([pt-BR](CONTRIBUTING.pt-BR.md)) | Development workflow, branch strategy, and contribution guidelines. |

## License

**100% OSI-Approved Open Source (`AGPL-3.0-only`)** — see [LICENSE](LICENSE), [NOTICE](NOTICE), and [THIRD-PARTY-NOTICES](THIRD-PARTY-NOTICES).

- **Copyleft & SaaS reciprocity (`AGPL-3.0-only`):** forks, embedded products, and modified network/SaaS deployments must remain `AGPL-3.0-only` with complete corresponding source code available.
- **Mandatory attribution ([NOTICE](NOTICE)):** preserve copyright notices and credit **Parabok** (`https://github.com/samuraisatoshi/parabok`) and original author **Júlio Fábio Chagas (Samuraisatoshi)**.
- **Contributions:** PRs (including AI-assisted contributions) are welcome under [CONTRIBUTING.md](CONTRIBUTING.md) on an inbound = outbound `AGPL-3.0-only` basis.
