package Shop;

use strict;
use warnings;
use List::Util 'max';

sub discounted {
    my ($price, $off) = @_;
    return $price - $off;
}

1;
