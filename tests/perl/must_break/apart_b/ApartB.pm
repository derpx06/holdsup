use strict;
use warnings;

sub apart_fee { 3 }
sub apart_postage { my ($n) = @_; $n + apart_fee() }
1;
