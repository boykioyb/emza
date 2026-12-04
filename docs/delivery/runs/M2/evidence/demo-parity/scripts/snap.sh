#!/usr/bin/env bash
# Lô 17 evidence: the feed, the empty group and the thread (with a reply rich in Markdown, a code
# block: `demo-reply.md`, read with the debug hook EMZA_DEV_REPLY_MD_FILE), light and dark
# at --scale 1 and --scale 2, offscreen with `emza-desktop --snap`; window 1280x820 as the Rune demo.
# Usage (repo root, after `cargo build -p emza-desktop`): snap.sh
# `before/` of the feed and the empty group is Lô 19's `opencode-theme/after/`, of the thread Lô 20's
# `slack-thread/after/` (the same code as `c3d4adb`), so no second run of the old binary.
set -u
E=docs/delivery/runs/M2/evidence/demo-parity
W=${LO17_SCRATCH:-/tmp/emza-lo17-snap}
OUT=$E/after
RICH=$E/scripts/demo-reply.md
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
    run empty  $theme $scale EMZA_DEV_EMPTY=1
    run feed   $theme $scale
    run thread $theme $scale EMZA_DEV_ROUTE=thread
    run thread-rich $theme $scale EMZA_DEV_ROUTE=thread EMZA_DEV_REPLY_MD_FILE=$RICH
  done
done
grep -c '^exit=0' $OUT/snap-commands.log | sed 's/^/snaps with exit 0: /'
grep -c '^exit=' $OUT/snap-commands.log | sed 's/^/snaps run: /'
