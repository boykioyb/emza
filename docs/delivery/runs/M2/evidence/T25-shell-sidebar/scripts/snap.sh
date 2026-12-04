#!/usr/bin/env bash
# T25 evidence: the "after" snaps of the shell, sidebar and header on the Rune kit. Offscreen (no
# real window), @2x, mock scenario `normal` at 10 s, `emza-desktop --snap`. Each set has its own
# prefs dir (file `shell-prefs.txt`: `sidebar_collapsed=true` collapses the sidebar to the rail,
# `high_contrast=true` turns HC on). Run from the repo root after `cargo build -p emza-desktop`.
# Copy of the T24 script: this one writes only under the T25 evidence folder and a scratch dir, and
# never touches the T24 folder or its snap-commands.log.
set -u
E=docs/delivery/runs/M2/evidence/T25-shell-sidebar
W=${T25_SCRATCH:-/tmp/emza-t25-snap}
rm -rf "$W" && mkdir -p "$W" "$E/snaps"
: > $E/snap-commands.log
prefs() { # name [collapsed] [hc] -> dir
  local d=$W/prefs-$1; mkdir -p "$d"
  { [ "${2:-}" = 1 ] && echo sidebar_collapsed=true; [ "${3:-}" = 1 ] && echo high_contrast=true; } > "$d/shell-prefs.txt"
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
# 1440x900 and 420x900: dark, light, HC dark, each with the sidebar open and collapsed (12 snaps)
for size in 1440x900 420x900; do
  for state in open collapsed; do
    c=0; [ $state = collapsed ] && c=1
    run "$size-dark-$state"  $size dark  "$(prefs d-$size-$state $c 0)"
    run "$size-light-$state" $size light "$(prefs l-$size-$state $c 0)"
    run "$size-hc-$state"    $size dark  "$(prefs h-$size-$state $c 1)"
  done
done
# 900 (floating inspector), 700 (rail), 540 (drawer layout; and the drawer open), dark, sidebar open
run 900x900-dark-inspector 900x900 dark "$(prefs m900)" EMZA_DEV_INSPECTOR=1
run 700x900-dark-rail      700x900 dark "$(prefs m700)"
run 540x900-dark-drawer    540x900 dark "$(prefs m540)"
run 540x900-dark-drawer-open 540x900 dark "$(prefs m540o)" EMZA_DEV_DRAWER=1
# The two surfaces the T24 set covers, for the before/after composites: light 1440 shell, 540 drawer
run shell-chat 1440x900 light "$(prefs s1)"
run drawer     540x900  light "$(prefs s2)" EMZA_DEV_DRAWER=1
# Settings screen (`EMZA_DEV_SETTINGS`), after the header went from 44 to 48 pt (`size::HEADER`): dark, light, HC
run settings-1440-dark  1440x900 dark  "$(prefs st-d)" EMZA_DEV_SETTINGS=1
run settings-1440-light 1440x900 light "$(prefs st-l)" EMZA_DEV_SETTINGS=1
run settings-1440-hc    1440x900 dark  "$(prefs st-h 0 1)" EMZA_DEV_SETTINGS=1
# --chrome draws the traffic-light zone: dark, 1440 / 700 / 420, sidebar open and collapsed
for size in 1440x900 700x900 420x900; do
  for state in open collapsed; do
    c=0; [ $state = collapsed ] && c=1
    run "chrome-$size-$state" $size dark "$(prefs c-$size-$state $c 0)" --chrome
  done
done
grep -c '^exit=0' $E/snap-commands.log | sed 's/^/snaps with exit 0: /'
grep -c '^exit=' $E/snap-commands.log | sed 's/^/snaps run: /'
