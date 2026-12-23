<?php

use function Holdsup\{arrayOf, bool, contract, int, number, oneOf, optional, record, tuple};

require_once __DIR__ . '/shop.php';

contract('applyDiscount',
    inputs: ['price' => int(0, 1_000_000), 'off' => int(0, 1_000_000)],
    ensures: [
        'never negative' => fn($result) => $result >= 0,
        'never above the price' => fn($result, $price) => $result <= $price,
    ],
);

contract('half',
    inputs: ['x' => number(-1000, 1000)],
    ensures: ['twice is the whole' => fn($result, $x) => $result * 2 === $x || abs($x) < 1e-300],
);

contract('kind',
    inputs: ['x' => number()],
    ensures: [
        'is a float' => fn($result, $x) => is_float($x),
        'NaN' => fn($result, $x) => ($result === 'nan') === ($x !== $x),
        'infinities' => fn($result, $x) => ($result === 'infinite') === (abs($x) === INF),
        'minus zero' => fn($result, $x) => ($result === 'minus zero') === ((string) $x === '-0'),
    ],
);

contract('following',
    inputs: ['n' => int(PHP_INT_MIN, PHP_INT_MAX - 1)],
    ensures: ['exact' => fn($result, $n) => is_int($result) && $result - 1 === $n],
);

contract('total',
    inputs: ['xs' => arrayOf(int(-100, 100), max: 6)],
    ensures: ['within bounds' => fn($result, $xs) => abs($result) <= 100 * count($xs)],
);

contract('area',
    inputs: ['box' => record(['width' => int(0, 50), 'height' => int(0, 50)])],
    ensures: ['zero only without a side' => fn($result, $box) => ($result === 0) === in_array(0, $box, true)],
);

contract('greeting',
    inputs: ['name' => optional(oneOf('Ann', 'Bob'))],
    ensures: ['names the person' => fn($result, $name) => str_ends_with($result, $name ?? 'Hello')],
);

contract('drain',
    inputs: ['xs' => arrayOf(int(0, 9), max: 5)],
    ensures: ['counts what it was given' => fn($result, $xs) => $result === count($xs)],
);

contract('noisy',
    inputs: ['n' => int(0, 9)],
    ensures: ['still answers' => fn($result, $n) => $result === $n],
);

contract('divide',
    inputs: ['a' => int(-100, 100), 'b' => int(-5, 5)],
    mayFail: fn($b) => $b === 0,
    ensures: ['rounds towards zero' => fn($result, $a, $b) => $result * $b + $a % $b === $a],
);

contract('swap',
    inputs: ['pair' => tuple(int(0, 9), bool())],
    ensures: ['swapped' => fn($result, $pair) => $result === [$pair[1], $pair[0]]],
);

contract('spend',
    inputs: ['balance' => int(0, 1000), 'amount' => int(0, 1000)],
    requires: ['enough money' => fn($balance, $amount) => $amount <= $balance],
    ensures: ['never in debt' => fn($result) => $result >= 0],
);

contract('same',
    name: 'echo',
    inputs: ['v' => record([
        'n' => int(), 'x' => number(), 'flag' => bool(), 'kind' => oneOf(Method::card, Method::cash),
        'xs' => arrayOf(number(), max: 3), 'pair' => tuple(int(), bool()), 'note' => optional(int()),
    ])],
    ensures: [
        'has the right types' => fn($result) => is_int($result['n']) && is_float($result['x']) && is_bool($result['flag'])
            && $result['kind'] instanceof Method && count(array_filter($result['xs'], is_float(...))) === count($result['xs'])
            && is_int($result['pair'][0]) && is_bool($result['pair'][1]) && ($result['note'] === null || is_int($result['note'])),
    ],
);
