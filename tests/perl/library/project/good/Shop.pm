package Shop;

use strict;
use warnings;
use List::Util 'max';

sub discounted {
    my ($price, $off) = @_;
    return max(0, $price - $off);
}

1;
