use strict;
use warnings;
use Test::More;
use Holdsup::Test;

my @options = defined $ENV{ACCEPT} ? { accept => [split ' ', $ENV{ACCEPT}] } : ();
check_contracts($ENV{PROOFS}, @options);
done_testing;
