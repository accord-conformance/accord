--TEST--
strip_tags() keeps the tags of its second argument
--DESCRIPTION--
The allowed tags can be given as a string or as an array.
origin: bug in php-rust https://github.com/francescotinti/php-rust/blob/e5cdc7710712b2af333c52a7c7195ac16626b073/php-rust/crates/php-builtins/src/string.rs#L2255
--FILE--
<?php
$html = '<p>Hello <b class="x">big</b> <i>world</i></p>';
var_dump(strip_tags($html));
var_dump(strip_tags($html, '<b>'));
var_dump(strip_tags($html, ['b', 'i']));
?>
--EXPECT--
string(15) "Hello big world"
string(32) "Hello <b class="x">big</b> world"
string(39) "Hello <b class="x">big</b> <i>world</i>"
