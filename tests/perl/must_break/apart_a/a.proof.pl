use strict;
use warnings;
use Holdsup;
use ApartA;

contract \&main::apart_total,
    inputs  => [n => integer(0, 100)],
    ensures => ['never below n' => sub { my ($result, %in) = @_; $result >= $in{n} }];
