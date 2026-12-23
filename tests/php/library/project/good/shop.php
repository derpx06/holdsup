<?php

function discounted(int $price, int $off): int
{
    return max(0, $price - $off);
}
