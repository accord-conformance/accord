#!/bin/sh
# Installs what build.sh needs on Ubuntu, as root, and the old time zone names, such as US/Eastern,
# which phpr reads from the system.
set -eu
apt-get update -q
apt-get install -qy cmake libclang-dev libgd-dev libtidy-dev libxml2-dev libxslt1-dev \
    pkgconf tzdata-legacy zlib1g-dev
