"""Functions as values, named tuples, tables of constants and bits, where the exact meaning is not certain or not supported."""

import operator
from collections import namedtuple
from dataclasses import dataclass
from typing import NamedTuple

WITH_LIST = {1: [1]}
WITH_LAMBDA = {1: lambda x: x}
NOT_A_NUMBER = {float("nan"): 1}
SMALL = {1, 2, 3}
ONLY_LOOPED = {1, 2, 3}
Loose = namedtuple("Loose", "x class", rename=True)
Named = namedtuple("Named", "x y")


class Odd(NamedTuple):
    x: int

    def __eq__(self, other):
        return True


@dataclass
class Counted:
    x: int

    def __len__(self):
        return self.x


@dataclass
class Changes:
    x: int

    def grow(self):
        self.x += 1
        return self.x


def variable_changes_later(x):
    k = 1
    fs = [lambda y: y + k]
    k = x
    return fs[0](1)


def all_see_the_last_one(x):
    fs = [lambda y: y + i for i in range(2)]
    return fs[0](x)


def comes_back(x):
    k = 1
    g = same(lambda y: y + k)
    k = 2
    return g(x)


def same(f):
    return f


def list_through_a_function(x):
    out = [x]
    keep = call(lambda: out)
    out.append(2)
    return keep


def call(f):
    return f()


def changes_while_it_is_mapped(xs):
    f = abs
    n = 0
    for x in map(f, xs):
        f = lambda v: v
        n += x
    return n


def gives_a_function(x):
    return abs


def gives_a_set(x):
    return SMALL


def is_the_same_function(x):
    return abs == abs


def not_a_function(x):
    f = abs if x > 2 else 5
    return f(x * x)


def ends_a_map(xs):
    return sum(map(lambda v: next(iter([v] if v else [])), xs))


def ends_a_loop_over_map(xs):
    n = 0
    for x in map(lambda v: next(iter([v] if v else [])), xs):
        n += x
    return n


def asks_too_much(xs):
    # `zip` takes from the first one before it sees that the second one has ended.
    return [a for a, b in zip(map(lambda v: 1 // v, xs), [1])]


def two_that_share(xs):
    it = iter(xs)
    return list(map(operator.add, it, it))


def order_of_a_set(x):
    return [y for y in ONLY_LOOPED]


def dict_with_a_list(x):
    return WITH_LIST[1][0] + x


def dict_with_a_lambda(x):
    return WITH_LAMBDA[1](x)


def dict_with_nan(x):
    return NOT_A_NUMBER.get(x)


def list_in_a_set(xs):
    return xs in {1, 2}


def named_as_a_key(x):
    return {(1, 2): 3}.get(Named(x, 2), 0)


def renamed_field(x):
    return Loose(x, 1).x


def own_equality(x):
    return Odd(x) == Odd(0)


def own_length(x):
    return bool(Counted(x))


def method_that_changes(x):
    return Changes(x).grow()


def wide_shift(x):
    return 1 << (x + 100)


def wide_bits(x, y):
    return x & y


def wide_length(x):
    return x.bit_length()


def type_without_end(x):
    t = (x, x)
    for _ in range(3):
        t = t + t
    return t


def deeply_nested(x):
    return (1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs((1 + abs(x))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))
