#!/usr/bin/env bash
# Applies the release-train rulesets (main, next, rc/*, stable/*) to the GitHub repository. Rules: CONTRIBUTING.md.
set -euo pipefail

REPO="${1:-samuraisatoshi/parabok}"
CHECK_CONTEXT="clippy + test"

if [[ -n "${DRY_RUN:-}" ]]; then
  gh() { echo "dry-run: gh $*" >&2; }
fi

echo "[1/3] Allowing squash and merge commits (rulesets pick one per branch) on $REPO..."
gh api -X PATCH "repos/$REPO" \
  -F allow_squash_merge=true \
  -F allow_merge_commit=true \
  -F allow_rebase_merge=false \
  -F delete_branch_on_merge=true \
  -f squash_merge_commit_title=PR_TITLE \
  -f squash_merge_commit_message=PR_BODY \
  -f merge_commit_title=PR_TITLE \
  -f merge_commit_message=PR_BODY >/dev/null

echo "[2/3] Enabling private vulnerability reporting..."
gh api -X PUT "repos/$REPO/private-vulnerability-reporting" >/dev/null || true

upsert_ruleset() {
  local name="$1"
  local payload="$2"
  local existing_id
  if [[ -n "${DRY_RUN:-}" ]]; then
    printf '%s\n' "$payload"
    return
  fi
  existing_id="$(gh api "repos/$REPO/rulesets" --jq ".[] | select(.name == \"$name\") | .id" | head -n 1 || true)"
  if [[ -n "$existing_id" ]]; then
    echo "  Updating ruleset '$name' (id=$existing_id)..."
    gh api -X PUT "repos/$REPO/rulesets/$existing_id" --input - <<<"$payload" >/dev/null
  else
    echo "  Creating ruleset '$name'..."
    gh api -X POST "repos/$REPO/rulesets" --input - <<<"$payload" >/dev/null
  fi
}

pr_and_ci() {
  local name="$1" include="$2"
  cat <<JSON
{
  "name": "$name",
  "target": "branch",
  "enforcement": "active",
  "bypass_actors": [],
  "conditions": { "ref_name": { "include": $include, "exclude": [] } },
  "rules": [
    { "type": "deletion" },
    { "type": "non_fast_forward" },
    {
      "type": "pull_request",
      "parameters": {
        "required_approving_review_count": 0,
        "dismiss_stale_reviews_on_push": true,
        "require_code_owner_review": false,
        "require_last_push_approval": false,
        "required_review_thread_resolution": true
      }
    },
    {
      "type": "required_status_checks",
      "parameters": {
        "strict_required_status_checks_policy": true,
        "do_not_enforce_on_create": true,
        "required_status_checks": [ { "context": "$CHECK_CONTEXT" } ]
      }
    }
  ]
}
JSON
}

codeowner() {
  local name="$1" include="$2" methods="$3"
  cat <<JSON
{
  "name": "$name",
  "target": "branch",
  "enforcement": "active",
  "bypass_actors": [
    { "actor_id": 5, "actor_type": "RepositoryRole", "bypass_mode": "pull_request" }
  ],
  "conditions": { "ref_name": { "include": $include, "exclude": [] } },
  "rules": [
    {
      "type": "pull_request",
      "parameters": {
        "required_approving_review_count": 1,
        "dismiss_stale_reviews_on_push": true,
        "require_code_owner_review": true,
        "require_last_push_approval": true,
        "required_review_thread_resolution": true,
        "allowed_merge_methods": $methods
      }
    }
  ]
}
JSON
}

retire_ruleset() {
  local name="$1" existing_id
  if [[ -n "${DRY_RUN:-}" ]]; then
    echo "dry-run: retire ruleset '$name' if present" >&2
    return
  fi
  existing_id="$(gh api "repos/$REPO/rulesets" --jq ".[] | select(.name == \"$name\") | .id" | head -n 1 || true)"
  if [[ -n "$existing_id" ]]; then
    echo "  Retiring ruleset '$name' (id=$existing_id)..."
    gh api -X DELETE "repos/$REPO/rulesets/$existing_id" >/dev/null
  fi
}

echo "[3/3] Applying release-train rulesets (main, next, rc/*, stable/*)..."
MAIN='["refs/heads/main"]'
NEXT='["refs/heads/next"]'
RELEASE='["refs/heads/rc/*", "refs/heads/stable/*"]'
upsert_ruleset "main-mandatory-pr-and-ci" "$(pr_and_ci main-mandatory-pr-and-ci "$MAIN")"
upsert_ruleset "main-codeowner-approval" "$(codeowner main-codeowner-approval "$MAIN" '["merge"]')"
upsert_ruleset "next-mandatory-pr-and-ci" "$(pr_and_ci next-mandatory-pr-and-ci "$NEXT")"
upsert_ruleset "next-codeowner-approval" "$(codeowner next-codeowner-approval "$NEXT" '["squash"]')"
upsert_ruleset "release-branches-mandatory-pr-and-ci" "$(pr_and_ci release-branches-mandatory-pr-and-ci "$RELEASE")"
upsert_ruleset "release-branches-codeowner-approval" "$(codeowner release-branches-codeowner-approval "$RELEASE" '["squash", "merge"]')"
retire_ruleset "next-and-rc-mandatory-pr-and-ci"
retire_ruleset "next-and-rc-codeowner-approval"

echo "Rulesets on $REPO:"
gh api "repos/$REPO/rulesets" --jq '.[] | {id, name, enforcement}'
