package Discount;

use strict;
use warnings;
use List::Util 'max';

sub apply_discount {
    my ($price, $off) = @_;
    return $price - $off;
}

sub apply_discount_fixed {
    my ($price, $off) = @_;
    return max(0, $price - $off);
}

1;
