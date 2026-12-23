use strict;
use warnings;
use Holdsup;
use Bank;

contract \&Bank::spend,
    inputs   => [balance => integer(0, 100), amount => integer(0, 100)],
    requires => [
        'enough money'     => sub { my (%in) = @_; $in{amount} < $in{balance} },
        'not enough money' => sub { my (%in) = @_; $in{amount} > $in{balance} },
    ],
    ensures => ['never in debt' => sub { my ($result) = @_; $result >= 0 }];
