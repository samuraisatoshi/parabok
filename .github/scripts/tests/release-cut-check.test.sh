#!/usr/bin/env bash
# Tests release-cut-check.sh on a throwaway repository. Rules: CONTRIBUTING.md section 2.
set -euo pipefail

script="$(cd "$(dirname "$0")/.." && pwd)/release-cut-check.sh"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
git init -q --bare "$work/origin.git"
git clone -q "$work/origin.git" "$work/repo" 2>/dev/null
cd "$work/repo"
git config user.email test@example.com
git config user.name test
git switch -q -c next
mkdir -p docs/releases
printf '[workspace]\nversion = "0.2.0"\n' >Cargo.toml
for v in 0.2.0 0.4.0 0.5.0; do echo notes >"docs/releases/v$v.md"; done
git add -A
git commit -q -m base
git push -q origin next
git push -q origin HEAD:refs/heads/rc/v0.4.0
git update-ref refs/tags/v0.5.0 HEAD
git push -q origin v0.5.0

failed=0
check() { # name expected(ok|fail) needle version
  local name="$1" expected="$2" needle="$3" version="$4" status=0
  VERSION="$version" "$script" >/dev/null 2>"$work/err" || status=$?
  if [[ "$expected" == ok && $status -ne 0 ]]; then
    echo "FAIL $name: expected ok"; cat "$work/err"; failed=1
  elif [[ "$expected" == fail ]] && { [[ $status -eq 0 ]] || ! grep -qF -- "$needle" "$work/err"; }; then
    echo "FAIL $name: expected failure naming '$needle'"; cat "$work/err"; failed=1
  else
    echo "ok   $name"
  fi
}

check "matching version" ok "" 0.2.0
check "patch version" fail "patch releases come from stable" 0.2.1
check "malformed version" fail "is not X.Y.0" 0.2
check "version differs from Cargo.toml" fail "does not equal" 0.3.0

sed -i.bak 's/0.2.0/0.4.0/' Cargo.toml && rm Cargo.toml.bak
check "rc branch exists" fail "already exists" 0.4.0
sed -i.bak 's/0.4.0/0.5.0/' Cargo.toml && rm Cargo.toml.bak
check "tag exists" fail "tag v0.5.0 already exists" 0.5.0
sed -i.bak 's/0.5.0/0.6.0/' Cargo.toml && rm Cargo.toml.bak
check "notes missing" fail "missing release notes" 0.6.0

exit "$failed"
