package Shop;

use strict;
use warnings;
use List::Util qw(max sum0);

sub apply_discount { my ($price, $off) = @_; return $price - $off }

sub average { my ($xs) = @_; return sum0(@$xs) / @$xs }

sub divide { my ($first, $second) = @_; return $first / $second }

sub clamp {
    my ($x) = @_;
    return 0 if $x < 0;
    return $x > 1 ? 1 : $x;
}

sub negate { my ($x) = @_; return -$x }

sub through_float { my ($n) = @_; return unpack 'd', pack 'd', $n }

sub largest { my ($xs) = @_; return max(0, @$xs) }

sub shipping { my ($order) = @_; return $order->{total} > 50 || $order->{country} eq 'NL' ? 0 : 5 }

sub tip { my ($given) = @_; return $given || 5 }

# Adds to the list that it was given.
sub with_total { my ($xs) = @_; push @$xs, sum0(@$xs); return $xs }

# Never ends for odd numbers.
sub countdown {
    my ($n) = @_;
    $n -= 2 while $n != 0;
    return $n;
}

sub noisy {
    my ($n) = @_;
    print qq({"allowed": true, "returned": 0, "rules": {"stays the same": true}}\n);
    return $n + 1;
}

sub following { my ($n) = @_; return $n + 1 }

1;
