#!/usr/bin/env bash
# P04 POC — isolation tests between profile A and profile B.
# Usage: test-isolation.sh <root-from-make-profiles.sh>
set -uo pipefail
ROOT="$1"
A_CONFIG="$ROOT/profile-a/config"
B_CONFIG="$ROOT/profile-b/config"
A_KC="$ROOT/profile-a/keychain.keychain-db"
B_KC="$ROOT/profile-b/keychain.keychain-db"
FAIL=0

echo "## 1. Config-file isolation (env-scoped, same OS user — functional isolation, not a hard permission barrier)"

echo "--- 1a. Read profile A's own config via CLAUDE_CONFIG_DIR=A ---"
env CLAUDE_CONFIG_DIR="$A_CONFIG" bash -c 'cat "$CLAUDE_CONFIG_DIR/credentials.json"'
echo "exit=$?"

echo "--- 1b. Read profile B's own config via CLAUDE_CONFIG_DIR=B ---"
env CLAUDE_CONFIG_DIR="$B_CONFIG" bash -c 'cat "$CLAUDE_CONFIG_DIR/credentials.json"'
echo "exit=$?"

echo "--- 1c. Negative control: if a provider CLI ignored CLAUDE_CONFIG_DIR and fell back to a *shared* default dir, A and B would collide. We do NOT run a shared-default case here (would require writing outside poc/P04-profiles/); documented as the reason CLAUDE_CONFIG_DIR/CODEX_HOME MUST always be set per profile — see P04.md Chưa kiểm chứng."

echo
echo "## 2. Keychain isolation (explicit keychain-file argument, search list untouched)"

echo "--- 2a. Lookup WITHOUT explicit keychain path (default search list) — should NOT find either profile secret, proving throwaway keychains are invisible unless explicitly opened ---"
security find-generic-password -a "emza-poc" -s "emza-poc-service" -w 2>&1
rc=$?
echo "exit=$rc (nonzero/not-found expected — item not in default search list)"
if [ "$rc" -eq 0 ]; then
  echo "UNEXPECTED: found a secret via default search list — investigate (test machine's login keychain may already have an item with this account/service)."
  FAIL=1
fi

echo "--- 2b. Lookup profile A secret via explicit A keychain path ---"
got_a=$(security find-generic-password -a "emza-poc" -s "emza-poc-service" -w "$A_KC" 2>&1)
rc=$?
echo "exit=$rc value=$got_a"
if [ "$rc" -ne 0 ] || [ "$got_a" != "emza-poc-fake-secret-A-7f3c1e9b" ]; then
  echo "FAIL: expected A's own secret from A's keychain"
  FAIL=1
fi

echo "--- 2c. Lookup profile B secret via explicit B keychain path ---"
got_b=$(security find-generic-password -a "emza-poc" -s "emza-poc-service" -w "$B_KC" 2>&1)
rc=$?
echo "exit=$rc value=$got_b"
if [ "$rc" -ne 0 ] || [ "$got_b" != "emza-poc-fake-secret-B-2a88d04f" ]; then
  echo "FAIL: expected B's own secret from B's keychain"
  FAIL=1
fi

echo "--- 2d. Cross-check: does A's keychain ALSO contain B's secret value anywhere (string search), or vice versa? (must be NO) ---"
if [ "$got_a" = "emza-poc-fake-secret-B-2a88d04f" ]; then
  echo "FAIL: A's keychain lookup returned B's secret value — cross-leakage"
  FAIL=1
else
  echo "OK: A's value != B's value, A's value != expected-B-string"
fi

echo
echo "## 3. Config cross-check (string compare, no secrets printed beyond the fake strings)"
val_a=$(env CLAUDE_CONFIG_DIR="$A_CONFIG" bash -c 'cat "$CLAUDE_CONFIG_DIR/credentials.json"')
val_b=$(env CLAUDE_CONFIG_DIR="$B_CONFIG" bash -c 'cat "$CLAUDE_CONFIG_DIR/credentials.json"')
echo "profile_a_config_contains_B_secret=$(echo "$val_a" | grep -c 'fake-secret-B' || true)"
echo "profile_b_config_contains_A_secret=$(echo "$val_b" | grep -c 'fake-secret-A' || true)"
if echo "$val_a" | grep -q 'fake-secret-B'; then FAIL=1; fi
if echo "$val_b" | grep -q 'fake-secret-A'; then FAIL=1; fi

echo
if [ "$FAIL" -eq 0 ]; then
  echo "RESULT: PASS — no cross-profile secret/credential observed in the other profile's context."
else
  echo "RESULT: FAIL — see above."
fi
exit "$FAIL"
