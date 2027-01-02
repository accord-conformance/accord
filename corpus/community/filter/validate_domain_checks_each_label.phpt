--TEST--
FILTER_VALIDATE_DOMAIN with FILTER_FLAG_HOSTNAME checks each label
--DESCRIPTION--
A label has 1 to 63 characters, and starts and ends with a letter or digit.
origin: bug in zphp https://github.com/nvms/zphp/blob/660deb840f248dc55ecc3a642363e395e2b616fb/src/stdlib/types.zig#L3631
--EXTENSIONS--
filter
--FILE--
<?php
$names = [
    'example.com',
    'a..b',
    '-example.com',
    'example-.com',
    str_repeat('a', 63) . '.com',
    str_repeat('a', 64) . '.com',
];
foreach ($names as $name) {
    var_dump(filter_var($name, FILTER_VALIDATE_DOMAIN, FILTER_FLAG_HOSTNAME) === $name);
}
?>
--EXPECT--
bool(true)
bool(false)
bool(false)
bool(false)
bool(true)
bool(false)
