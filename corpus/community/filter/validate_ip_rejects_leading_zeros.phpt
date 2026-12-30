--TEST--
FILTER_VALIDATE_IP rejects IPv4 parts with leading zeros
--DESCRIPTION--
Some programs read 010 as an octal number, so such an address is ambiguous.
origin: bug in zphp https://github.com/nvms/zphp/blob/660deb840f248dc55ecc3a642363e395e2b616fb/src/stdlib/types.zig#L3806
--EXTENSIONS--
filter
--FILE--
<?php
foreach (['10.0.0.1', '010.0.0.1', '10.0.0.01', '10.0.0.00', '0.0.0.0'] as $value) {
    var_dump(filter_var($value, FILTER_VALIDATE_IP));
}
?>
--EXPECT--
string(8) "10.0.0.1"
bool(false)
bool(false)
bool(false)
string(7) "0.0.0.0"
