#!/bin/sh
# Builds the reference engine. Runs in a php-src checkout and installs into $ACCORD_OUT.
# setup.sh installs what this needs on Ubuntu.
set -eu
./buildconf --force
./configure --prefix="$ACCORD_OUT" --disable-cgi --disable-phpdbg \
    --enable-bcmath --enable-calendar --enable-exif --enable-mbstring --enable-pcntl \
    --enable-sockets --enable-sysvshm --enable-zend-test --with-zlib
make -j"$(getconf _NPROCESSORS_ONLN)"
make install-cli
