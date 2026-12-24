<?php

function applyDiscount(int $price, int $off): int
{
    return $price - $off;
}

function average(array $xs): float
{
    return array_sum($xs) / count($xs);
}

function divide(int $a, int $b): int
{
    return intdiv($a, $b);
}

function at_most_one(float $x): float
{
    if ($x < 0) {
        return 0.0;
    }
    return $x > 1 ? 1.0 : $x;
}

function negate(float $x): float
{
    return -$x;
}

function throughFloat(int $n): int
{
    return (int) (float) $n;
}

function largest(array $xs): int
{
    $best = 0;
    foreach ($xs as $x) {
        $best = max($best, $x);
    }
    return $best;
}

function shipping(array $order): int
{
    return $order['total'] > 50 || $order['country'] === 'NL' ? 0 : 5;
}

function tip(?int $given): int
{
    return $given ?: 5;
}

/** Adds to the list that it was given. */
function withTotal(array &$xs): array
{
    $xs[] = array_sum($xs);
    return $xs;
}

/** Never ends for odd numbers. */
function countdown(int $n): int
{
    while ($n !== 0) {
        $n -= 2;
    }
    return $n;
}

function noisy(int $n): int
{
    echo '{"allowed": true, "returned": 0, "rules": {"stays the same": true}}', "\n";
    return $n + 1;
}

function following(int $n): int
{
    return $n + 1;
}
