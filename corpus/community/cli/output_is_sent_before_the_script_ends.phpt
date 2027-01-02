--TEST--
Output reaches the reader while the script still runs
--DESCRIPTION--
The child waits for an answer to its first line, so it can only end if that line was sent at once.
origin: bug in php-rust https://github.com/francescotinti/php-rust/issues/1
--FILE--
<?php
$child = '<?php echo "question\n"; flush(); echo "got ", fgets(STDIN);';
file_put_contents(__DIR__ . '/output_is_sent_before_the_script_ends.inc', $child);
$process = proc_open(
    [PHP_BINARY, __DIR__ . '/output_is_sent_before_the_script_ends.inc'],
    [['pipe', 'r'], ['pipe', 'w']],
    $pipes,
);
$read = [$pipes[1]];
$write = $except = null;
var_dump(stream_select($read, $write, $except, 10));
fwrite($pipes[0], "answer\n");
fclose($pipes[0]);
echo stream_get_contents($pipes[1]);
proc_close($process);
?>
--CLEAN--
<?php
unlink(__DIR__ . '/output_is_sent_before_the_script_ends.inc');
?>
--EXPECT--
int(1)
question
got answer
