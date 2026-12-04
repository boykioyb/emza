#!/usr/bin/env bash
# usage: start-node.sh NAME CAPS [TOKEN]   (TOKEN only for the first start; later starts reuse the stored identity)
# The node's real exit code is written to $P11_DIR/node-NAME.exit when it ends. Stays in the foreground of the wrapper only briefly.
set -u; . "$(dirname "$0")/lib.sh"; need_dir
start_node "$1" "$2" "${3:-}"; echo "node $1 pid=$(cat "$P11_DIR/node-$1.pid")"
