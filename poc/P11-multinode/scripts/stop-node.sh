#!/usr/bin/env bash
# graceful stop (SIGTERM). usage: stop-node.sh NAME
set -u; . "$(dirname "$0")/lib.sh"; need_dir
stop_node "$1"; echo "node $1 SIGTERM"
