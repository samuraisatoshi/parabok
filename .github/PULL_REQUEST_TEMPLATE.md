## Summary

- **Target tier (`next` | `rc/vX.Y.Z` | `stable/vX.Y` | `main` release promotion)**:
- **Card (`CD-PRBK-NN`)**:
- **Problem**:
- **Mechanism (`file:line`)**:
- **Solution**:
- **Trailers for `rc/*` and `stable/*` (`Fixes: <sha>` or `Release: vX.Y.Z`, plus `(cherry picked from commit <sha>)` or `Upstream: n/a - <reason>`)**:

## Architecture checklist

- [ ] Keeps the hexagonal boundaries: the domain crate has no adapter dependency.
- [ ] Every added or modified `.rs` file has at most 540 lines.
- [ ] Comments have at most two lines; longer rationale lives in a referenced document.
- [ ] JSON status values stay `on_frontier`, `superseded`, `rejected` and `unmeasured`.

## Verification evidence

- [ ] `cargo test --workspace --locked`
- [ ] `cargo clippy --workspace --all-targets --locked -- -D warnings`
- [ ] Documented-session test (`crates/cli/tests/golden_session.rs`) passes, or the transcript change is explained
- [ ] Snyk: no high or critical issue on the changed files
