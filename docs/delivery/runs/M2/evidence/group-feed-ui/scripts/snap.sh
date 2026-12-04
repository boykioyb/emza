#!/usr/bin/env bash
# Lô 12 evidence: the group feed screens, offscreen (no real window), @2x, mock scenario `normal` at
# 10 s, `emza-desktop --snap`. The fixture workspace (`workspace::fixture`) has two groups, the
# cards of the first and a root thread with two child threads; `EMZA_DEV_ROUTE=thread` opens that
# thread, `EMZA_DEV_DIALOG=group|group-text|thread|child` opens a creation dialog from the start
# (`--snap` cannot press). Run from the repo root after `cargo build -p emza-desktop`.
set -u
E=docs/delivery/runs/M2/evidence/group-feed-ui
W=${LO12_SCRATCH:-/tmp/emza-lo12-snap}
rm -rf "$W" && mkdir -p "$W" "$E/snaps"
: > $E/snap-commands.log
prefs() { # name [hc] -> dir (file `shell-prefs.txt`: `high_contrast=true` turns HC on)
  local d=$W/prefs-$1; mkdir -p "$d"
  { [ "${2:-}" = 1 ] && echo high_contrast=true; } > "$d/shell-prefs.txt"
  echo "$d"
}
run() { # name size theme prefsdir extra-flags-and-env...
  local name=$1 size=$2 theme=$3 pd=$4; shift 4
  local envs="" flags="" a
  for a in "$@"; do case $a in --*) flags="$flags $a" ;; *) envs="$envs $a" ;; esac; done
  cmd="env EMZA_PREFS_DIR=$pd EMZA_CHAT_SCENARIO=normal EMZA_CHAT_AT_MS=10000$envs target/debug/emza-desktop --theme $theme --size $size --scale 2 --at 2.0$flags --snap $E/snaps/$name.png --tree $E/snaps/$name.tree.txt"
  echo "\$ $cmd" >> $E/snap-commands.log
  eval "$cmd" >> $E/snap-commands.log 2>&1
  echo "exit=$?" >> $E/snap-commands.log
}
for screen in feed thread; do
  route=""; [ $screen = thread ] && route="EMZA_DEV_ROUTE=thread"
  run "1440x900-$screen-dark"  1440x900 dark  "$(prefs $screen-d)"   $route
  run "1440x900-$screen-light" 1440x900 light "$(prefs $screen-l)"   $route
  run "1440x900-$screen-hc"    1440x900 dark  "$(prefs $screen-h 1)" $route
done
# Dialogs (dark): group, group with a name, thread (today's date selected), child (of the fixture thread)
run 1440x900-dialog-group      1440x900 dark "$(prefs dg)"  EMZA_DEV_DIALOG=group
run 1440x900-dialog-group-text 1440x900 dark "$(prefs dgt)" EMZA_DEV_DIALOG=group-text
run 1440x900-dialog-thread     1440x900 dark "$(prefs dt)"  EMZA_DEV_DIALOG=thread
run 1440x900-dialog-child      1440x900 dark "$(prefs dc)"  EMZA_DEV_DIALOG=child
# Narrow window: the feed and the thread under 560 (the sidebar is a drawer)
run 420x900-feed-dark   420x900 dark "$(prefs n1)"
run 420x900-thread-dark 420x900 dark "$(prefs n2)" EMZA_DEV_ROUTE=thread
# The ⌘K palette lists groups; the drawer lists the groups too
run 1440x900-palette-dark 1440x900 dark "$(prefs p1)" EMZA_DEV_PALETTE=1
run 540x900-drawer-open-dark 540x900 dark "$(prefs p2)" EMZA_DEV_DRAWER=1
grep -c '^exit=0' $E/snap-commands.log | sed 's/^/snaps with exit 0: /'
grep -c '^exit=' $E/snap-commands.log | sed 's/^/snaps run: /'
