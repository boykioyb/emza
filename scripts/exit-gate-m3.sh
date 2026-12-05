#!/usr/bin/env bash
# Canonical M3-T48 entry point; the implementation is `m3-exit-gate.sh`.
exec "$(dirname "$0")/m3-exit-gate.sh" "$@"
