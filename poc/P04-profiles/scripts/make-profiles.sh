#!/usr/bin/env bash
# P04 POC — create two throwaway, isolated "account profiles" (A and B) for
# the provider-isolation test. Everything lives under a single mktemp -d
# root (printed to stdout, last line "ROOT=<path>"); nothing touches the
# real login Keychain, real $HOME, or any persistent LaunchAgent.
#
# Each profile gets:
#   <root>/profile-{a,b}/home          -> isolated $HOME
#   <root>/profile-{a,b}/config        -> isolated CLAUDE_CONFIG_DIR/CODEX_HOME stand-in
#   <root>/profile-{a,b}/keychain.keychain-db -> a throwaway Keychain file created with
#       `security create-keychain`, NOT added to the login search list
#       (so it is never found by a plain `security find-generic-password`
#       with no explicit keychain path -- only by passing its file path
#       explicitly, which is how a per-profile adapter would use it).
#
# Fake secrets only (Emza test strings, not real credentials of any provider).
set -euo pipefail

ROOT="$(mktemp -d "${TMPDIR:-/tmp}/emza-p04-XXXXXX")"
PASS_A="emza-poc-keychain-pass-A-$$"
PASS_B="emza-poc-keychain-pass-B-$$"

for p in a b; do
  mkdir -p "$ROOT/profile-$p/home" "$ROOT/profile-$p/config"
done

# Fake secrets: Emza test strings, clearly not real provider keys.
SECRET_A="emza-poc-fake-secret-A-7f3c1e9b"
SECRET_B="emza-poc-fake-secret-B-2a88d04f"

cat > "$ROOT/profile-a/config/credentials.json" <<EOF
{"provider": "emza-poc", "profile": "A", "fake_secret": "$SECRET_A"}
EOF
cat > "$ROOT/profile-b/config/credentials.json" <<EOF
{"provider": "emza-poc", "profile": "B", "fake_secret": "$SECRET_B"}
EOF

# Throwaway Keychains in $ROOT (not login.keychain, not added to search list).
security create-keychain -p "$PASS_A" "$ROOT/profile-a/keychain.keychain-db" >/dev/null
security create-keychain -p "$PASS_B" "$ROOT/profile-b/keychain.keychain-db" >/dev/null
security set-keychain-settings "$ROOT/profile-a/keychain.keychain-db"
security set-keychain-settings "$ROOT/profile-b/keychain.keychain-db"
security unlock-keychain -p "$PASS_A" "$ROOT/profile-a/keychain.keychain-db" >/dev/null
security unlock-keychain -p "$PASS_B" "$ROOT/profile-b/keychain.keychain-db" >/dev/null

security add-generic-password -a "emza-poc" -s "emza-poc-service" -w "$SECRET_A" \
  "$ROOT/profile-a/keychain.keychain-db" >/dev/null
security add-generic-password -a "emza-poc" -s "emza-poc-service" -w "$SECRET_B" \
  "$ROOT/profile-b/keychain.keychain-db" >/dev/null

echo "profile_a_home=$ROOT/profile-a/home"
echo "profile_a_config=$ROOT/profile-a/config"
echo "profile_a_keychain=$ROOT/profile-a/keychain.keychain-db"
echo "profile_b_home=$ROOT/profile-b/home"
echo "profile_b_config=$ROOT/profile-b/config"
echo "profile_b_keychain=$ROOT/profile-b/keychain.keychain-db"
echo "ROOT=$ROOT"
