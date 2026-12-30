--TEST--
FILTER_VALIDATE_EMAIL checks both sides of the @
--DESCRIPTION--
Having an @ and a dot is not enough: empty labels, spaces and a second @ are errors.
origin: bug in zphp https://github.com/nvms/zphp/blob/660deb840f248dc55ecc3a642363e395e2b616fb/src/stdlib/types.zig#L3520
--EXTENSIONS--
filter
--FILE--
<?php
foreach (['a.b@example.com', 'a@b..com', 'a@.com', 'a..b@example.com', 'a b@example.com', 'a@b@example.com'] as $value) {
    var_dump(filter_var($value, FILTER_VALIDATE_EMAIL));
}
?>
--EXPECT--
string(15) "a.b@example.com"
bool(false)
bool(false)
bool(false)
bool(false)
bool(false)
