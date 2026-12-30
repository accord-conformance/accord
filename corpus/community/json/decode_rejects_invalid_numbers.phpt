--TEST--
json_decode() rejects numbers that JSON does not allow
--DESCRIPTION--
JSON has no leading zeros, and needs a digit on both sides of the decimal point.
origin: bug in php-rust https://github.com/francescotinti/php-rust/blob/e5cdc7710712b2af333c52a7c7195ac16626b073/php-rust/crates/php-runtime/src/json.rs#L237
--EXTENSIONS--
json
--FILE--
<?php
foreach (['0', '-0.5', '1e2', '01', '-01', '1.', '[1.e2]'] as $json) {
    var_dump(json_decode($json, true), json_last_error() === JSON_ERROR_SYNTAX);
}
?>
--EXPECT--
int(0)
bool(false)
float(-0.5)
bool(false)
float(100)
bool(false)
NULL
bool(true)
NULL
bool(true)
NULL
bool(true)
NULL
bool(true)
