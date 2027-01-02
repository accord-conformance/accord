--TEST--
FILTER_VALIDATE_URL needs a host and accepts other schemes
--DESCRIPTION--
An http URL without a host, or with a space in it, is invalid. A mailto URL has no host and is valid.
origin: bug in zphp https://github.com/nvms/zphp/blob/660deb840f248dc55ecc3a642363e395e2b616fb/src/stdlib/types.zig#L3527
--EXTENSIONS--
filter
--FILE--
<?php
foreach (['http://example.com/a?b#c', 'http://', 'http://exa mple.com', 'mailto:user@example.com', 'example.com'] as $value) {
    var_dump(filter_var($value, FILTER_VALIDATE_URL));
}
?>
--EXPECT--
string(24) "http://example.com/a?b#c"
bool(false)
bool(false)
string(23) "mailto:user@example.com"
bool(false)
