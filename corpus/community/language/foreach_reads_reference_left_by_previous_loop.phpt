--TEST--
foreach by value sees the reference that a foreach by reference left
--DESCRIPTION--
After the first loop, $value is still a reference to the last element. The second loop writes each element
into it, so at the end the last element has the value of the one before it.
See the warning in https://www.php.net/manual/en/control-structures.foreach.php
origin: bug in zphp https://github.com/nvms/zphp/blob/660deb840f248dc55ecc3a642363e395e2b616fb/src/runtime/vm.zig#L10351
--FILE--
<?php
$numbers = [1, 2, 3];
foreach ($numbers as &$value) {
}
foreach ($numbers as $value) {
    echo $value, "\n";
}
echo implode(', ', $numbers), "\n";

$numbers = [1, 2, 3];
foreach ($numbers as &$value) {
}
unset($value);
foreach ($numbers as $value) {
}
echo implode(', ', $numbers), "\n";
?>
--EXPECT--
1
2
2
1, 2, 2
1, 2, 3
