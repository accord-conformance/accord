--TEST--
number_format() rounds before the decimal point for negative decimals
--DESCRIPTION--
See https://www.php.net/manual/en/function.number-format.php
origin: bug in php-rust https://github.com/francescotinti/php-rust/blob/e5cdc7710712b2af333c52a7c7195ac16626b073/php-rust/crates/php-builtins/src/string.rs#L1017
--FILE--
<?php
var_dump(number_format(1234567, -2));
var_dump(number_format(1250, -2));
var_dump(number_format(-1234.5, -1));
var_dump(number_format(4, -1));
?>
--EXPECT--
string(9) "1,234,600"
string(5) "1,300"
string(6) "-1,230"
string(1) "0"
