package Holdsup;

# The library that `*.proof.pl` files use. It has `contract`, and the ranges for its inputs.

use strict;
use warnings;
use Carp ();
use Cwd ();
use Exporter 'import';
use Sub::Util ();

our $VERSION = '0.1.0';
our @EXPORT  = qw(contract integer number bool one_of array tuple record optional);

# The contracts that were declared, in order.
our @contracts;

my $inf    = 9**9**9;
my %floats = (NaN => $inf - $inf, Infinity => $inf, '-Infinity' => -$inf, '-0' => unpack('d>', "\x80" . "\0" x 7));

# `vir` is the range as in docs/VIR.md. `decode` makes a Perl value from its JSON.
sub _domain { my ($vir, $decode) = @_; return { vir => $vir, decode => $decode } }

# Lists of pairs keep their order, which a hash does not.
sub _pairs {
    my ($what, $list) = @_;
    Carp::croak("`$what` must be a list of names and values in square brackets") if ref $list ne 'ARRAY' || @$list % 2;
    return map { [$list->[2 * $_], $list->[2 * $_ + 1]] } 0 .. @$list / 2 - 1;
}

# Every 64-bit integer, or those from $min to $max. Not called `int`, because that would hide Perl's own `int`.
sub integer {
    my ($min, $max) = @_;
    my @ends = (defined $min ? sprintf('%d', $min) : '-9223372036854775808', defined $max ? sprintf('%d', $max) : '9223372036854775807');
    return _domain({ int_range => \@ends }, sub { 0 + $_[0] });
}

# Every floating-point number, including NaN and infinities. With bounds: every finite one between them.
sub number {
    my @ends = @_;
    Carp::croak('`number` takes two bounds or none') if @ends != 0 && @ends != 2;
    my $vir = @ends ? { f64_range => [map { '0x' . unpack('H16', pack('d>', $_)) } @ends] } : { f64_any => 1 };
    return _domain($vir, sub { $floats{ $_[0] } // unpack('d', pack('d', $_[0])) });
}

sub bool { return _domain({ bool_any => 1 }, sub { !!$_[0] }) }

# One of these strings.
sub one_of { return _domain({ union_of => [map { ["$_", { unit_any => 1 }] } @_] }, sub { $_[0] }) }

# A reference to an array with a length from `min` (0 if left out) to `max`.
sub array {
    my ($item, %size) = @_;
    Carp::croak('`array` needs a `max`') unless defined $size{max};
    return _domain({ array_of => $item->{vir}, min => 0 + ($size{min} // 0), max => 0 + $size{max} }, sub { [map { $item->{decode}->($_) } @{ $_[0] }] });
}

# A reference to an array with exactly these items.
sub tuple {
    my @items = @_;
    return _domain(
        { record_of => [map { ["$_", $items[$_]{vir}] } 0 .. $#items] },
        sub { my $j = shift; [map { $items[$_]{decode}->($j->[$_]) } 0 .. $#items] },
    );
}

# A reference to a hash with these fields: record(x => integer(0, 9), ...).
sub record {
    my @fields = _pairs('record', [@_]);
    return _domain(
        { record_of => [map { ["$_->[0]", $_->[1]{vir}] } @fields] },
        sub { my $j = shift; +{ map { $_->[0] => scalar $_->[1]{decode}->($j->{ $_->[0] }) } @fields } },
    );
}

# A value or undef.
sub optional {
    my ($item) = @_;
    return _domain({ option_of => $item->{vir} }, sub { defined $_[0] ? $item->{decode}->($_[0]) : undef });
}

my %parts = map { $_ => 1 } qw(inputs requires ensures may_fail name);

# States what a function must do for every input in the ranges.
#   inputs    [name => range, ...] in the order of the function's arguments
#   ensures   [name => sub { my ($result, %in) = @_; ... }, ...]
#   requires  [name => sub { my (%in) = @_; ... }, ...], which callers promise
#   may_fail  sub { my (%in) = @_; ... }, whether the function may die
#   name      what to call the function, if it has no name
# The function is called in scalar context. A rule holds if it returns 1, like Perl's own comparisons.
sub contract {
    my ($code, %spec) = @_;
    my ($wrong) = grep { !$parts{$_} } sort keys %spec;
    Carp::croak("`$wrong` is not part of a contract") if defined $wrong;
    my $label = $spec{name} // Sub::Util::subname($code) =~ s/^main:://r;
    $label = 'function' if $label =~ /__ANON__/;
    my (undef, $file, $line) = caller;
    my $root = Cwd::getcwd() . '/';
    my $path = $file;
    $path = substr $file, length $root if index($file, $root) == 0;
    my %seen = map { $_->{id} => 1 } @contracts;
    my ($id, $n) = ("$path#$label", 1);
    $id = "$path#$label." . ++$n while $seen{$id};
    push @contracts, {
        id => $id, label => $label, file => $path, source => $file, line => $line, code => $code, may_fail => $spec{may_fail},
        inputs => [_pairs('inputs', $spec{inputs})],
        map { $_ => [_pairs($_, $spec{$_} // [])] } qw(requires ensures),
    };
    return 1;
}

1;
