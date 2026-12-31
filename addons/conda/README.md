# Parabok Conda-Forge Recipe (`addons/conda/`)

Modern CEP 13 v1 recipe (`recipe.yaml`) for **Parabok `v1.2.1`** (`linux-64`, `linux-aarch64`, `osx-arm64`, `osx-64`, and `win-64`), validated locally with `rattler-build 0.82.0` (`parabok-1.2.1-h8e3b20f_0.conda`, `2.11 MiB`).

- **Upstream PR (`conda-forge/staged-recipes`):** [#36472](https://github.com/conda-forge/staged-recipes/pull/36472) *(under review — once merged, `conda install -c conda-forge parabok` works globally)*

## Contents

- `recipe.yaml` — Conda-Forge v1 recipe pinned to `v1.2.1.tar.gz` (`sha256: 7edd2dab5f4587eac4914996bbec250e82f45a8783329ea823db696dc54158c6`).
- `build.sh` — macOS & Linux build script (bundles `THIRDPARTY.yml` licenses via `cargo-bundle-licenses` and installs `parabok` with `--locked`).
- `build.bat` — Windows MSVC build script.

## Local Build & Test (`rattler-build`)

```sh
# Example variant file on Apple Silicon macOS:
cat > /tmp/parabok-variants.yaml <<'EOF_V'
c_compiler: [clang]
c_compiler_version: ["18"]
c_stdlib: [macosx_deployment_target]
c_stdlib_version: ["11.0"]
rust_compiler: [rust]
EOF_V

rattler-build build -r addons/conda/recipe.yaml -m /tmp/parabok-variants.yaml -c conda-forge
```

> **On each new Parabok release tag:** bump `context.version` and update `source.sha256` in `recipe.yaml` (`curl -sL https://github.com/samuraisatoshi/parabok/archive/refs/tags/v<ver>.tar.gz | shasum -a 256`).
