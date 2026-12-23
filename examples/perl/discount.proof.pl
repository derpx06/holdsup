use strict;
use warnings;
use Holdsup;
use Discount;

contract \&Discount::apply_discount,
    inputs  => [price => integer(0, 1_000_000), off => integer(0, 1_000_000)],
    ensures => [
        'never negative'        => sub { my ($result) = @_; $result >= 0 },
        'never above the price' => sub { my ($result, %in) = @_; $result <= $in{price} },
    ];

contract \&Discount::apply_discount_fixed,
    inputs  => [price => integer(0, 1_000_000), off => integer(0, 1_000_000)],
    ensures => [
        'never negative'        => sub { my ($result) = @_; $result >= 0 },
        'never above the price' => sub { my ($result, %in) = @_; $result <= $in{price} },
    ];
