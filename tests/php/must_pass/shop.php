<?php

function applyDiscount(int $price, int $off): int
{
    return max(0, $price - $off);
}

function half(float $x): float
{
    return $x / 2;
}

function kind(float $x): string
{
    return match (true) {
        is_nan($x) => 'nan',
        is_infinite($x) => 'infinite',
        $x === 0.0 && fdiv(1, $x) < 0 => 'minus zero',
        default => 'finite',
    };
}

function following(int $n): int
{
    return $n + 1;
}

function total(array $xs): int
{
    return array_sum($xs);
}

function area(array $box): int
{
    return $box['width'] * $box['height'];
}

function greeting(?string $name = null): string
{
    return $name === null ? 'Hello' : "Hello, $name";
}

/** Empties the list that it was given. */
function drain(array &$xs): int
{
    for ($n = 0; $xs; $n++) {
        array_pop($xs);
    }
    return $n;
}

function noisy(int $n): int
{
    echo "to standard output\n";
    fwrite(STDOUT, "{}\n");
    file_put_contents('php://stdout', "null\n");
    passthru('echo from a child process');
    return fgets(STDIN) === false ? $n : -1;
}

function divide(int $a, int $b): int
{
    return intdiv($a, $b);
}

function swap(array $pair): array
{
    return [$pair[1], $pair[0]];
}

function spend(int $balance, int $amount): int
{
    return $balance - $amount;
}

function same(array $v): array
{
    return $v;
}

enum Method
{
    case card;
    case cash;
}
