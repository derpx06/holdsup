use strict;
use warnings;
use Holdsup;
use ApartB;

contract \&main::apart_postage,
    inputs  => [n => integer(0, 100)],
    ensures => ['ok: never below n' => sub { my ($result, %in) = @_; $result >= $in{n} },
        'the same as n' => sub { my ($result, %in) = @_; $result == $in{n} }];
