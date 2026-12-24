#!/usr/bin/env bash
# Checks the trailers of a pull request into rc/* or stable/*. Rules: CONTRIBUTING.md section 4.
set -euo pipefail

base="${BASE_REF:?BASE_REF is required}"
body="$(printf '%s' "${PR_BODY:-}" | tr -d '\r')"
next="${NEXT_REF:-origin/next}"
errors=()

lines() { printf '%s\n' "$body" | sed -nE "$1"; }

fixes="$(lines 's/^Fixes: ([0-9a-f]{7,40})$/\1/p')"
release="$(lines 's/^Release: (v[0-9]+\.[0-9]+\.[0-9]+)$/\1/p')"
picks="$(lines 's/^\(cherry picked from commit ([0-9a-f]{40})\)$/\1/p')"
upstream="$(lines 's/^Upstream: n\/a - (.+)$/\1/p')"

if [[ -z "$fixes" && -z "$release" ]]; then
  errors+=("missing trailer: add 'Fixes: <sha>' or 'Release: vX.Y.Z' to the description")
fi
if [[ -n "$fixes" && -n "$release" ]]; then
  errors+=("use either 'Fixes:' or 'Release:', not both")
fi

while IFS= read -r sha; do
  [[ -z "$sha" ]] && continue
  if ! git cat-file -e "${sha}^{commit}" 2>/dev/null; then
    errors+=("Fixes: ${sha} is not a known commit")
  elif ! git merge-base --is-ancestor "$sha" "origin/${base}"; then
    errors+=("Fixes: ${sha} is not in origin/${base}, so the defect does not exist there")
  fi
done <<<"$fixes"

if [[ -n "$fixes" ]]; then
  if [[ -z "$picks" && -z "$upstream" ]]; then
    errors+=("missing trace: add '(cherry picked from commit <sha>)' (git cherry-pick -x) or 'Upstream: n/a - <reason>'")
  fi
  while IFS= read -r sha; do
    [[ -z "$sha" ]] && continue
    if ! git cat-file -e "${sha}^{commit}" 2>/dev/null; then
      errors+=("cherry picked from ${sha}: not a known commit")
    elif ! git merge-base --is-ancestor "$sha" "$next"; then
      errors+=("cherry picked from ${sha}: not on ${next}, so the fix did not land upstream first")
    fi
  done <<<"$picks"
fi

if ((${#errors[@]} > 0)); then
  echo "Pull request into ${base} breaks the release train trailers:" >&2
  printf '  - %s\n' "${errors[@]}" >&2
  exit 1
fi
echo "Trailers ok for ${base}"
