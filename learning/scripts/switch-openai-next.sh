#!/usr/bin/env bash
set -euo pipefail

BASE="$HOME/.local/share/opencode"
ACTIVE="$BASE/auth.json"
STORE="$BASE/auth-openai-accounts.json"

# extract email from JWT
CURRENT_EMAIL=$(jq -r '
  .openai.access
  | split(".")[1]
  | @base64d
  | fromjson
  | ."https://api.openai.com/profile".email
' "$ACTIVE")

# load accounts
COUNT=$(jq '.accounts | length' "$STORE")

if [[ "$COUNT" -eq 0 ]]; then
  echo "No accounts configured"
  exit 1
fi

# find index
INDEX=$(jq --arg email "$CURRENT_EMAIL" '
  .accounts
  | map(.email == $email)
  | index(true)
' "$STORE")

# default to -1 if not found
INDEX=${INDEX:--1}

NEXT_INDEX=$(( (INDEX + 1) % COUNT ))

# write back updated active tokens
jq --arg email "$CURRENT_EMAIL" '
  .accounts |= map(
    if .email == $email then
      .openai = input.openai
    else .
    end
  )
' "$STORE" "$ACTIVE" > "$STORE.tmp"
mv "$STORE.tmp" "$STORE"

# activate next account
NEXT=$(jq --argjson i "$NEXT_INDEX" '.accounts[$i]' "$STORE")

jq '.openai = input.openai' "$ACTIVE" <(echo "$NEXT") > "$ACTIVE.tmp"
mv "$ACTIVE.tmp" "$ACTIVE"

ALIAS=$(echo "$NEXT" | jq -r '.alias')
EMAIL=$(echo "$NEXT" | jq -r '.email')

echo "Active OpenAI account: $ALIAS ($EMAIL)"
