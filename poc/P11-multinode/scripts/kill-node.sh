#!/usr/bin/env bash
# crash simulation (SIGKILL). Prints the kill timestamp (unix ms). usage: kill-node.sh NAME
set -u; . "$(dirname "$0")/lib.sh"; need_dir
kill_node "$1"
