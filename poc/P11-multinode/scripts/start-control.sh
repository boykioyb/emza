#!/usr/bin/env bash
# usage: P11_DIR=/tmp/p11.X start-control.sh [hb_timeout_ms]   (certs generated in $P11_DIR/cp, CA key only in RAM)
set -u; . "$(dirname "$0")/lib.sh"; need_dir
start_cp "${1:-2000}" && echo "control plane up pid=$(cat "$P11_DIR/cp.pid") dir=$CPDIR"
