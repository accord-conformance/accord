--TEST--
FILTER_VALIDATE_BOOL ignores case and surrounding spaces
--DESCRIPTION--
An empty string is false, not a failure.
origin: bug in zphp https://github.com/nvms/zphp/blob/660deb840f248dc55ecc3a642363e395e2b616fb/src/stdlib/types.zig#L3609
--EXTENSIONS--
filter
--FILE--
<?php
foreach (['TRUE', ' yes ', 'Off', '', 'maybe'] as $value) {
    var_dump(filter_var($value, FILTER_VALIDATE_BOOL, FILTER_NULL_ON_FAILURE));
}
?>
--EXPECT--
bool(true)
bool(true)
bool(false)
bool(false)
NULL
