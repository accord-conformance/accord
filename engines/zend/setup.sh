#!/bin/sh
# Installs what build.sh needs on Ubuntu, as root. The packages are those of php-src's own Linux job
# (.github/actions/apt-x64).
set -eu
export DEBIAN_FRONTEND=noninteractive
apt-get update -q
apt-get install -qy autoconf bison firebird-dev freetds-dev gcc libargon2-dev libavif-dev libbz2-dev \
    libcurl4-openssl-dev libenchant-2-dev libfreetype6-dev libgmp-dev \
    libicu-dev libjpeg-dev libldap2-dev liblmdb-dev libonig-dev libpng-dev libpq-dev libqdbm-dev \
    libreadline-dev libsasl2-dev libsnmp-dev libsodium-dev libsqlite3-dev libtidy-dev libtokyocabinet-dev \
    libwebp-dev libxml2-dev libxpm-dev libxslt1-dev libzip-dev make pkg-config re2c unixodbc-dev \
    zlib1g-dev
