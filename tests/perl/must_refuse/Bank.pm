package Bank;

use strict;
use warnings;

sub spend { my ($balance, $amount) = @_; return $balance - $amount }

1;
