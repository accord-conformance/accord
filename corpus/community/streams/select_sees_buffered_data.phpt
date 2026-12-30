--TEST--
stream_select() reports a stream whose data is already in the buffer
--DESCRIPTION--
fgets() can read both lines from the pipe and return only the first. The second then waits in the buffer of
the stream, where the operating system does not see it.
origin: bug in php-rust https://github.com/francescotinti/php-rust/issues/2
--FILE--
<?php
$process = proc_open(['cat'], [['pipe', 'r'], ['pipe', 'w']], $pipes);
fwrite($pipes[0], "one\ntwo\n");
echo fgets($pipes[1]);
$read = [$pipes[1]];
$write = $except = null;
var_dump(stream_select($read, $write, $except, 0));
echo fgets($pipes[1]);
$read = [$pipes[1]];
var_dump(stream_select($read, $write, $except, 0));
fclose($pipes[0]);
proc_close($process);
?>
--EXPECT--
one
int(1)
two
int(0)
