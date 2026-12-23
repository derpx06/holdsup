<?php

use function Holdsup\{contract, int};

require_once __DIR__ . '/spend.php';

contract('spend',
    inputs: ['balance' => int(0, 100), 'amount' => int(0, 100)],
    requires: [
        'enough money' => fn($balance, $amount) => $amount < $balance,
        'not enough money' => fn($balance, $amount) => $amount > $balance,
    ],
    ensures: ['never in debt' => fn($result) => $result >= 0],
);
