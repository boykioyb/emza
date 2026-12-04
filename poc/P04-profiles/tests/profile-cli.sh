#!/bin/bash
# Use shell builtins only so the sandbox can deny process creation.
set -eu
[[ $PWD == "$HOME" ]] || exit 10
[[ -z ${PATH_SENTINEL+x} ]] || exit 11
IFS= read -r home_marker < "$HOME/marker" || exit 12
{
    IFS= read -r provider
    IFS= read -r model
} < "$CONFIG_DIR/profile.conf" || exit 13
[[ $home_marker == "$1" && $provider == "provider=$EMZA_PROVIDER" &&
   $model == "model=$EMZA_MODEL" ]] || exit 14

IFS= read -r fixture_secret || exit 15
[[ $fixture_secret == "emza-poc-fake-secret-$home_marker" ]] || exit 16
unset fixture_secret

if { IFS= read -r ignored < "$2/profile.conf"; } 2>/dev/null; then exit 20; fi
if { IFS= read -r ignored < "$3/marker"; } 2>/dev/null; then exit 21; fi
# Test open success independently of data format (the sibling Keychain is binary).
if { : < "$4"; } 2>/dev/null; then exit 22; fi
if { : < "$CONFIG_DIR/sibling-config"; } 2>/dev/null; then exit 23; fi

# The parent owns a live loopback listener as a control. No external address is used.
if { : > "/dev/tcp/127.0.0.1/$5"; } 2>/dev/null; then exit 24; fi

if [[ $6 == overlap ]]; then
    : > "$HOME/ready"
    # Parent checks both ready markers before releasing either process.
    while [[ ! -f "$HOME/release" ]]; do :; done
fi
