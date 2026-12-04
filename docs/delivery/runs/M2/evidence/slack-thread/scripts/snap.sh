#!/usr/bin/env bash
# Lô 20 evidence: the thread screen as a Slack thread, light and dark at --scale 1 and --scale 2,
# offscreen with `emza-desktop --snap`; same mock (`normal`, 10 s) and window (1280x820) as Lô 19.
# Usage (repo root, after `cargo build -p emza-desktop`): snap.sh
# `before/` is Lô 19's `opencode-theme/after/thread-*` (the thread as `4e4b618` draws it), so no
# second run of the old binary.
set -u
E=docs/delivery/runs/M2/evidence/slack-thread
W=${LO20_SCRATCH:-/tmp/emza-lo20-snap}
OUT=$E/after
rm -rf "$W" && mkdir -p "$W/prefs" "$OUT"
: > $OUT/snap-commands.log
printf '' > "$W/prefs/shell-prefs.txt"
run() { # name theme scale env...
  local name=$1 theme=$2 scale=$3; shift 3
  local cmd="env EMZA_PREFS_DIR=$W/prefs EMZA_CHAT_SCENARIO=normal EMZA_CHAT_AT_MS=10000 $* target/debug/emza-desktop --theme $theme --size 1280x820 --scale $scale --at 2.0 --snap $OUT/$name-$theme-${scale}x.png --tree $OUT/$name-$theme-${scale}x.tree.txt"
  echo "\$ $cmd" >> $OUT/snap-commands.log
  eval "$cmd" >> $OUT/snap-commands.log 2>&1
  echo "exit=$?" >> $OUT/snap-commands.log
}
for theme in light dark; do
  for scale in 1 2; do
    run thread $theme $scale EMZA_DEV_ROUTE=thread
  done
done
grep -c '^exit=0' $OUT/snap-commands.log | sed 's/^/snaps with exit 0: /'
grep -c '^exit=' $OUT/snap-commands.log | sed 's/^/snaps run: /'
