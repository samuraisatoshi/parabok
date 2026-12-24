<p align="center">
  <img src="docs/assets/parabok-banner.svg" alt="Parabok — Hypothesis Graph and Pareto Frontier Outside Git" width="760" />
</p>

**Parabok** (Old Tupi *parabok*, transitive verb: "to select, separate the good from the flawed") keeps a coding agent's failed attempts out of Git.

# Parabok

[English](README.md) · [Português](README.pt-BR.md)

Parabok (Agent Code Variant Control) is where a coding agent keeps the attempts that should not become commits.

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

Or build the `parabok` binary from this repository:

```bash
cargo build --release -p parabok-cli
install -m 755 target/release/parabok ~/.local/bin/parabok
```

Release archives, when published, are Linux x86_64, Linux arm64, macOS Apple Silicon and macOS x86_64 (`.tar.gz`), plus Windows x86_64 (`.zip`). Each archive contains the binary and `LICENSE`. `SHA256SUMS` lists every archive; verify a download with `sha256sum -c SHA256SUMS`.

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

Work goes through the same binary. `seed`, `record`, `score`, `frontier`, `why`, `recall`, `compare`, `reject`, and `promote` are the verbs. Do not open `.parabok/graph.sqlite`, the log, or the pack. In JSON, read the field `status`. The four values stay `on_frontier`, `superseded`, `rejected`, and `unmeasured`. The translated sentence is for a person.

Keep `.parabok/` on a local disk. A store on a network folder, or in a Dropbox, OneDrive, iCloud Drive, or similar synced folder, makes every command add a `warnings` item with `code` `shared_folder`; a list result keeps its shape and the warning goes to stderr. Processes on one machine take a file lock on the object log and wait a bounded time, then fail with `store_busy`. An object log from 0.1.2 is upgraded on first write and 0.1.2 then refuses the store, so do not mix 0.1.2 and newer binaries on one store.

An agent reads the campaign with `parabok context --view summary` (the MCP `context` tool answers that way by default): the frontier, the dead ends with their reasons, what still lacks a number, and `next`. It costs under 3 KB at 30 hypotheses where the full map costs 19 KB, and it stays bounded as the campaign grows. `--view tree` is one table of every hypothesis with its parent and who beat it; `--view full` is the whole map. Ids are short (12 hex or more, always resolvable); `--ids full` gives 64 hex. A table declares its `cols` once and sends one array per row; `n` is its true length and `omitted` the rows cut by `--limit`.

Every write (`record`, `score`, `reject`) answers with `status`, and with `next`: the one call that moves the campaign forward, for example `{"do":"score","variant":ID,"metrics":[...]}` or `{"do":"record","parent":ID}`. `score` also says `entered` (the frontier now holds this hypothesis) and `beat` (the ids it pushed off the frontier). Follow `next` instead of reading the campaign again; a replayed `score` reports no change.

`score --from-trace FILE` (or `-` for stdin) reads a `tlcrs.trace.v1` file written by `tlc-rs --tlcrs-trace-json=FILE` and derives `violations` (0 or 1), `proof` (0 or 1), `dead_actions` and `states`; it keeps the ones the campaign declares and may be combined with `--metric` for the rest. Without `--key` the key is `tlc:` plus a hash of the verdict, so reading the same result twice is a `duplicate`. A run that did not decide the claim (`CONFIG_ERROR`, `SYNTAX_OR_SEMA_ERROR`) is refused with `context.field`. Parabok never runs tlc-rs.

### MCP

`parabok mcp` speaks MCP on stdio. It does not open the store. Each tool starts the `parabok` binary again and returns that process's output.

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

Call the tool `assistant` first, with an optional argument `part`. The other tools are the CLI verbs. Pass `repo` when the campaign is not in the server's current directory. `tui`, `web`, `serve`, `obsidian` and `mcp` are for a person: they are not listed and they refuse under MCP. Every input schema is closed. An unknown field, a wrong type, a value outside the choices or a missing required argument fails with `invalid_arguments` and `context.field`; the error never carries command-line parser text. A result comes as text and as `structuredContent` (an array is wrapped as `{"items": [...]}`), the read tools publish an `outputSchema`, and every tool carries `readOnlyHint`, `destructiveHint`, `idempotentHint` and `openWorldHint`.

The server also offers the prompt `research_loop` (`prompts/list`, `prompts/get`, optional argument `campaign`). A runner can list it as a ready command. Its text is the `como-usar` and `boas-praticas` documents of `parabok assistant`, in the language of the computer, so there is no second copy to keep.

#### Be told when the frontier moves

The frontier of each campaign is the MCP resource `parabok://campaign/<name>/frontier` (`resources/list`, `resources/read`). It uses the repository found from the server's folder. An agent that waits for other agents calls `resources/subscribe` once. The server then sends `notifications/resources/updated` within 2 seconds of a change in that frontier, and sends nothing when a write leaves the frontier as it was. The server looks at the store folder twice a second and reads the frontier again only when a file changed. The notice is a hint, not data: read the resource, or call `frontier`, for the truth. `resources/unsubscribe` stops it. The canonical operational contract is also exposed as the MCP resources `parabok://contract` and `parabok://contract/<part>` (`resources/list`, `resources/templates/list`, `resources/read`).

#### Set up a runner

`parabok setup claude-code`, `parabok setup opencode` and `parabok setup antigravity` write the entry into the project (`.mcp.json`, `opencode.json`, `.agents/plugins/parabok/mcp_config.json` with `plugin.json`). First they start the command (`--command`, default `parabok` on `PATH`) and ask for its tools and the `research_loop` prompt; they write only if the server answers. Other entries and keys stay. A file that is not plain JSON (comments, trailing commas), or that nests OpenCode servers under `mcp.servers`, is refused and not touched. `--dry-run` shows the file and writes nothing. Output keys are written sorted. A person runs `setup`; it is not an MCP tool. A page, a TUI, or an editor that wants the data calls this executable. It does not reimplement the graph.

## One campaign

A campaign is one question. You name the numbers before the first attempt. `lower` means a smaller number is better. `higher` means a larger number is better.

```bash
parabok init
parabok --format text campaign create integral \
  --metric residual:lower \
  --metric evaluations:lower
```

A name is one token: letters, digits, and `_`.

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

## Parabok and container-use

[container-use](https://github.com/dagger/container-use) (Dagger) gives a coding agent a sandbox and a Git branch, so the experiment does not touch your checkout. Parabok remembers the attempts, the numbers, and which one you approved for Git. One does not replace the other. Pick by what you need.

container-use creates an environment: a Dagger container, a worktree, and a branch. Commands run in that container. File changes land on that branch. Operation history and container state are stored as Git notes. You inspect with `container-use log`, `diff`, and `checkout`, then accept the work with `merge` (keep the environment commits) or `apply` (stage the diff and write your own commit). A failed environment can be deleted. Several agents can run at once because each one has its own container and branch.

Parabok starts with one question and one first version of the files (`seed`): what you believe, what you are assuming, what you hope to get, and the files. Later versions are `record`. The edge says what kind of step it was: `mutate` changes the files, `revert` goes back to an earlier idea, `revise_premise` changes the belief itself, `synthesize` combines two or more attempts. You then write the numbers. Git receives a commit only when you run `promote --git` for the attempt you approve.

### Comparison

| Question | Parabok | container-use |
| --- | --- | --- |
| What is one attempt? | One version of the files, the sentence that says what you believe, and how it relates to the previous version | An environment: a container plus a Git branch |
| Where do the other attempts live? | In `.parabok`; only the approved one is materialized with `--dest` or committed with `--git` | On environment branches, with commits and Git notes |
| What do you learn from history? | Which measurements still compete, and the reason you wrote when you decided an attempt was finished | Which commands ran, and the diff of that branch |
| How do you discard? | `reject` with a reason, or leave the attempt off the list of what still competes | Delete the environment |
| How does the chosen work enter your branch? | `promote --git` materializes and stages those files in an existing worktree, then creates a commit | `merge` keeps the environment commits, or `apply` stages the diff |
| What runs the code? | You do. Parabok stores the tree and the numbers you report | The agent runs commands inside the container |
| What isolates the run? | Nothing. The workspace is a directory you already have | The container and the worktree |
| Who it fits | A researcher or an engineer comparing measured approaches, with or without an agent | Agents working in parallel who must not touch your checkout |

### Tradeoffs, by objective

You want to compare approaches by numbers. Use Parabok. A stitching pipeline, an integral rule, or a store for restaurant tickets is one question: the same numbers, several beliefs, and a list that can keep more than one attempt because each wins on a different number. container-use will keep each prototype on a branch and show the commands. It will not say which attempts still compete, and it will not store the belief next to the numbers.

Let agents work in parallel without colliding. Use container-use. Each agent gets a container and a branch, you watch the log, and you merge or delete. Parabok will not start that container, will not hide the run from your working tree, and will not record the shell history.

Keep Git for the decision. Use Parabok when the abandoned attempts should stay out of the branch history. Use container-use when you want those attempts as branches you can check out, and you are willing to have the agent's commits until you merge or apply.

Need both. An agent can try things inside a container-use environment. The attempt you want to remember — the belief, the numbers, and whether it still competes — is an Parabok record of the files you keep. The container explains how the run was isolated. Parabok explains what the run was claiming and how it measured.

## License

Parabok is released under the BSD 3-Clause License. You may use, study, modify, and distribute it, including for commercial purposes, when you keep the copyright notice, the list of conditions, and the disclaimer. See `LICENSE`.

## Case A. A mathematical problem

You are integrating a smooth function on a closed interval. Two numbers matter: how far the answer is from the true value, and how many times the rule evaluates the function. Smaller is better for both. Each rule is one attempt. Git receives only the rule you approve.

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

A store written by 0.1.2 may hold a trial scored as `-0.0`, whose id no longer matched its numbers. The next read of that variant repairs it on its own, with no command to run. The trial keeps its numbers and its time. If another trial already holds the repaired id and is identical, the two become one. A trial that fails the check for any other reason is never touched and still fails with `integrity_failure`.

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
