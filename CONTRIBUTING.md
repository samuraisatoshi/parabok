# Contributing to Parabok

[Português](CONTRIBUTING.pt-BR.md)

**Júlio Fábio Chagas ([`samuraisatoshi`](https://github.com/samuraisatoshi))** maintains Parabok.
Changes travel through a release train inspired by Linux kernel development: `feat/*` and `fix/*` -> `next` -> `rc/vX.Y.Z` -> `main`, with `stable/vX.Y` for patch releases.
A small change does not make a release. Releases are planned and promoted once.

## 1. Branch topology

| Tier | Branch | Role | Accepted pull requests |
| :--- | :--- | :--- | :--- |
| **Topic** | `feat/<area>-<topic>`, `fix/<area>-<defect>` | Short-lived work branch for one card or one defect. | Targets `next`. |
| **Backport** | `backport/vX.Y.Z-<area>-<defect>`, `backport/vX.Y-<area>-<defect>` | Short-lived branch that cherry-picks a fix already on `next`. | Targets `rc/vX.Y.Z` or `stable/vX.Y`. |
| **Integration** | `next` | Continuous merge window, like linux-next. | Validated features, fixes, refactors, tests and tooling. |
| **Release candidate** | `rc/vX.Y.Z` | Stabilization freeze of a minor or major release (`Z` is 0). | Backported fixes with `Fixes: <sha>`, security fixes and documentation. |
| **Mainline** | `main` | Released code only. | One promotion pull request (`rc/vX.Y.Z -> main`). |
| **Stable** | `stable/vX.Y` | Maintenance of one released minor line, cut from its release tag. | Backported fixes, under the same rules as `rc/vX.Y.Z`. |

The area is the crate (`domain`, `store`, `app`, `cli`, `tui`, `text`) or `ci`, `docs`, `specs`, `release`.

Rules:

1. Rulesets block direct pushes, force-pushes and deletions on `main`, `next`, `rc/*` and `stable/*`.
2. Do not open routine pull requests against `main`.
3. Every pull request needs approval from the code owner (`.github/CODEOWNERS`, with pull-request bypass for repository admins in single-maintainer setups) and a green `clippy + test` check (no bypass).
4. Topic and backport pull requests merge by squash and the branch is deleted after the merge. The promotion pull request into `main` merges with a merge commit, so `main` keeps every released commit. A merge commit is also allowed into `rc/*` and `stable/*`, only to merge `main` into them.
5. Tags exist only when the maintainer names the version: `vX.Y.Z` on a commit reachable from `main` or from `stable/vX.Y`, and `vX.Y.Z-rcN` on `rc/vX.Y.Z`. The release workflow refuses any other tag.
6. A `vX.Y.Z-rcN` tag publishes a GitHub pre-release for testing. It never reaches a package channel (Homebrew, Scoop).

## 2. Release train

1. **Merge window.** Topics land on `next` when their card meets its acceptance criteria. Every fix lands on `next` first.
2. **Freeze.** When the planned cards of a release are on `next`, a pull request into `next` sets the package version to `X.Y.Z` and adds `docs/releases/vX.Y.Z.md`. The maintainer then dispatches the `release-train` workflow: it creates `rc/vX.Y.Z` from the head of `next` and opens the promotion pull request into `main`.
3. **Stabilization.** Only fixes land on `rc/vX.Y.Z`: regressions (`Fixes: <sha>`), security issues and documentation. No new features. A fix is merged on `next` first, then backported with `git cherry-pick -x` (section 4). No fix lives only on a release branch.
4. **Candidates.** On the maintainer command that names it, `vX.Y.Z-rcN` is tagged on the tip of `rc/vX.Y.Z` and published as a pre-release.
5. **Promotion.** When the checklist in section 5 passes and the maintainer approves, merge the promotion pull request into `main` with a merge commit. If it conflicts, merge `main` into `rc/vX.Y.Z` through a pull request. Never rewrite history.
6. **Release.** The maintainer tags `vX.Y.Z` on `main`. The release workflow builds the binaries and publishes them with the notes of `docs/releases/vX.Y.Z.md`.
7. **Patch release.** A patch release (`Z` above 0) is never cut from `next`, which holds unreleased features. When one is needed the maintainer creates `stable/vX.Y` from the tag of that line (`git push origin vX.Y.Z:refs/heads/stable/vX.Y`). Fixes reach it by backport. One pull request into the branch sets the package version and adds the notes file; its description carries `Release: vX.Y.Z` instead of `Fixes:`. The maintainer then tags `vX.Y.Z` on the branch tip.

## 3. Engineering rules

1. Hexagonal architecture: the domain crate has no dependency on adapters; repository interfaces live in the domain; the composition root is the CLI.
2. No Rust source file exceeds 540 lines.
3. Comments have at most two lines. Longer rationale lives in a document the comment references.
4. JSON status values stay `on_frontier`, `superseded`, `rejected` and `unmeasured`.
5. No regressions: the documented-session test (`crates/cli/tests/golden_session.rs`) replays the session from the docs against the golden transcript. Error bodies may only gain fields. An intended change of behaviour regenerates the transcript in the same pull request and explains why.

## 4. Contribution procedure

1. Create `feat/<area>-<topic>` or `fix/<area>-<defect>` from `next`.
2. Run the local gates:

```sh
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

3. Open the pull request against `next` and complete `.github/PULL_REQUEST_TEMPLATE.md`. A fix names the commit it repairs with `Fixes: <sha>` in the description.
4. To backport a fix that is already on `next`, create `backport/vX.Y.Z-<area>-<defect>` from `rc/vX.Y.Z` (or `backport/vX.Y-<area>-<defect>` from `stable/vX.Y`) and run `git cherry-pick -x <fix-sha>`. Open the pull request against that branch. Its description carries `Fixes: <sha>` (the commit that introduced the defect) and the `(cherry picked from commit <fix-sha>)` line that `-x` writes. A fix that cannot exist on `next` carries `Upstream: n/a - <reason>` instead of the cherry-pick line.

## 5. Release promotion checklist

- Every card planned for the release is done.
- `docs/releases/vX.Y.Z.md` exists and describes the release.
- The package version equals `X.Y.Z` on `rc/vX.Y.Z`.
- CI is green on `rc/vX.Y.Z`.
- The documented session runs on the Linux and macOS binaries of the latest `vX.Y.Z-rcN` pre-release.
- Every fix on the candidate traces to a commit on `next`, or states `Upstream: n/a - <reason>`.

## 6. Repository rulesets

Apply or update the rulesets when the branch governance changes:

```sh
./.github/scripts/enable-branch-protection.sh
```

The script enables private vulnerability reporting and enforces pull request, CI and code owner rules on `main`, `next`, `rc/*` and `stable/*`. The repository allows squash and merge commits; each ruleset restricts the method per branch: squash only on `next`, squash or merge on `rc/*` and `stable/*`, merge commit only on `main`, which keeps no linear-history rule.

## 7. License, Attribution & AI-Assisted Contributions

- **100% OSI Open Source (`AGPL-3.0-only`):** Parabok is licensed exclusively under [LICENSE](LICENSE). Forks, modified versions, embedded products, and network/SaaS deployments must remain licensed under `AGPL-3.0-only` and preserve project and author attribution as stated in [NOTICE](NOTICE).
- **Inbound = Outbound (`AGPL-3.0-only`):** Contributors retain copyright in their contributions and submit them directly under `AGPL-3.0-only` ([LICENSE](LICENSE)) — no separate CLA is required.
- **AI coding assistants welcome:** You may author, test, and submit pull requests using your own chosen tools or AI assistants, provided you review the code, pass all verification gates, and hold the legal right to contribute it under `AGPL-3.0-only`.
