--TEST--
levenshtein() uses the costs of its last three arguments
--DESCRIPTION--
The costs are for an insertion, a replacement and a deletion.
origin: bug in php-rust https://github.com/francescotinti/php-rust/blob/e5cdc7710712b2af333c52a7c7195ac16626b073/php-rust/crates/php-builtins/src/string.rs#L2620
--FILE--
<?php
var_dump(levenshtein('kitten', 'sitting'));
var_dump(levenshtein('a', 'ab', 5, 1, 1));
var_dump(levenshtein('a', 'b', 9, 4, 9));
var_dump(levenshtein('ab', 'a', 1, 1, 7));
var_dump(levenshtein('a', 'b', 2, 10, 3));
?>
--EXPECT--
int(3)
int(5)
int(4)
int(7)
int(5)
