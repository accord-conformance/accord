--TEST--
FILTER_SANITIZE_ENCODED and FILTER_SANITIZE_ADD_SLASHES change the value
--DESCRIPTION--
A filter that an engine does not have must not return the input as if it were clean.
origin: bug in zphp https://github.com/nvms/zphp/blob/660deb840f248dc55ecc3a642363e395e2b616fb/src/stdlib/types.zig#L3777
--EXTENSIONS--
filter
--FILE--
<?php
var_dump(filter_var('a b&"c"', FILTER_SANITIZE_ENCODED));
var_dump(filter_var('O\'Reilly "x" \\', FILTER_SANITIZE_ADD_SLASHES));
?>
--EXPECT--
string(15) "a%20b%26%22c%22"
string(18) "O\'Reilly \"x\" \\"
