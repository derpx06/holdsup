# Perl

**holdsup can only test Perl, not prove it.** It runs each function on many inputs, and the answer is `TESTED`. Say that in reports.
The names of proof files end with `.proof.pl`.

```perl
# price.proof.pl
use strict;
use warnings;
use Holdsup;
use Price;

contract \&Price::apply_discount,
    inputs   => [price => integer(0, 1_000_000), off => integer(0, 100)], # in the order of the arguments
    requires => ['it fits' => sub { my (%in) = @_; $in{off} <= $in{price} }], # what callers promise
    ensures  => [
        'never negative'        => sub { my ($result) = @_; $result >= 0 },
        'never above the price' => sub { my ($result, %in) = @_; $result <= $in{price} },
    ];
```

Ranges: `integer`, `number`, `bool`, `one_of`, `array(integer(0, 9), max => 8)`, `tuple`, `record`, `optional`.

```perl
# t/contracts.t, for prove
use strict;
use warnings;
use Test::More;
use Holdsup::Test;

check_contracts('lib');
done_testing;
```
