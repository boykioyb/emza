#!/bin/bash
# MOCK of the claude CLI for adapter tests (NOT the real CLI). usage: mock-claude.sh <fixture.jsonl> <delay_seconds>
# Replays a fixture line by line; on SIGINT exits 130 immediately (assumed behaviour, real CLI unverified).
trap 'exit 130' INT TERM
f=$1; d=${2:-0}
while IFS= read -r l; do printf '%s\n' "$l"; [ "$d" != 0 ] && { sleep "$d" & wait $!; }; done < "$f"
