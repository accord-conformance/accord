#!/bin/bash
# Starts the servers that php-src's tests talk to, on this machine, as root. Any engine can then be
# tested with `accord run --test-env services/env.toml`, which holds the addresses and passwords.
#
#     services/start.sh
#
# It does what php-src's own Linux job does (.github/actions/setup-x64 and test-suite.yml there), and
# uses the configuration files in php-src's tests. It changes the system: use it in a container or on a
# throwaway machine.
set -euo pipefail
cd "$(dirname "$0")/.."
tag=$(sed -n 's/^tag = "\(.*\)"$/\1/p' corpus/php-src.toml)
src=/var/lib/accord-php-src/$tag
[ -d "$src" ] || git -c advice.detachedHead=false clone -q --depth 1 --branch "$tag" https://github.com/php/php-src "$src"
export DEBIAN_FRONTEND=noninteractive
sa='<YourStrong@Passw0rd>'

# Waits until a command succeeds, for up to two minutes.
wait_for() {
    local name=$1
    shift
    for _ in $(seq 120); do
        if "$@" > /dev/null 2>&1; then return; fi
        sleep 1
    done
    echo "$name did not start:" >&2
    "$@" >&2 || true
    exit 1
}

container() {
    local name=accord-$1
    shift
    docker inspect "$name" > /dev/null 2>&1 || docker create -q --name "$name" "$@" > /dev/null
    # Docker can find a port in use for a moment. Show who has it, and try again.
    for _ in 1 2 3 4 5; do
        if docker start "$name" > /dev/null; then return; fi
        ss -Htulnp
        sleep 5
    done
    return 1
}

mssql() {
    docker exec accord-mssql /opt/mssql-tools18/bin/sqlcmd -b -C -S 127.0.0.1 -U SA -P "$sa" "$@"
}

databases() {
    # Tests that connect to "localhost" use the socket.
    mkdir -p /var/run/mysqld
    # LOAD DATA and INTO OUTFILE read and write files in the second directory.
    mkdir -p /var/lib/mysql-files
    chmod 777 /var/run/mysqld /var/lib/mysql-files
    container mysql -p 3306:3306 -v /var/run/mysqld:/var/run/mysqld \
        -v /var/lib/mysql-files:/var/lib/mysql-files \
        -e MYSQL_DATABASE=test -e MYSQL_ROOT_PASSWORD=root mysql:8.4 --local-infile=1 &
    container postgres -p 5432:5432 \
        -e POSTGRES_USER=postgres -e POSTGRES_PASSWORD=postgres -e POSTGRES_DB=test postgres:18 &
    container firebird -p 3050:3050 -e ISC_PASSWORD=test -e FIREBIRD_DATABASE=test.fdb \
        -e FIREBIRD_USER=test -e FIREBIRD_PASSWORD=test jacobalberty/firebird:v5.0 &
    # Microsoft's licence allows this edition of SQL Server for development and testing.
    container mssql -h sql1 -p 1433:1433 -e ACCEPT_EULA=Y -e MSSQL_PID=Developer \
        -e "SA_PASSWORD=$sa" mcr.microsoft.com/mssql/server:2025-latest &
    wait
    wait_for MySQL docker exec accord-mysql mysql -h127.0.0.1 -uroot -proot -e 'SELECT 1' test
    wait_for PostgreSQL docker exec accord-postgres psql -h 127.0.0.1 -U postgres -c 'SELECT 1' test
    wait_for Firebird docker exec accord-firebird test -f /firebird/data/test.fdb
    # SQL Server can exit while it starts, for no known reason. Show its log and start it again.
    for _ in 1 2 3; do
        for _ in $(seq 120); do
            if mssql -Q 'SELECT 1' > /dev/null 2>&1; then break 2; fi
            if [ "$(docker inspect -f '{{.State.Running}}' accord-mssql)" = false ]; then break; fi
            sleep 1
        done
        docker inspect -f 'SQL Server is not ready, exit code {{.State.ExitCode}}, out of memory: {{.State.OOMKilled}}' accord-mssql
        docker logs --tail 30 accord-mssql
        docker start accord-mssql
    done
    wait_for 'SQL Server' mssql -Q 'SELECT 1'
    if ! mssql -Q "SELECT 1/COUNT(*) FROM sys.databases WHERE name = 'pdo_odbc'" > /dev/null 2>&1; then
        mssql -Q "create login pdo_test with password='password', check_policy=off; create user pdo_test for login pdo_test; grant alter, control to pdo_test;"
        mssql -Q "create login odbc_test with password='password', check_policy=off; create user odbc_test for login odbc_test; grant alter, control, delete to odbc_test;"
        mssql -Q 'ALTER SERVER ROLE sysadmin ADD MEMBER odbc_test;'
        mssql -Q 'CREATE DATABASE odbc;'
        mssql -Q 'CREATE DATABASE pdo_odbc;'
    fi
}

locales() {
    # Some tests need a locale that is not UTF-8.
    sed -i -E 's/^# ((da_DK|de_DE|el_GR|en_AU|en_US|es_EC|fi_FI|fr_FR|is_IS|it_IT|ja_JP|ko_KR|nl_NL|pt_BR|pt_PT|ru_RU|tr_TR|zh_CN)[ .@].*)/\1/' /etc/locale.gen
    locale-gen > /dev/null
}

ldap() {
    if ldapsearch -x -H ldaps://localhost -b dc=my-domain,dc=com -s base > /dev/null 2>&1; then return; fi
    touch /etc/ldap/ldap.conf
    service slapd start
    "$src/.github/scripts/setup-slapd.sh"
}

snmp() {
    cp "$src/ext/snmp/tests/snmpd.conf" "$src/ext/snmp/tests/bigtest" /etc/snmp
    chmod +x /etc/snmp/bigtest
    if [ ! -e /proc/net/if_inet6 ]; then sed -i 's/,udp6:[^ ]*//' /etc/snmp/snmpd.conf; fi
    service snmpd restart
    wait_for SNMP snmpget -v2c -c public 127.0.0.1 1.3.6.1.2.1.1.1.0
}

dns() {
    if [ "$(dig @127.0.0.1 +short +time=1 +tries=1 www.basic.dnstest.php.net A 2> /dev/null)" = 192.0.2.1 ]; then return; fi
    if [ -d /run/systemd/system ]; then systemctl stop named; fi
    # The server reads its zones from this directory, and php-src must not change.
    rm -rf /var/lib/accord-dns
    mkdir -p /var/lib/accord-dns
    cp -r "$src/ext/standard/tests/dns" /var/lib/accord-dns
    /var/lib/accord-dns/dns/bind-start.sh
    /var/lib/accord-dns/dns/resolv-setup.sh
}

http() {
    container caddy -p 443:443 -p 443:443/udp \
        -v "$src/ext/curl/tests/Caddyfile:/etc/caddy/Caddyfile:ro" caddy:2
    wait_for Caddy curl -fsk https://localhost/ping
    # The tests expect a certificate that the system trusts.
    docker exec accord-caddy cat /data/caddy/pki/authorities/local/root.crt \
        > /usr/local/share/ca-certificates/accord-caddy.crt
    update-ca-certificates
}

log=$(mktemp -d)
names=(databases locales ldap snmp dns http)
pids=()
for name in "${names[@]}"; do
    (set -euo pipefail; "$name") > "$log/$name" 2>&1 &
    pids+=($!)
done
failed=0
for i in "${!names[@]}"; do
    if wait "${pids[$i]}"; then
        echo "${names[$i]}: ready"
        # They print something when they needed a second attempt.
        case ${names[$i]} in databases | http) cat "$log/${names[$i]}" ;; esac
    else
        failed=1
        echo "${names[$i]}: failed"
        tail -n 40 "$log/${names[$i]}"
    fi
done
exit $failed
