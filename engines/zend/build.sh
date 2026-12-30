#!/bin/sh
# Builds the reference engine. Runs in a php-src checkout and installs into $ACCORD_OUT.
# setup.sh installs what this needs on Ubuntu.
# The options are those of php-src's own Linux job (.github/actions/configure-x64), so that as many
# tests as possible can run. Readline instead of libedit allows some more.
set -eu
./buildconf --force
./configure --enable-option-checking=fatal --prefix="$ACCORD_OUT" --without-pear \
    --enable-cgi --enable-fpm --enable-phpdbg \
    --enable-bcmath --enable-calendar --enable-dba --enable-dl-test=shared --enable-exif \
    --enable-flatfile --enable-ftp --enable-gd --enable-inifile --enable-intl --enable-mbstring \
    --enable-pcntl --enable-shmop --enable-soap --enable-sockets --enable-sysvmsg \
    --enable-sysvsem --enable-sysvshm --enable-xmlreader --enable-zend-test \
    --with-avif --with-bz2 --with-cdb --with-curl --with-enchant=/usr --with-ffi --with-freetype \
    --with-gettext --with-gmp --with-jpeg --with-ldap --with-ldap-sasl --with-lmdb \
    --with-mhash --with-mysql-sock=/var/run/mysqld/mysqld.sock --with-mysqli=mysqlnd \
    --with-openssl --with-password-argon2 --with-pdo-dblib \
    --with-pdo-firebird --with-pdo-mysql=mysqlnd --with-pdo-odbc=unixODBC,/usr --with-pdo-pgsql \
    --with-pdo-sqlite --with-pgsql --with-qdbm --with-readline --with-snmp --with-sodium \
    --with-tcadb --with-tidy --with-unixODBC --with-webp --with-xpm --with-xsl --with-zip --with-zlib
make -j"$(getconf _NPROCESSORS_ONLN)"
make install
