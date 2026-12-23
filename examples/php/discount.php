<?php

function applyDiscount(int $price, int $off): int
{
    return $price - $off;
}

function applyDiscountFixed(int $price, int $off): int
{
    return max(0, $price - $off);
}
