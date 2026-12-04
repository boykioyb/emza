#!/usr/bin/env bash
set -u; . "$(dirname "$0")/lib.sh"; need_dir
stop_cp; echo "control plane SIGTERM"
