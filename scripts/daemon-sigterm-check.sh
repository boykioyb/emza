#!/usr/bin/env bash
# M2-T08b regression: emza-server on SIGTERM removes its socket, reaps the provider, exits 0.
# Also checks the startup refusals: stable without EMZA_PROVIDER (78, real cause named), the mock on stable
# (78, by its provider name and by its package id: R2-44), a package that is not installed on dev (78, fixed
# sentence). The provider is a package of the registry on dev/test, started from the hashed directory under
# the database's `.packages` directory. No network, no credentials. Exit 0 pass, 1 fail.
set -uo pipefail
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true CARGO_TERM_COLOR=never
cargo build --offline --locked -q -p emza-server -p emza-providers-mock || exit 1
BIN="$(pwd -P)/target/debug/emza-server"
T="$(mktemp -d /tmp/emza-sig.XXXXXX)"; mkdir -p "$T/db"; chmod 700 "$T/db"
FAILS=0; P=""
trap '[ -n "$P" ] && kill -9 "$P" 2>/dev/null; rm -rf "$T"' EXIT
chk() { if [ "$2" = "$3" ]; then echo "PASS  $1 ($3)"; else echo "FAIL  $1: got $2, want $3"; FAILS=$((FAILS+1)); fi; }

EMZA_CHANNEL=test EMZA_DB="$T/db/d.sqlite" EMZA_SOCKET="$T/s.sock" "$BIN" 2>"$T/log" & P=$!
for _ in $(seq 1 50); do [ -S "$T/s.sock" ] && break; sleep 0.1; done
chk "socket mode" "$(stat -f %Lp "$T/s.sock" 2>/dev/null || stat -c %a "$T/s.sock")" 600
kill -TERM "$P"
for _ in $(seq 1 100); do kill -0 "$P" 2>/dev/null || break; sleep 0.1; done
if kill -0 "$P" 2>/dev/null; then chk "daemon exited within 10s of SIGTERM" still-running exited; kill -9 "$P"; fi
wait "$P"; chk "exit code after SIGTERM" "$?" 0; P=""
chk "socket removed" "$([ -e "$T/s.sock" ] && echo left || echo removed)" removed
# The provider runs from `<db>.packages/packages/<digest>/` (R2-44): match that directory, so the check is about
# this daemon's provider and not about any other mock process on the machine.
chk "provider reaped" "$(pgrep -f "$T/db/d.sqlite.packages/packages/" | wc -l | tr -d ' ')" 0

msg="$(env -u EMZA_CHANNEL -u EMZA_PROVIDER EMZA_DB="$T/db/d.sqlite" EMZA_SOCKET="$T/s2.sock" "$BIN" 2>&1)"; rc=$?
chk "stable without provider: exit" "$rc" 78
case "$msg" in *"EMZA_PROVIDER is not set"*) chk "stable without provider: names EMZA_PROVIDER" ok ok;; *) chk "stable without provider: names EMZA_PROVIDER" "$msg" ok;; esac
EMZA_PROVIDER=mock EMZA_DB="$T/db/d.sqlite" EMZA_SOCKET="$T/s2.sock" "$BIN" >/dev/null 2>&1; chk "mock on stable: exit" "$?" 78
EMZA_PROVIDER=emza/mock-provider EMZA_PROVIDER_PROGRAM="$T/none" EMZA_DB="$T/db/d.sqlite" EMZA_SOCKET="$T/s2.sock" "$BIN" >/dev/null 2>&1; chk "mock package id on stable: exit" "$?" 78
msg="$(EMZA_CHANNEL=dev EMZA_PROVIDER=acme/none EMZA_DB="$T/db/d.sqlite" EMZA_SOCKET="$T/s3.sock" "$BIN" 2>&1)"; rc=$?
chk "dev, package not installed: exit" "$rc" 78
case "$msg" in *"provider package is not installed"*) chk "dev, package not installed: fixed sentence" ok ok;; *) chk "dev, package not installed: fixed sentence" "$msg" ok;; esac
EMZA_CHANNEL=dev EMZA_PROVIDER_PROGRAM="$T/none" EMZA_DB="$T/db/d.sqlite" EMZA_SOCKET="$T/s3.sock" "$BIN" >/dev/null 2>&1; chk "dev with EMZA_PROVIDER_PROGRAM: exit" "$?" 78
[ "$FAILS" -eq 0 ] && echo "DAEMON-SIGTERM-CHECK: PASS" || { echo "DAEMON-SIGTERM-CHECK: FAIL ($FAILS)"; exit 1; }
