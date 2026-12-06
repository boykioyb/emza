#!/usr/bin/env bash
# M3-T48: one-command M3 exit-gate evaluation. Rows that need a real account, real machine, or
# owner action are reported BLOCKED-USER instead of being silently skipped. Rows without enough
# evidence are NOT RUN or PARTIAL; only directly proven rows are PASS.
set -u
cd "$(dirname "$0")/.."

LOG_DIR="$(mktemp -d /tmp/emza-m3-exit.XXXXXX)"
trap 'rm -rf "$LOG_DIR"' EXIT
rows=()
failures=0

add() { rows+=("$1 | $2 | $3"); }
run_gate() {
    local id="$1" label="$2" cmd="$3"
    local log="$LOG_DIR/$id.log"
    if timeout 600 bash -c "$cmd" >"$log" 2>&1; then
        add "$id" "PASS" "$label"
    else
        add "$id" "FAIL" "$label (log: $log)"
        failures=$((failures + 1))
    fi
}

# G3-1 is a two-machine external gate, not a local command.
add "G3-1" "BLOCKED-USER" "real supported provider end-to-end requires real accounts/machine/cost authorization"

run_gate "G3-2" "provider packages run from the hashed registry directory" \
    "cargo test -p emza-server --locked wiring::tests::packages"
if timeout 600 bash -c "cargo test -p emza-plugin-host --locked --test account_env && cargo test -p emza-server --locked wiring::tests::accounts" >"$LOG_DIR/G3-3.log" 2>&1; then
    add "G3-3" "PARTIAL" "automated environment/filesystem isolation passes; real Keychain remains BLOCKED-USER"
else
    add "G3-3" "FAIL" "account isolation tests failed (log: $LOG_DIR/G3-3.log)"
    failures=$((failures + 1))
fi
run_gate "G3-4" "client close, daemon kill/restart, lost-run sweep, and contiguous replay" \
    "scripts/e2e-slice.sh --real"

# Secret scan and redaction unit evidence exist, but the full planted-sentinel negative-control
# acceptance (M3-T42) is not implemented yet; do not upgrade this row manually without that test.
if timeout 600 scripts/secret-scan.sh >"$LOG_DIR/G3-5.log" 2>&1; then
    add "G3-5" "PARTIAL" "secret scan passes; full e2e planted-sentinel negative control still missing"
else
    add "G3-5" "FAIL" "secret scan failed (log: $LOG_DIR/G3-5.log)"
    failures=$((failures + 1))
fi

run_gate "G3-6" "Claude/Codex contract, security, spawn, and mapping fixture suites" \
    "cargo test -p emza-providers-claude-code -p emza-providers-codex -p emza-plugin-host --locked --no-fail-fast"
# The same fixture suites prove replay/schema behavior, not real-provider behavior.
if timeout 600 bash -c "cargo test -p emza-providers-claude-code -p emza-providers-codex --locked --no-fail-fast" >"$LOG_DIR/G3-7.log" 2>&1; then
    add "G3-7" "PARTIAL" "provider evidence is fixture/schema/replay based; real provider remains BLOCKED-USER"
else
    add "G3-7" "FAIL" "provider fixture suite failed (log: $LOG_DIR/G3-7.log)"
    failures=$((failures + 1))
fi

# The desktop currently has no M3 account/Leader screens, so there is no honest UI command to run.
add "G3-8" "NOT RUN" "solo-Leader UI/account/onboarding/inspector evidence is not implemented"
add "G3-9" "NOT RUN" "localization/IME M3 headless evidence is not wired; real-machine IME remains BLOCKED-USER"
add "G3-10" "BLOCKED-USER" "real window/accessibility evidence requires real macOS hardware"

if timeout 600 bash -c "cargo fmt --all -- --check && cargo clippy --workspace --all-targets --locked -- -D warnings && cargo test --workspace --locked --no-fail-fast" >"$LOG_DIR/G3-11.log" 2>&1; then
    add "G3-11" "PARTIAL" "workspace fmt/clippy/test passes; release-check composition is not yet wired"
else
    add "G3-11" "FAIL" "workspace validation failed (log: $LOG_DIR/G3-11.log)"
    failures=$((failures + 1))
fi
add "G3-12" "NOT RUN" "ADR-0002/0003/0013 status reconciliation is not yet done"

printf '%s\n' 'M3 exit gate'
printf '%s\n' 'row | verdict | evidence'
printf '%s\n' '--- | --- | ---'
printf '%s\n' "${rows[@]}"
if [ "$failures" -ne 0 ]; then
    echo 'M3-EXIT-GATE: FAIL'
    exit 1
fi
echo 'M3-EXIT-GATE: CONDITIONAL-PASS-ONLY (M3 is not DONE while PARTIAL/NOT RUN/BLOCKED-USER rows remain)'
