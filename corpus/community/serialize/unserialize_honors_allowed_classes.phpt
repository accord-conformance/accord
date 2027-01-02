--TEST--
unserialize() creates only the classes that allowed_classes names
--DESCRIPTION--
Programs use this option on data they do not trust.
origin: bug in php-rust https://github.com/francescotinti/php-rust/blob/e5cdc7710712b2af333c52a7c7195ac16626b073/php-rust/crates/php-runtime/src/vm/host.rs#L4405
--FILE--
<?php
class Allowed {}
class Refused {
    public function __wakeup(): void { echo "Refused was created\n"; }
}
$data = serialize([new Allowed, new Refused]);
foreach ([false, ['Allowed'], ['allowed', 'REFUSED']] as $classes) {
    foreach (unserialize($data, ['allowed_classes' => $classes]) as $object) {
        echo get_class($object), "\n";
    }
}
?>
--EXPECT--
__PHP_Incomplete_Class
__PHP_Incomplete_Class
Allowed
__PHP_Incomplete_Class
Refused was created
Allowed
Refused
