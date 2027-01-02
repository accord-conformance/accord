--TEST--
fgetcsv() reads a quoted field that contains line breaks
--DESCRIPTION--
The record ends at the first line break outside the quotes.
origin: bug in php-rust https://github.com/francescotinti/php-rust/blob/e5cdc7710712b2af333c52a7c7195ac16626b073/php-rust/crates/php-builtins/src/file.rs#L1746
--EXTENSIONS--
json
--FILE--
<?php
$file = fopen('php://memory', 'w+');
fwrite($file, "1,\"first\nsecond\n\nlast\",x\n2,plain,y\n");
rewind($file);
while (($row = fgetcsv($file, null, ',', '"', '')) !== false) {
    echo json_encode($row), "\n";
}
?>
--EXPECT--
["1","first\nsecond\n\nlast","x"]
["2","plain","y"]
