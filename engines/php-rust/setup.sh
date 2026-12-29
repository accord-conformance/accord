#!/bin/sh
# Installs what build.sh needs on Ubuntu, as root.
set -eu
apt-get update -q
apt-get install -qy cmake libclang-dev libgd-dev libtidy-dev libxml2-dev libxslt1-dev \
    pkgconf zlib1g-dev
