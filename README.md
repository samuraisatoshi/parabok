<p align="center">
  <img src="docs/assets/parabok-banner.svg" alt="Parabok — Hypothesis Graph and Pareto Frontier Outside Git" width="760" />
</p>

**Parabok** (*parabok*, transitive verb: "to select, separate the good from the flawed" — from Old Tupi, a classical Indigenous language of Brazil from the Tupian family, ancestor of Amazonian Nheengatu) keeps a coding agent's failed attempts out of Git.

# Parabok

[English](README.md) · [Português](README.pt-BR.md)

Parabok is where a coding agent keeps the attempts that should not become commits.

An agent tries many versions of the same change. Putting every failed try in Git fills the repository, and the next agent gets lost in that history. Parabok records each attempt as a hypothesis: the idea, the files, and the measurement. You see which attempts still compete. Git receives one tree, the one you approve.

`parabok promote --dest` materializes that approved tree in a directory. `--git` requires a Git worktree, materializes and stages the files, and creates a commit. The other attempts stay in `.parabok`. Neither mode merges branches, clears the destination, or removes paths absent from the hypothesis.

A person uses the same record. Researchers, developers, and software engineers compare approaches with the same commands. Read them with `--format text`, `parabok tui`, or `parabok web`. An agent calls the CLI or the MCP server `parabok mcp`.

The longer description of the design is in [PAPER.md](PAPER.md) ([português](PAPER.pt-BR.md)). That note is a system description. It is not a peer-reviewed article, and it does not report a user study.

The rule for which attempts still compete was checked with TLC. The model, the run, and the graphs are in [TLA.md](TLA.md) ([português](TLA.pt-BR.md)). The modules are in [specs/frontier](specs/frontier).

## The words, once

- An **attempt** is one version of the files, plus the sentence that says what you believe. The commands call that a hypothesis.
- A **campaign** is one question, and the numbers you will use to compare attempts.
- A **measurement** is those numbers written down for one attempt. The commands call that a trial, or a score.
- The **frontier** is the attempts nobody has beaten on every number. Two attempts can both stay.
- **Promote** materializes the approved attempt with `--dest`; `--git` also creates a commit in an existing Git worktree. The other attempts stay out of Git.

## Install

With Homebrew on macOS or Linux:

```bash
brew tap samuraisatoshi/tap
brew install samuraisatoshi/tap/parabok
```

The formula installs the verified binary of the newest stable release. Release candidates never reach the tap.

With Scoop on Windows:

```powershell
scoop bucket add samuraisatoshi https://github.com/samuraisatoshi/scoop-bucket
scoop install samuraisatoshi/parabok
```

The manifest installs the verified Windows zip of the newest stable release, and `scoop update parabok` follows later releases. Release candidates never reach the bucket.

With Conda (Python / Data / ML environments):

```bash
conda install -c https://prefix.dev/samuraisatoshi/tap -c conda-forge parabok
```

Or globally with Pixi:

```bash
pixi global install -c https://prefix.dev/samuraisatoshi/tap -c conda-forge parabok
```

<sub>Packages are built with `rattler-build` and published automatically to `prefix.dev` (`samuraisatoshi/tap`) on stable `v*` releases. Upstream `conda-forge` recipe: [`conda-forge/staged-recipes#36472`](https://github.com/conda-forge/staged-recipes/pull/36472) (*under review* — once merged, `conda install -c conda-forge parabok` works directly). See [`addons/conda/README.md`](addons/conda/README.md).</sub>

Or build the `parabok` binary from this repository:

```bash
cargo build --release -p parabok-cli
install -m 755 target/release/parabok ~/.local/bin/parabok
```

Release archives, when published, cover nine base targets: Linux `x86_64` and `arm64` (`gnu` with glibc >= 2.35 and static `musl`), Raspberry Pi 32-bit `armv7` (static `musl`), macOS Apple Silicon and `x86_64` (`.tar.gz`), plus Windows `x86_64` and `arm64` (`.zip`). Three additional `-headless` static `musl` archives (`x86_64`, `aarch64`, `armv7`) omit the `web` server, web UI, and `tui` for cloud-agent VMs and Raspberry Pi. Each archive contains the binary, `LICENSE`, `NOTICE`, and `THIRD-PARTY-NOTICES`. `SHA256SUMS` lists all 12 archives; verify a download with `sha256sum --ignore-missing -c SHA256SUMS`.

For cloud-agent VMs (Gemini/Antigravity, GrokBot, Claude Code Web, Codex, Cursor, Copilot), containers, and Raspberry Pi, use the zero-sudo installer (`install.sh`) or `ghcr.io/samuraisatoshi/parabok:latest` (`linux/amd64` and `linux/arm64`, `FROM scratch` with the headless static binary). See [docs/cloud-agents.md](docs/cloud-agents.md).

The default output is JSON. Add `--format text` when you want sentences. Human sentences follow the computer locale (`LC_ALL`, then `LC_MESSAGES`, then `LANG`). English is the fallback. These four JSON status values do not change with language: `on_frontier`, `superseded`, `rejected`, `unmeasured`.

## LLM agents

A person reads this page. An agent that will use the tool runs `parabok assistant` before it explains Parabok or calls another command. The answer comes back in the language of the computer. If you register `parabok mcp`, that same answer is the tool `assistant`.

The answer has eight parts: `indice`, `objetivo`, `recursos`, `como-usar`, `boas-praticas`, `exemplos`, `mau-uso`, `trade-offs`. Read them in that order and stop when the question already has an answer.

### CLI

```bash
parabok assistant
parabok --format text assistant
parabok assistant --part como-usar
```

The default is JSON. `lang` is the locale (`en-US` when the language is missing or unknown). `documents` is the contract: each item has `id`, `source`, `text`, and `metadata`. `index` tells an agent that also has the Ukar MCP to submit that `documents` array to `rag.index` once. Later search uses `rag.search`. `--part` returns one document. An unknown part is an error (`unknown assistant document`).

Work goes through the same binary. `seed`, `record`, `score`, `frontier`, `why`, `recall`, `compare`, `reject`, `promote`, `capabilities`, `doctor`, and `export` are the verbs. `seed`, `record`, `reject`, `promote`, and `spend` accept repeatable `--ref key=value` correlation tags (outside the hypothesis BLAKE3 hash); `export [--campaign] [--include all|frontier|rejections|promotions|spends] [--since <ms|ISO-8601>] [--ref key=value] [--layout json|tsv]` emits a deterministic snapshot for governance or ledger sync. Do not open `.parabok/graph.sqlite`, the log, or the pack. In JSON, read the field `status`. The four values stay `on_frontier`, `superseded`, `rejected`, and `unmeasured`. The translated sentence is for a person.

Keep `.parabok/` on a local disk. A store on a network folder, or in a Dropbox, OneDrive, iCloud Drive, or similar synced folder, makes every command add a `warnings` item with `code` `shared_folder`; a list result keeps its shape and the warning goes to stderr. Processes on one machine take a file lock on the object log and wait a bounded time, then fail with `store_busy`.

An agent reads the campaign with `parabok context --view summary` (the MCP `context` tool answers that way by default): the frontier, the dead ends with their reasons, what still lacks a number, and `next`. It costs under 3 KB at 30 hypotheses where the full map costs 19 KB, and it stays bounded as the campaign grows. `--view tree` is one table of every hypothesis with its parent and who beat it; `--view full` is the whole map. Ids are short (12 hex or more, always resolvable); `--ids full` gives 64 hex. A table declares its `cols` once and sends one array per row; `n` is its true length and `omitted` the rows cut by `--limit`.

Every write (`record`, `score`, `reject`) answers with `status`, and with `next`: a JSON array with the next step that moves the campaign forward (empty when no step applies), for example `[{"do":"score","variant":ID,"metrics":[...]}]` or `[{"do":"record","parent":ID}]`. `score` also says `entered` (the frontier now holds this hypothesis) and, when it superseded one or more frontier hypotheses, `beat` (the ids it pushed off the frontier). Follow `next` instead of reading the campaign again; a replayed `score` reports no change.

`score --from-trace FILE` (or `-` for stdin) reads a `tlcrs.trace.v1` file written by `tlc-rs --tlcrs-trace-json=FILE` and derives `violations` (0 or 1), `proof` (0 or 1), `dead_actions` and `states`; it keeps the ones the campaign declares and may be combined with `--metric` for the rest. Without `--key` the key is `tlc:` plus a hash of the verdict, so reading the same result twice is a `duplicate`. A run that did not decide the claim (`CONFIG_ERROR`, `SYNTAX_OR_SEMA_ERROR`) is refused with `context.field`. Parabok never runs tlc-rs.

### MCP

`parabok mcp` speaks MCP on stdio by default, or Streamable HTTP with `parabok mcp --http 127.0.0.1:6589` (`POST /mcp`, `GET /mcp` SSE notifications, `DELETE /mcp`, `GET /healthz`, optional `--bearer-env <VAR>` and `--allow-remote` for non-loopback binds). Tool calls execute in-process with thread-local isolation and never expose CLI-only commands.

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

Call the tool `assistant` first, with an optional argument `part` (or call `capabilities` / `doctor` to inspect the binary and repository health). The other tools are the CLI verbs. Pass `repo`, set `PARABOK_REPO`, or advertise MCP `roots` when the campaign is not in the server's current directory. `tui`, `web`, `serve`, `obsidian`, `mcp` and `setup` are for a person: they are not listed and they refuse under MCP. Every input schema is closed. An unknown field, a wrong type, a value outside the choices or a missing required argument fails with `invalid_arguments` and `context.field`; the error never carries command-line parser text. A result comes as text and as `structuredContent` (an array is wrapped as `{"items": [...]}`), the read tools publish an `outputSchema`, and every tool carries `readOnlyHint`, `destructiveHint`, `idempotentHint` and `openWorldHint`.

The server also offers the prompt `research_loop` (`prompts/list`, `prompts/get`, optional arguments `campaign` and `repo`). A runner can list it as a ready command. Its text is the `como-usar` and `boas-praticas` documents of `parabok assistant`, in the language of the computer, so there is no second copy to keep.

#### Be told when the frontier moves

The frontier of each campaign is the MCP resource `parabok://campaign/<name>/frontier` (or `parabok://campaign/<name>/frontier?repo=<urlencoded-path>` for multi-workspace sessions, `resources/list`, `resources/read`). When the client advertises `capabilities.roots`, the server queries `roots/list` (and refreshes on `notifications/roots/list_changed`) and watches each repository independently. An agent that waits for other agents calls `resources/subscribe` once. The server then sends `notifications/resources/updated` within 2 seconds of a change in that frontier, and sends nothing when a write leaves the frontier as it was. The server looks at each subscribed store folder twice a second and reads the frontier again only when a file changed. The notice is a hint, not data: read the resource, or call `frontier`, for the truth. `resources/unsubscribe` stops it. The canonical operational contract is also exposed as the MCP resources `parabok://contract` and `parabok://contract/<part>` (`resources/list`, `resources/templates/list`, `resources/read`).

#### Set up a runner

`parabok setup <runner>` supports all six harnesses — `claude-code` (`.mcp.json`), `opencode` (`opencode.json`), `antigravity` (`.agents/plugins/parabok/mcp_config.json` + `plugin.json`), `cursor` (`.cursor/mcp.json`), `grok` (`.grok/mcp.json`), `codex` (`.codex/config.toml` managed block), or `all` — with `--transport stdio|http` and `--url`. In `stdio` mode it starts the command (`--command`, default `parabok` on `PATH`) and verifies tools and `research_loop` before writing. Other entries and keys stay intact (including existing `# BEGIN UKAR-MCP MANAGED` blocks in `.codex/config.toml`). Files that cannot be merged safely (non-plain JSON, OpenCode `mcp.servers`, or unmanaged `[mcp_servers.parabok]` TOML sections) are refused and left untouched. `--dry-run` shows the result and writes nothing. A person runs `setup`; it is not an MCP tool.

#### Canonical integration contracts

For external consumers and orchestrators, Parabok's canonical provider contracts live under `docs/contracts/`:
- `docs/contracts/plugin-cli-contract.md` — binary discovery, `capabilities`, read-only `doctor`, and JSON error contract.
- `docs/contracts/mcp-transport-and-workspace-contract.md` — `stdio` / Streamable HTTP transports, multi-workspace `roots` / `?repo=`, security invariants, and 6-harness config shapes.
- `docs/contracts/governance-export-and-refs-contract.md` — `--ref` correlation tags, `export` JSON/TSV schemas, and canonical hypothesis status taxonomy.

## One campaign

A campaign is one question. You name the numbers before the first attempt. `lower` means a smaller number is better. `higher` means a larger number is better.

```bash
parabok init
parabok --format text campaign create integral \
  --metric residual:lower \
  --metric evaluations:lower
```

A campaign name is 1 to 64 characters of `A-Za-z0-9._-`.

`seed` saves the first version of the files and the sentence that says what you believe. A campaign has one first version. After you edit the files, `record` saves the next version and points at the one you edited.

`score` is you writing the numbers. You fill in every number you named. If one is missing, that measurement does not compete.

The frontier is who still competes. An attempt stays when no other attempt is better on every number. Two can both stay: one more accurate, the other cheaper. An attempt that loses on every number drops off that list. Dropping off is not a decision. You `reject` only when you have decided the attempt is finished, and you write the reason:

```bash
parabok --format text reject --variant <id> --reason "the series diverges at the endpoint"
```

If an attempt dropped off and you did not reject it, the reading names who won and says the reason was not written down.

`promote --dest` materializes the attempt you approve in a directory. `promote --git` does the same in an existing Git worktree, stages the files, and creates the commit you were keeping the experiments out of. Neither mode removes destination paths that are absent from the hypothesis. The other attempts stay in `.parabok`.

```bash
parabok --format text promote --variant <id> --git <checkout>
```

`promote` refuses a hypothesis that is not on the frontier, in both modes. The error `not_on_frontier` names its status and lists up to 20 frontier ids, and nothing is written. A person can override it with `--force --reason "<why>"`; the reason is mandatory and is kept with the status that was overridden (`why` shows it). The environment variable `PARABOK_FORCE_PROMOTE` is the policy: `deny` (the default), `tty` (only with a terminal on stdin) or `allow`; a refused override fails with `force_denied`. The MCP `promote` has no force. Promoting the same hypothesis to the same destination again returns `already_promoted` and writes nothing; if a run stopped halfway, the next `promote` finishes it without a second commit. `why` accepts several ids.

Ask `frontier` (who still competes), `why` (one attempt), `compare` (two attempts), and `recall` (find an attempt by the sentence you wrote). Do not open `.parabok/graph.sqlite`, the log, or the pack.

## License

**100% OSI-Approved Open Source (`AGPL-3.0-only`)** — see [LICENSE](LICENSE) and [NOTICE](NOTICE):

- **Strong Copyleft & SaaS Reciprocity (`AGPL-3.0-only`, Sections 5 & 13):** Parabok is free to use, study, modify, and distribute under the GNU Affero General Public License v3.0. Anyone who forks Parabok, embeds it into a product, distributes a modified version, or operates a modified version over a network (SaaS) must license their work under `AGPL-3.0-only` and disclose the complete corresponding source code.
- **Mandatory Attribution ([NOTICE](NOTICE), Section 7(b)):** All redistributions, forks, derivative products, and deployments must preserve copyright notices and clearly credit the original project (**Parabok**, `https://github.com/samuraisatoshi/parabok`) and original author (**Júlio Fábio Chagas (Samuraisatoshi)**).
- **Third-Party Notices ([THIRD-PARTY-NOTICES](THIRD-PARTY-NOTICES)):** consolidated copyright and license notices for statically linked open-source dependencies (Rust crates, SQLite, Rust standard library, and `musl` libc), verified in CI against `Cargo.lock`.
- **Contributions:** PRs (including independent AI-assisted contributions) are welcome under [CONTRIBUTING.md](CONTRIBUTING.md) on a standard inbound = outbound `AGPL-3.0-only` basis — you retain your copyright.

## Case A. A mathematical problem

You are integrating a smooth function on a closed interval. Two numbers matter: how far the answer is from the true value, and how many times the rule evaluates the function. Smaller is better for both. Each rule is one attempt. Git receives only the rule you approve. Cases A, B, and C run inside an existing Git worktree (run `git init` first in a fresh directory before calling `promote --git .`).

```bash
mkdir -p integral
printf 'trapezoid\n' > integral/rule.txt
parabok init
parabok --format text campaign create integral \
  --metric residual:lower \
  --metric evaluations:lower
parabok --format text seed \
  --campaign integral \
  --path integral \
  --premise "the trapezoid rule is enough for a smooth integrand" \
  --assumption "the integrand is smooth on a closed interval" \
  --intent "a residual under 1e-6" \
  --agent researcher
```

The command prints a variant id. Call it `<trapezoid>`. Edit `integral/rule.txt` to the Simpson implementation, then record that attempt. Record uses the workspace's current variant as the parent.

```bash
printf 'adaptive-simpson\n' > integral/rule.txt
parabok --format text record \
  --workspace integral \
  --edge mutate \
  --premise "adaptive Simpson spends fewer evaluations on a smooth integrand" \
  --assumption "the integrand is smooth on a closed interval" \
  --intent "a residual under 1e-8" \
  --agent researcher
```

Call that id `<simpson>`. Edit again and record a series expansion. Call it `<series>`.

Score each attempt with both metrics. These numbers are the story, not a real run:

```bash
parabok --format text score --key trapezoid-1 --variant <trapezoid> --metric residual=1.4e-3 --metric evaluations=400
parabok --format text score --key simpson-1 --variant <simpson> --metric residual=2.1e-8 --metric evaluations=80
parabok --format text score --key series-1 --variant <series> --metric residual=4.0e-10 --metric evaluations=360
```

Every `score` carries a `--key` of your choosing (1 to 128 characters from `A-Za-z0-9._:-`). One key stands for one attempt: if a call times out, send it again with the same key and the same numbers. The answer says `duplicate: true` and nothing new is written. The same key with other numbers fails with `idempotency_conflict`.

Simpson beats the trapezoid rule on both numbers, so the trapezoid attempt drops off the list of what still competes. Simpson and the series both stay: Simpson uses fewer evaluations, the series has the smaller error. Neither one wins on both numbers.

```bash
parabok --format text frontier --campaign integral
parabok --format text why <trapezoid>
parabok --format text compare <simpson> <series>
parabok --format text recall --campaign integral --query "Simpson"
```

`why` on the trapezoid attempt names the winner and the metric, and says the motive was not recorded. Reject it only if you have decided the rule itself is finished:

```bash
parabok --format text reject --variant <trapezoid> \
  --reason "Simpson dominates it on a smooth interval"
```

When the integrand is singular, the premise changes. That is not a small edit of the same idea:

```bash
printf 'substitution-then-simpson\n' > integral/rule.txt
parabok --format text record \
  --workspace integral \
  --edge revise_premise \
  --premise "a singularity at the endpoint needs a substitution before Simpson" \
  --assumption "the integrand blows up at one endpoint" \
  --intent "a residual under 1e-6 on the singular integral" \
  --agent researcher
```

Score that new attempt on its own. Do not copy the smooth-interval numbers onto it. Promote the attempt you trust into Git:

```bash
parabok --format text promote --variant <series> --git .
```

## Case B. Image stitching

You are joining photos into one picture. Three numbers matter: the seam error, the time, and how much of the scene is covered. Lower seam and time are better. Higher coverage is better. Each method is one attempt. You can keep every method that is best at something, and copy only the one you choose into Git.

```bash
mkdir -p stitch
printf 'global-homography\n' > stitch/method.txt
parabok init
parabok --format text campaign create stitch \
  --metric seam:lower \
  --metric runtime_ms:lower \
  --metric coverage:higher
parabok --format text seed \
  --campaign stitch \
  --path stitch \
  --premise "one homography is enough when the scene is nearly planar" \
  --assumption "the camera motion is a single plane" \
  --intent "cover the overlap without a visible seam" \
  --agent researcher
```

Replace the method, record, and score. The parent is the workspace you just seeded.

```bash
printf 'local-mesh\n' > stitch/method.txt
parabok --format text record \
  --workspace stitch \
  --edge mutate \
  --premise "a local mesh absorbs parallax that one homography cannot" \
  --assumption "the scene has mild parallax" \
  --intent "raise coverage without tearing the overlap" \
  --agent researcher

printf 'seam-aware-blend\n' > stitch/method.txt
parabok --format text record \
  --workspace stitch \
  --edge mutate \
  --premise "a seam-aware blend hides the residual mesh error" \
  --assumption "the mesh already aligns the overlap" \
  --intent "cut the seam error without giving up coverage" \
  --agent researcher
```

Call the three ids `<homography>`, `<mesh>`, and `<blend>`.

```bash
parabok --format text score --key homography-1 --variant <homography> --metric seam=0.42 --metric runtime_ms=80 --metric coverage=0.71
parabok --format text score --key mesh-1 --variant <mesh> --metric seam=0.18 --metric runtime_ms=640 --metric coverage=0.93
parabok --format text score --key blend-1 --variant <blend> --metric seam=0.07 --metric runtime_ms=710 --metric coverage=0.93
```

All three can stay on the list of what still competes. Homography is the fastest and the least accurate. The mesh covers more and costs time. The blend has the cleanest seam, the same coverage as the mesh, and a higher runtime, so it does not erase the mesh: the mesh is still faster. Read that before you pick which files go to Git.

```bash
parabok --format text frontier --campaign stitch
parabok --format text compare <mesh> <blend>
parabok --format text why <homography>
parabok --format text file-diff <homography> <blend> --path method.txt
```

If a mesh experiment tore the overlap, record the return with `--edge revert` and a premise that says what failed. Promote the blend when that is the tree you want in Git:

```bash
parabok --format text promote --variant <blend> --git .
```

## Case C. SQL or a document store for a restaurant SaaS

You are choosing the database behind ticket sales. The HTTP API and the tests stay the same. SQL and a document store are two later attempts at that one question. A campaign has one first version, not two.

The metrics are the tail latency, lost writes during a partition, and the monthly bill. Lower is better on all three.

```bash
mkdir -p orders
printf 'api-and-tests\n' > orders/store.txt
parabok init
parabok --format text campaign create orders \
  --metric p95_ms:lower \
  --metric lost_writes:lower \
  --metric monthly_usd:lower
parabok --format text seed \
  --campaign orders \
  --path orders \
  --premise "the ticket is the unit of sale and the store is still undecided" \
  --assumption "one venue, one open ticket per table" \
  --intent "choose a store that does not lose a paid ticket" \
  --agent researcher
```

```bash
printf 'postgresql\n' > orders/store.txt
parabok --format text record \
  --workspace orders \
  --edge mutate \
  --premise "one PostgreSQL orders table keeps the ticket durable" \
  --assumption "a single primary is enough for one region" \
  --intent "zero lost writes under a partition" \
  --agent researcher

printf 'document\n' > orders/store.txt
parabok --format text record \
  --workspace orders \
  --edge mutate \
  --premise "one document per ticket avoids a join on the hot path" \
  --assumption "a lost write can be retried by the client" \
  --intent "a cheaper bill and a lower p95" \
  --agent researcher
```

The document record's parent is the PostgreSQL workspace, because record follows the workspace marker. If you need both attempts to branch from the API seed, materialize the seed into a second directory before the second record:

```bash
parabok --format text materialize --variant <api> --into orders-doc
# edit orders-doc/store.txt, then:
parabok --format text record \
  --workspace orders-doc \
  --parent <api> \
  --edge mutate \
  --premise "one document per ticket avoids a join on the hot path" \
  --assumption "a lost write can be retried by the client" \
  --intent "a cheaper bill and a lower p95" \
  --agent researcher
```

Score both stores. Neither number set dominates the other: PostgreSQL loses no writes and costs more; the document store is faster and cheaper and loses writes.

```bash
parabok --format text score --key postgres-1 --variant <postgres> --metric p95_ms=48 --metric lost_writes=0 --metric monthly_usd=220
parabok --format text score --key document-1 --variant <document> --metric p95_ms=19 --metric lost_writes=3 --metric monthly_usd=90
parabok --format text frontier --campaign orders
parabok --format text compare <postgres> <document>
```

Both stores can stay worth considering, because each wins on a different number. The choice is yours. If a lost ticket at the pass is unacceptable, write that down. That sentence is the decision. The numbers alone do not discard the attempt:

```bash
parabok --format text reject --variant <document> \
  --reason "a lost ticket during a partition is not acceptable at the pass"
parabok --format text promote --variant <postgres> --git .
```

## Read the campaign

These commands answer a person who was not in the session. `frontier` lists the attempts that still compete. `context` is the map of the question: who tried what, and how the attempts relate. `tui` is the same map in the terminal. `web` is the same map in a browser.

```bash
parabok --format text frontier
parabok --format text context
parabok tui
parabok web
```

`parabok web` listens on `127.0.0.1:9420`. `parabok guide` is a short map of the open question and the commands. `parabok assistant` is the explanation an agent should read, in the language of the computer.
