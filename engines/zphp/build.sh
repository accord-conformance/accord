#!/bin/sh
# Builds zphp. Runs in a checkout of its repository and installs into $ACCORD_OUT.
# setup.sh installs what this needs on Ubuntu.
set -eu
zig build -Doptimize=fast --prefix "$ACCORD_OUT"
