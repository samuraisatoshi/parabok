#!/usr/bin/env bash
# Tests check-train-trailers.sh on a throwaway repository. Rules: CONTRIBUTING.md section 4.
set -euo pipefail

script="$(cd "$(dirname "$0")/.." && pwd)/check-train-trailers.sh"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
cd "$work"

git init -q -b next .
git config user.email test@example.com
git config user.name test
commit() { echo "$1" >>f; git add f; git commit -q -m "$1"; git rev-parse HEAD; }

bug="$(commit bug)"
git branch rc/v0.2.0
fix="$(commit fix)"
later="$(commit later)"
git switch -q -c side "$bug"
side="$(commit side)"
git switch -q next
git update-ref refs/remotes/origin/next next
git update-ref refs/remotes/origin/rc/v0.2.0 rc/v0.2.0

failed=0
check() { # name expected(ok|fail) needle body
  local name="$1" expected="$2" needle="$3" body="$4" status=0
  BASE_REF=rc/v0.2.0 PR_BODY="$body" "$script" >/dev/null 2>"$work/err" || status=$?
  if [[ "$expected" == ok && $status -ne 0 ]]; then
    echo "FAIL $name: expected ok"; cat "$work/err"; failed=1
  elif [[ "$expected" == fail ]] && { [[ $status -eq 0 ]] || ! grep -qF -- "$needle" "$work/err"; }; then
    echo "FAIL $name: expected failure naming '$needle'"; cat "$work/err"; failed=1
  else
    echo "ok   $name"
  fi
}

check "fix with cherry-pick trace" ok "" "$(printf 'Fixes: %s\n(cherry picked from commit %s)' "$bug" "$fix")"
check "fix with upstream n/a" ok "" "$(printf 'Fixes: %s\nUpstream: n/a - code removed on next' "$bug")"
check "release trailer" ok "" "Release: v0.2.0"
check "CRLF body" ok "" "$(printf 'Fixes: %s\r\n(cherry picked from commit %s)\r\n' "$bug" "$fix")"
check "no trailer" fail "missing trailer" "just prose"
check "no trace" fail "missing trace" "Fixes: $bug"
check "unknown fixes sha" fail "not a known commit" "$(printf 'Fixes: deadbee\nUpstream: n/a - x')"
check "defect absent from base" fail "does not exist there" "$(printf 'Fixes: %s\nUpstream: n/a - x' "$later")"
check "pick not on next" fail "did not land upstream first" "$(printf 'Fixes: %s\n(cherry picked from commit %s)' "$bug" "$side")"
check "fixes and release together" fail "not both" "$(printf 'Fixes: %s\nRelease: v0.2.0\nUpstream: n/a - x' "$bug")"

exit "$failed"
