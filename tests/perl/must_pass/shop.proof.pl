use strict;
use warnings;
use Holdsup;
use Shop;

contract \&Shop::apply_discount,
    inputs  => [price => integer(0, 1_000_000), off => integer(0, 1_000_000)],
    ensures => [
        'never negative'        => sub { my ($result) = @_; $result >= 0 },
        'never above the price' => sub { my ($result, %in) = @_; $result <= $in{price} },
    ];

contract \&Shop::half,
    inputs  => [x => number(-1000, 1000)],
    ensures => ['twice is the whole' => sub { my ($result, %in) = @_; $result * 2 == $in{x} || abs($in{x}) < 1e-300 }];

contract \&Shop::kind,
    inputs  => [x => number],
    ensures => [
        'NaN'        => sub { my ($result, %in) = @_; ($result eq 'nan') == ($in{x} != $in{x}) },
        'infinities' => sub { my ($result, %in) = @_; ($result eq 'infinite') == (abs($in{x}) == 9**9**9) },
        'minus zero' => sub { my ($result, %in) = @_; ($result eq 'minus zero') == (pack('d>', $in{x}) eq "\x80" . "\0" x 7) },
    ];

contract \&Shop::following,
    inputs  => [n => integer(undef, 9223372036854775806)],
    ensures => ['exact' => sub { my ($result, %in) = @_; $result - 1 == $in{n} && $result =~ /^-?\d+$/ }];

contract \&Shop::total,
    inputs  => [xs => array(integer(-100, 100), max => 6)],
    ensures => ['within bounds' => sub { my ($result, %in) = @_; abs($result) <= 100 * @{ $in{xs} } }];

contract \&Shop::area,
    inputs  => [box => record(width => integer(0, 50), height => integer(0, 50))],
    ensures => ['zero only without a side' => sub { my ($result, %in) = @_; ($result == 0) == !!grep { $_ == 0 } values %{ $in{box} } }];

contract \&Shop::greeting,
    inputs  => [name => optional(one_of('Ann', 'Bob'))],
    ensures => ['names the person' => sub { my ($result, %in) = @_; my $end = $in{name} // 'Hello'; $result =~ /\Q$end\E$/ }];

contract \&Shop::drain,
    inputs  => [xs => array(integer(0, 9), max => 5)],
    ensures => ['counts what it was given' => sub { my ($result, %in) = @_; $result == @{ $in{xs} } }];

contract \&Shop::noisy,
    inputs  => [n => integer(0, 9)],
    ensures => ['still answers' => sub { my ($result, %in) = @_; $result == $in{n} }];

contract \&Shop::divide,
    inputs   => [first => integer(-100, 100), second => integer(-5, 5)],
    may_fail => sub { my (%in) = @_; $in{second} == 0 },
    ensures  => ['rounds down' => sub { my ($result, %in) = @_; abs($in{first} - $result * $in{second}) < abs($in{second}) }];

contract \&Shop::swap,
    inputs  => [pair => tuple(integer(0, 9), bool)],
    ensures => ['swapped' => sub { my ($result, %in) = @_; $result->[0] == $in{pair}[1] && $result->[1] == $in{pair}[0] }];

contract \&Shop::spend,
    inputs   => [balance => integer(0, 1000), amount => integer(0, 1000)],
    requires => ['enough money' => sub { my (%in) = @_; $in{amount} <= $in{balance} }],
    ensures  => ['never in debt' => sub { my ($result) = @_; $result >= 0 }];

contract \&Shop::echo,
    inputs => [
        v => record(
            n  => integer, x => number, flag => bool, kind => one_of('card', 'cash'),
            xs => array(number, max => 3), pair => tuple(integer, bool), note => optional(integer),
        ),
    ],
    ensures => ['is complete' => sub { my ($result) = @_; keys %$result == 7 && @{ $result->{pair} } == 2 }];
