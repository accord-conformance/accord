#!/bin/sh
# Installs what start.sh needs on Ubuntu, as root. Docker must be there already.
set -eu
export DEBIAN_FRONTEND=noninteractive
apt-get update -q
apt-get install -qy bind9 bind9-dnsutils bind9utils curl ldap-utils libsasl2-modules libsqliteodbc \
    libsqlite3-mod-spatialite locales openssl slapd snmp snmp-mibs-downloader snmpd unixodbc
if ! odbcinst -q -d -n 'ODBC Driver 17 for SQL Server' > /dev/null 2>&1; then
    # GitHub's runners list Microsoft's packages already, and apt refuses a second entry with another key.
    if ! apt-cache show msodbcsql17 > /dev/null 2>&1; then
        . /etc/os-release
        curl -fsSL https://packages.microsoft.com/keys/microsoft.asc -o /etc/apt/keyrings/accord-microsoft.asc
        echo "deb [signed-by=/etc/apt/keyrings/accord-microsoft.asc] https://packages.microsoft.com/ubuntu/$VERSION_ID/prod $VERSION_CODENAME main" \
            > /etc/apt/sources.list.d/accord-microsoft.list
        apt-get update -q
    fi
    ACCEPT_EULA=Y apt-get install -qy msodbcsql17
fi
