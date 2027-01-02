--TEST--
FILTER_VALIDATE_INT rejects numbers with leading zeros
--DESCRIPTION--
Without FILTER_FLAG_ALLOW_OCTAL, 012 is neither 12 nor 10.
origin: bug in php-rust https://github.com/francescotinti/php-rust/blob/e5cdc7710712b2af333c52a7c7195ac16626b073/php-rust/crates/php-builtins/src/var.rs#L965
--EXTENSIONS--
filter
--FILE--
<?php
foreach (['12', '012', '-012', '00', '0', '-7'] as $value) {
    var_dump(filter_var($value, FILTER_VALIDATE_INT));
}
var_dump(filter_var('012', FILTER_VALIDATE_INT, FILTER_FLAG_ALLOW_OCTAL));
?>
--EXPECT--
int(12)
bool(false)
bool(false)
bool(false)
int(0)
int(-7)
int(10)
