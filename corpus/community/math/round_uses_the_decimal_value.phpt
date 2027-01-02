--TEST--
round() rounds the decimal value that a float shows
--DESCRIPTION--
1.005 is stored as slightly less than 1.005, and still rounds up to 1.01.
origin: bug in php-rust https://github.com/francescotinti/php-rust/blob/e5cdc7710712b2af333c52a7c7195ac16626b073/php-rust/crates/php-builtins/src/math.rs#L389
--FILE--
<?php
foreach ([1.005, 5.055, 5.045, 1.955, -1.005] as $number) {
    var_dump(round($number, 2));
}
var_dump(round(1955, -1), round(2.5), round(-2.5));
?>
--EXPECT--
float(1.01)
float(5.06)
float(5.05)
float(1.96)
float(-1.01)
float(1960)
float(3)
float(-3)
