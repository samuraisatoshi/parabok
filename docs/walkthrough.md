# CLI Walkthrough & Worked Cases

[English](walkthrough.md) · [Português](walkthrough.pt-BR.md)

This guide walks through Parabok's direct CLI workflow and three complete worked examples (numerical integration, image stitching, and database selection).

> **Using an AI coding agent via MCP?** You do not need to memorize these subcommands — see [Best Practices & NLP Prompt Playbook](best-practices.md) for natural-language prompts using `mcp parabok <request>`.

## Core CLI workflow

`seed`, `record`, `score`, `frontier`, `why`, `recall`, `compare`, `reject`, `promote`, `capabilities`, `doctor`, `export`, and `assistant` are the primary verbs. Output defaults to JSON; pass `--format text` for human sentences.

- **Idempotent correlation & export:** `seed`, `record`, `reject`, `promote`, and `spend` accept repeatable `--ref key=value` tags (outside the hypothesis BLAKE3 hash). `export [--campaign] [--include all|frontier|rejections|promotions|spends] [--since <ms|ISO-8601>] [--ref key=value] [--layout json|tsv]` emits a deterministic snapshot.
- **Bounded campaign views:** `parabok context --view summary` shows the active frontier, dead ends with reasons, unmeasured drafts, and `next` actions without dumping the entire history. `--view tree` prints a compact parent/winner table; `--view full` returns the full map.
- **Trace scoring (`tlc-rs`):** `score --from-trace FILE` (or `-` for stdin) reads a `tlcrs.trace.v1` file and derives `violations`, `proof`, `dead_actions`, and `states` for whichever metrics the campaign declares.
- **Safe promotion gate:** `promote --dest <dir>` materializes files and `promote --git <checkout>` stages and commits inside an existing Git worktree. Both refuse off-frontier hypotheses (`not_on_frontier`) unless explicitly overridden from a human terminal with `--force --reason "<why>"` under `PARABOK_FORCE_PROMOTE` (`deny` by default, `tty`, or `allow`; unavailable on MCP). Re-running the same promotion returns `already_promoted`.
- **Canonical contract:** run `parabok assistant` (or `parabok assistant --part <section>`) to read the operational contract from the installed binary. Never open `.parabok/graph.sqlite`, `objects.log`, or `objects.pack` directly.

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
