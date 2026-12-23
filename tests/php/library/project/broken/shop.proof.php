<?php

use function Holdsup\{contract, int};

require_once __DIR__ . '/shop.php';

contract('discounted',
    inputs: ['price' => int(0, 1_000_000), 'off' => int(0, 1_000_000)],
    ensures: [
        'never negative' => fn($result) => $result >= 0,
        'never above the price' => fn($result, $price) => $result <= $price,
    ],
);
