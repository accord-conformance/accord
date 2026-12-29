#!/bin/sh
# Installs what build.sh needs on Ubuntu, as root.
set -eu
apt-get update -q
apt-get install -qy libcurl4-openssl-dev libgd-dev libgmp-dev libicu-dev libldap2-dev \
    libmysqlclient-dev libnghttp2-dev libpcre2-dev libpq-dev libsodium-dev libsqlite3-dev \
    libssl-dev libxml2-dev libzstd-dev python3-pip tzdata-legacy zlib1g-dev
# The version that zphp's own CI uses. PyPI carries the official Zig binaries.
pip install -q --no-deps --target /opt/zig ziglang==0.17.1
ln -sf /opt/zig/ziglang/zig /usr/local/bin/zig
