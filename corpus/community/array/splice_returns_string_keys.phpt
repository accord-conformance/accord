--TEST--
array_splice() returns the removed elements with their string keys
--DESCRIPTION--
Only integer keys are numbered again.
origin: bug in php-rust https://github.com/francescotinti/php-rust/blob/e5cdc7710712b2af333c52a7c7195ac16626b073/php-rust/crates/php-builtins/src/array.rs#L1088
--FILE--
<?php
$array = ['a' => 1, 'b' => 2, 7 => 3, 'c' => 4, 9 => 5];
print_r(array_splice($array, 1, 3));
print_r($array);
?>
--EXPECT--
Array
(
    [b] => 2
    [0] => 3
    [c] => 4
)
Array
(
    [a] => 1
    [0] => 5
)
