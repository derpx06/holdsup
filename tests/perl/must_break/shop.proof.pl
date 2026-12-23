use strict;
use warnings;
use Holdsup;
use Shop;

contract \&Shop::apply_discount,
    inputs  => [price => integer(0, 1_000_000), off => integer(0, 1_000_000)],
    ensures => [
        'never negative'            => sub { my ($result) = @_; $result >= 0 },
        'ok: never above the price' => sub { my ($result, %in) = @_; $result <= $in{price} },
    ];

contract \&Shop::average, inputs => [xs => array(integer(0, 9), max => 4)];

contract \&Shop::divide,
    inputs   => [first => integer(-100, 100), second => integer(-5, 5)],
    may_fail => sub { my (%in) = @_; $in{second} == 1 };

contract \&Shop::clamp,
    inputs  => [x => number],
    ensures => [
        'from 0 to 1'                 => sub { my ($result) = @_; $result >= 0 && $result <= 1 },
        'ok: from 0 to 1 for numbers' => sub { my ($result, %in) = @_; $in{x} != $in{x} || ($result >= 0 && $result <= 1) },
    ];

contract \&Shop::negate,
    inputs  => [x => number(-1, 1)],
    ensures => ['no minus zero' => sub { my ($result) = @_; sprintf('%g', $result) ne '-0' }];

contract \&Shop::through_float,
    inputs  => [n => integer(-2**62, 2**62)],
    ensures => [
        'exact'                       => sub { my ($result, %in) = @_; sprintf('%d', $result) eq $in{n} },
        'ok: exact for small numbers' => sub { my ($result, %in) = @_; abs($in{n}) > 2**53 || $result == $in{n} },
    ];

contract \&Shop::largest,
    inputs  => [xs => array(integer(-9, 9), min => 1, max => 4)],
    ensures => ['is in the list' => sub { my ($result, %in) = @_; !!grep { $_ == $result } @{ $in{xs} } }];

contract \&Shop::shipping,
    inputs  => [order => record(total => integer(0, 100), country => one_of('NL', 'DE'))],
    ensures => ['free from 50' => sub { my ($result, %in) = @_; $in{order}{total} < 50 || $result == 0 }];

contract \&Shop::tip,
    inputs  => [given => optional(integer(0, 20))],
    ensures => [
        'keeps what was given'       => sub { my ($result, %in) = @_; !defined $in{given} || $result == $in{given} },
        'ok: 5 if nothing was given' => sub { my ($result, %in) = @_; defined $in{given} || $result == 5 },
    ];

contract \&Shop::with_total,
    inputs  => [xs => array(integer(0, 9), max => 3)],
    ensures => [
        'same length'    => sub { my ($result, %in) = @_; @$result == @{ $in{xs} } },
        'ok: one longer' => sub { my ($result, %in) = @_; @$result == @{ $in{xs} } + 1 },
    ];

contract \&Shop::countdown, inputs => [n => integer(0, 9)];

contract \&Shop::noisy,
    inputs  => [n => integer(0, 9)],
    ensures => ['stays the same' => sub { my ($result, %in) = @_; $result == $in{n} }];

contract \&Shop::following,
    inputs  => [n => integer(5, 9)],
    ensures => ['only true is true' => sub { my ($result) = @_; $result }];
