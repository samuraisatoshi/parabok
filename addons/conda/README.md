# Parabok Conda Recipes (`addons/conda/`)

Modern CEP 13 v1 recipes for **Parabok** (`linux-64`, `linux-aarch64`, `osx-arm64`, and `win-64`), built and tested with `rattler-build`.

- **Immediate install via `prefix.dev` (`samuraisatoshi/tap`):**
  ```sh
  conda install -c https://prefix.dev/samuraisatoshi/tap -c conda-forge parabok
  # or
  pixi global install -c https://prefix.dev/samuraisatoshi/tap -c conda-forge parabok
  ```
- **Upstream PR (`conda-forge/staged-recipes`):** [#36472](https://github.com/conda-forge/staged-recipes/pull/36472) *(under review — once merged, `conda install -c conda-forge parabok` works globally)*

## Contents

- `prefix-recipe.yaml` — CI-native CEP 13 v1 recipe building straight from the checked-out Git tag (uses `PARABOK_VERSION`; no manual `sha256` bumps).
- `variants.yaml` — Cross-platform compiler/stdlib matrix for `linux-64`, `linux-aarch64`, `osx-arm64`, and `win-64`.
- `recipe.yaml` — `conda-forge` v1 recipe pinned to `v1.2.1.tar.gz` (kept untouched for PR `#36472`).
- `build.sh` — macOS & Linux build script (bundles `THIRDPARTY.yml` licenses via `cargo-bundle-licenses` and installs `parabok` with `--locked`).
- `build.bat` — Windows MSVC build script.

## Automated Publishing (`release.yml`)

Every pushed stable `v*` tag (excluding `-rc*` prereleases; or manual `workflow_dispatch`) triggers the `conda-prefix` job in `.github/workflows/release.yml`, which builds `prefix-recipe.yaml` with `variants.yaml` and uploads `*.conda` packages to `https://prefix.dev/samuraisatoshi/tap` using the `PREFIX_API_KEY` repository secret (`--skip-existing`).

## Local Build & Test (`rattler-build`)

```sh
PARABOK_VERSION=1.2.1 rattler-build build \
  -r addons/conda/prefix-recipe.yaml \
  -m addons/conda/variants.yaml \
  -c conda-forge \
  --output-dir /tmp/parabok-prefix-test
```

> **For `conda-forge` (`recipe.yaml`):** bump `context.version` and update `source.sha256` (`curl -sL https://github.com/samuraisatoshi/parabok/archive/refs/tags/v<ver>.tar.gz | shasum -a 256`).
