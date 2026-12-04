#!/usr/bin/env bash
# Lô 22 evidence: the thread screens at the owner's window (1108x716, 1x) after ADR-0027.
#   a-empty      the empty thread of a group per day: head, opening event, the Leader row (light)
#   b-content    a thread with content: the Leader row between the opening event and the first message
#   c-empty-dark the empty thread, dark
#   d-children   the same thread with two child threads that already exist (old data): their links stay,
#                after the Leader row
#   e-feed       the feed: the row of a thread with child threads no longer counts them
#   f-attachments (after only, the app of c17ff33 has no attachments) the Leader row above a message that
#                went with two files (Lô 18's debug hook EMZA_DEV_ATTACH=sent)
# `before` is the app at c17ff33 (the Thread con button, the counts, no Leader row), `after` the app now.
# Usage (repo root): BIN=<binary> snap.sh <before|after>
set -u
SET=${1:-after}
E=docs/delivery/runs/M2/evidence/no-child-threads
W=/tmp/emza-lo22-snap-$SET
OUT=$E/$SET
rm -rf "$W" && mkdir -p "$W/prefs" "$OUT"
: > $OUT/snap-commands.log
printf '' > "$W/prefs/shell-prefs.txt"
run() { # name theme env...
  local name=$1 theme=$2; shift 2
  local cmd="env EMZA_PREFS_DIR=$W/prefs $* ${BIN:?set BIN} --theme $theme --size 1108x716 --scale 1 --at 2.0 --snap $OUT/$name-$theme-1x.png --tree $OUT/$name-$theme-1x.tree.txt"
  echo "\$ $cmd" >> $OUT/snap-commands.log
  eval "$cmd" >> $OUT/snap-commands.log 2>&1
  echo "exit=$?" >> $OUT/snap-commands.log
}
THREAD="EMZA_DEV_ROUTE=thread"
run a-empty      light $THREAD EMZA_DEV_FIXTURE=owner-empty
run b-content    light $THREAD EMZA_CHAT_SCENARIO=normal EMZA_CHAT_AT_MS=10000 EMZA_DEV_REPLY_MD_FILE=$E/scripts/b-reply.md
run c-empty-dark dark  $THREAD EMZA_DEV_FIXTURE=owner-empty
run d-children   light $THREAD EMZA_DEV_FIXTURE=owner-children
run e-feed       light EMZA_CHAT_SCENARIO=normal EMZA_CHAT_AT_MS=10000
[ "$SET" = after ] && run f-attachments light $THREAD EMZA_CHAT_SCENARIO=normal EMZA_CHAT_AT_MS=10000 EMZA_DEV_REPLY_MD_FILE=$E/scripts/b-reply.md EMZA_DEV_ATTACH=sent
grep -c '^exit=0' $OUT/snap-commands.log | sed 's/^/snaps with exit 0: /'
grep -c '^exit=' $OUT/snap-commands.log | sed 's/^/snaps run: /'
