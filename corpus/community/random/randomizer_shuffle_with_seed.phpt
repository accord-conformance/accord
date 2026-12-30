--TEST--
Randomizer shuffles the same way for the same seed
--DESCRIPTION--
A seeded engine makes the result reproducible, also between PHP engines.
origin: bug in zphp https://github.com/nvms/zphp/blob/660deb840f248dc55ecc3a642363e395e2b616fb/src/stdlib/random.zig#L518
--EXTENSIONS--
random
--FILE--
<?php
foreach ([1, 2, 3] as $seed) {
    $randomizer = new Random\Randomizer(new Random\Engine\Xoshiro256StarStar($seed));
    echo $randomizer->shuffleBytes('abcdef'), ' ', implode($randomizer->shuffleArray([1, 2, 3, 4, 5])), "\n";
}
?>
--EXPECT--
dfceab 54231
dacefb 24315
cfdeba 14235
