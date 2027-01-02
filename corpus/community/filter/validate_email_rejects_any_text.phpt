--TEST--
FILTER_VALIDATE_EMAIL rejects text that is not an address
--DESCRIPTION--
A string without a local part, an @ and a domain is not an address.
origin: bug in php-rust https://github.com/francescotinti/php-rust/issues/6
--EXTENSIONS--
filter
--FILE--
<?php
foreach (['user@example.com', 'garbage', '', '@example.com', 'user@', 'two words'] as $value) {
    var_dump(filter_var($value, FILTER_VALIDATE_EMAIL));
}
?>
--EXPECT--
string(16) "user@example.com"
bool(false)
bool(false)
bool(false)
bool(false)
bool(false)
