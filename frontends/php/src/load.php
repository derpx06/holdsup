<?php

// A project's own autoloader can bring a second copy of this library.
if (!function_exists('Holdsup\contract')) {
    require __DIR__ . '/holdsup.php';
    require __DIR__ . '/testing.php';
}
