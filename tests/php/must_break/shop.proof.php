<?php

use function Holdsup\{arrayOf, contract, int, number, oneOf, optional, record};

require_once __DIR__ . '/shop.php';

contract('applyDiscount',
    inputs: ['price' => int(0, 1_000_000), 'off' => int(0, 1_000_000)],
    ensures: [
        'never negative' => fn($result) => $result >= 0,
        'ok: never above the price' => fn($result, $price) => $result <= $price,
    ],
);

contract('average', inputs: ['xs' => arrayOf(int(0, 9), max: 4)]);

contract('divide',
    inputs: ['a' => int(-100, 100), 'b' => int(-5, 5)],
    mayFail: fn($b) => $b === 1,
);

contract('at_most_one',
    inputs: ['x' => number()],
    ensures: [
        'from 0 to 1' => fn($result) => $result >= 0 && $result <= 1,
        'ok: from 0 to 1 for numbers' => fn($result, $x) => is_nan($x) || ($result >= 0 && $result <= 1),
    ],
);

contract('negate',
    inputs: ['x' => number(-1, 1)],
    ensures: ['no minus zero' => fn($result) => (string) $result !== '-0'],
);

contract('throughFloat',
    inputs: ['n' => int(-(2 ** 62), 2 ** 62)],
    ensures: [
        'exact' => fn($result, $n) => $result === $n,
        'ok: exact for small numbers' => fn($result, $n) => abs($n) > 2 ** 53 || $result === $n,
    ],
);

contract('largest',
    inputs: ['xs' => arrayOf(int(-9, 9), min: 1, max: 4)],
    ensures: ['is in the list' => fn($result, $xs) => in_array($result, $xs, true)],
);

contract('shipping',
    inputs: ['order' => record(['total' => int(0, 100), 'country' => oneOf('NL', 'DE')])],
    ensures: ['free from 50' => fn($result, $order) => $order['total'] < 50 || $result === 0],
);

contract('tip',
    inputs: ['given' => optional(int(0, 20))],
    ensures: [
        'keeps what was given' => fn($result, $given) => $given === null || $result === $given,
        'ok: 5 if nothing was given' => fn($result, $given) => $given !== null || $result === 5,
    ],
);

contract('withTotal',
    inputs: ['xs' => arrayOf(int(0, 9), max: 3)],
    ensures: [
        'same length' => fn($result, $xs) => count($result) === count($xs),
        'ok: one longer' => fn($result, $xs) => count($result) === count($xs) + 1,
    ],
);

contract('countdown', inputs: ['n' => int(0, 9)]);

contract('noisy',
    inputs: ['n' => int(0, 9)],
    ensures: ['stays the same' => fn($result, $n) => $result === $n],
);

contract('following',
    inputs: ['n' => int(0, 9)],
    ensures: ['only true is true' => fn($result) => $result],
);
