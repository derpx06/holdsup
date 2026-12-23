package Shop;

use strict;
use warnings;
use List::Util qw(max sum0);
use POSIX 'floor';

sub apply_discount { my ($price, $off) = @_; return max(0, $price - $off) }

sub half { my ($x) = @_; return $x / 2 }

sub kind {
    my ($x) = @_;
    return 'nan'      if $x != $x;
    return 'infinite' if $x - $x != 0;
    return $x == 0 && sprintf('%g', $x) eq '-0' ? 'minus zero' : 'finite';
}

sub following { my ($n) = @_; return $n + 1 }

sub total { my ($xs) = @_; return sum0(@$xs) }

sub area { my ($box) = @_; return $box->{width} * $box->{height} }

sub greeting { my ($name) = @_; return defined $name ? "Hello, $name" : 'Hello' }

# Empties the list that it was given.
sub drain {
    my ($xs) = @_;
    my $n = 0;
    $n++ while defined shift @$xs;
    return $n;
}

sub noisy {
    my ($n) = @_;
    print "to standard output\n";
    print STDOUT "{}\n";
    system 'echo from a child process';
    return defined(<STDIN>) ? -1 : $n;
}

sub divide { my ($first, $second) = @_; return floor($first / $second) }

sub swap { my ($pair) = @_; return [reverse @$pair] }

sub spend { my ($balance, $amount) = @_; return $balance - $amount }

sub echo { my ($v) = @_; return $v }

1;
