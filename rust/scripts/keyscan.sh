#!/usr/bin/env bash
# Key-pattern search over the branch diff, run before every push (CLAUDE.md: "Search before every push").
# Prints file names or variable names only, never the matching text or a key value.
set -euo pipefail
base="${1:-origin/claude/youtube-agent-skill-48ifal}"
cd "$(git rev-parse --show-toplevel)"
d=$(git diff "$base"...HEAD)
pattern='hf_[A-Za-z0-9]{30,}|AIza[0-9A-Za-z_-]{35}|ya29\.[0-9A-Za-z_-]{20,}|1//0[0-9A-Za-z_-]{30,}|sk_[0-9a-f]{40,}|EAA[0-9A-Za-z]{60,}|-----BEGIN [A-Z ]*PRIVATE KEY'
if grep -qE -- "$pattern" <<<"$d"; then
  echo "keyscan: key-like text found in these files:"
  git diff --name-only "$base"...HEAD | while read -r f; do
    if grep -qE -- "$pattern" <<<"$(git diff "$base"...HEAD -- "$f")"; then echo "  $f"; fi
  done
  exit 1
fi
names=(HF_TOKEN HF_READ_TOKEN ELEVENLABS_API_KEY CF_ACCOUNT_ID CF_API_TOKEN CF_ACCOUNT_ID_2 CF_API_TOKEN_2
  CF_WORKERS_TOKEN META_PAGE_TOKEN YT_CLIENT_ID YT_CLIENT_SECRET YT_REFRESH_TOKEN_ADULT YT_CLIENT_ID_MOVIES
  YT_CLIENT_SECRET_MOVIES YT_REFRESH_TOKEN_MOVIES CF_2_Access_Key_ID CF_2_Secret_Access_Key)
for name in "${names[@]}"; do
  value="${!name:-}"
  if [ "${#value}" -ge 8 ] && grep -qF -- "$value" <<<"$d"; then
    echo "keyscan: value of $name found in diff"
    exit 1
  fi
done
echo "keyscan: clean"
