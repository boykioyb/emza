#!/usr/bin/env bash
# T26 evidence: chat + composer on the Rune kit, offscreen @2x, mock scenario `normal` at 10 s,
# the reply seeded with a Markdown sample (`EMZA_DEV_REPLY_MD`: heading, list, code, table, link).
# Dark, light and HC dark at 1440x900, plus a streaming frame (4 s, unclosed fence is not seeded)
# and the composer growing (draft in prefs is not possible offscreen: the plain frame is shown).
# Copy of the T25 script; it only writes under the T26 folder and a scratch dir.
set -u
E=docs/delivery/runs/M2/evidence/T26-chat-composer
W=${T26_SCRATCH:-/tmp/emza-t26-snap}
rm -rf "$W" && mkdir -p "$W" "$E/snaps"
: > $E/snap-commands.log
prefs() { local d=$W/prefs-$1; mkdir -p "$d"; { [ "${2:-}" = 1 ] && echo high_contrast=true; } > "$d/shell-prefs.txt"; echo "$d"; }
run() { # name size theme prefsdir at-ms extra-env...
  local name=$1 size=$2 theme=$3 pd=$4 at=$5; shift 5
  cmd="env EMZA_PREFS_DIR=$pd EMZA_CHAT_SCENARIO=normal EMZA_CHAT_AT_MS=$at $* target/debug/emza-desktop --theme $theme --size $size --scale 2 --at 2.0 --snap $E/snaps/$name.png --tree $E/snaps/$name.tree.txt"
  echo "\$ $cmd" >> $E/snap-commands.log
  eval "$cmd" >> $E/snap-commands.log 2>&1
  echo "exit=$?" >> $E/snap-commands.log
}
run chat-dark   1440x900 dark  "$(prefs d)"   10000 EMZA_DEV_REPLY_MD=1
run chat-light  1440x900 light "$(prefs l)"   10000 EMZA_DEV_REPLY_MD=1
run chat-hc     1440x900 dark  "$(prefs h 1)" 10000 EMZA_DEV_REPLY_MD=1
run stream-light 1440x900 light "$(prefs s)"  1300  EMZA_DEV_REPLY_MD=1
run shell-chat  1440x900 light "$(prefs t)"   10000
grep -c '^exit=0' $E/snap-commands.log | sed 's/^/snaps with exit 0: /'
grep -c '^exit=' $E/snap-commands.log | sed 's/^/snaps run: /'
