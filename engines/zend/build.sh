#!/bin/sh
# Builds the reference engine. Runs in a php-src checkout and installs into $ACCORD_OUT.
# Packages for Debian and Ubuntu: autoconf bison re2c gcc make pkg-config libonig-dev
# libsqlite3-dev libxml2-dev zlib1g-dev
set -eu
./buildconf --force
./configure --prefix="$ACCORD_OUT" --disable-cgi --disable-phpdbg \
    --enable-bcmath --enable-calendar --enable-exif --enable-mbstring --enable-pcntl \
    --enable-sockets --enable-sysvshm --enable-zend-test --with-zlib
make -j"$(getconf _NPROCESSORS_ONLN)"
make install-cli
