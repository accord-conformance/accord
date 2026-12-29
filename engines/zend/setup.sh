#!/bin/sh
# Installs what build.sh needs on Ubuntu, as root.
set -eu
apt-get update -q
apt-get install -qy autoconf bison gcc libonig-dev libsqlite3-dev libxml2-dev make pkg-config \
    re2c zlib1g-dev
