use strict;
use warnings;

# The other folder has a sub of the same name. It must not stand in for this one.
sub main::apart_fee { -5 }
sub apart_total { my ($n) = @_; $n + main::apart_fee() }
1;
