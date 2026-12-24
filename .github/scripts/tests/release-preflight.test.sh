#!/usr/bin/env bash
# Tests release-preflight.sh on a throwaway repository. Rules: CONTRIBUTING.md section 5.
set -euo pipefail

script="$(cd "$(dirname "$0")/.." && pwd)/release-preflight.sh"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
git init -q --bare "$work/origin.git"
git clone -q "$work/origin.git" "$work/repo" 2>/dev/null
cd "$work/repo"
git config user.email test@example.com
git config user.name test
git switch -q -c main

mkdir -p docs/releases
printf '[workspace]\nversion = "0.2.0"\n' >Cargo.toml
echo notes >docs/releases/v0.2.0.md
git add -A
git commit -q -m base
base_sha="$(git rev-parse HEAD)"
git push -q origin main
git switch -q -c rc/v0.2.0
echo rc >>docs/releases/v0.2.0.md
git commit -q -am rc
rc_sha="$(git rev-parse HEAD)"
git push -q origin rc/v0.2.0
git switch -q main
git switch -q -c stray
echo stray >stray
git add stray
git commit -q -m stray
stray_sha="$(git rev-parse HEAD)"
git push -q origin stray
git switch -q main

failed=0
check() { # name expected(ok|fail) needle tag sha [output-needle]
  local name="$1" expected="$2" needle="$3" tag="$4" sha="$5" want="${6:-}" status=0
  : >"$work/out"
  git checkout -q --detach "$sha"
  TAG="$tag" GITHUB_SHA="$sha" GITHUB_OUTPUT="$work/out" "$script" >/dev/null 2>"$work/err" || status=$?
  if [[ "$expected" == ok ]] && { [[ $status -ne 0 ]] || { [[ -n "$want" ]] && ! grep -qF -- "$want" "$work/out"; }; }; then
    echo "FAIL $name: expected ok with '$want'"; cat "$work/err" "$work/out"; failed=1
  elif [[ "$expected" == fail ]] && { [[ $status -eq 0 ]] || ! grep -qF -- "$needle" "$work/err"; }; then
    echo "FAIL $name: expected failure naming '$needle'"; cat "$work/err"; failed=1
  else
    echo "ok   $name"
  fi
}

check "stable tag on main" ok "" v0.2.0 "$base_sha" "prerelease=false"
check "rc tag on rc branch" ok "" v0.2.0-rc1 "$rc_sha" "prerelease=true"
check "notes path is exported" ok "" v0.2.0-rc2 "$rc_sha" "notes=docs/releases/v0.2.0.md"
check "malformed tag" fail "is not vX.Y.Z" v0.2 "$base_sha"
check "bad rc suffix" fail "is not vX.Y.Z" v0.2.0-beta1 "$base_sha"
check "version mismatch" fail "does not match" v0.3.0 "$base_sha"
check "stable tag off main" fail "neither origin/main" v0.2.0 "$stray_sha"
check "rc tag off rc branch" fail "not reachable from origin/rc/v0.2.0" v0.2.0-rc1 "$stray_sha"

git checkout -q --detach "$base_sha"
git rm -q docs/releases/v0.2.0.md
git commit -q -m "drop notes"
gone="$(git rev-parse HEAD)"
git push -q origin "$gone:refs/heads/main" --force
check "missing notes" fail "missing release notes" v0.2.0 "$gone"

exit "$failed"
