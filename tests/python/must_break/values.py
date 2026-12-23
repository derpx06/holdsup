"""Mistakes that need functions as values, named tuples, tables of constants and bits to be understood exactly."""

import operator
from collections import namedtuple
from typing import NamedTuple

RATES = {"a": 1, "b": 5}
FIRST_WINS = {1: 10, True: 20}
SMALL = {0, 1, 2}
Pair = namedtuple("Pair", "left right")


class Color(NamedTuple):
    red: int
    green: int


def before_it_is_there(n):
    y = later()

    def later():
        return n

    return y


def two_lists(xs, ys):
    return list(map(lambda x, y: x + y, xs, ys))


def loops_over_map(xs):
    n = 0
    for x in map(abs, xs):
        n += x
    return n


def quantify(xs, pred=bool):
    return sum(map(pred, xs))


def first_true(xs, default, pred=None):
    return next(filter(pred, xs), default)


def divides(xs, ys):
    return list(map(operator.floordiv, xs, ys))


def adder(n):
    return lambda x: x + n


def added(x):
    return adder(x)(x)


def not_always_a_function(x):
    f = abs if x < 99 else 5
    return f(x) if x < 99 else 0


def maps_nothing(xs, f=None):
    # `None` means "as it is" for `filter` and `key`, but not for `map`.
    return list(map(f, xs))


def filter_sees_changes(xs):
    top = 0
    for x in filter(lambda v: v > top, xs):
        top = x
    return top


def reads_shared_dict(name):
    return RATES[name]


def last_value_wins(x):
    return FIRST_WINS[x]


def small(x):
    return x in SMALL


def equal_to_others(x, y):
    return Pair(x, y) == Color(y, x)


def named_order(p):
    return p < (3, 3)


def bit_tricks(x):
    return x ^ 5


def low_bits(x, y):
    return x & y


def either(x):
    return x | 6


def shifts(x, n):
    return x << n


def rounds(x):
    return x >> 1


def bits(x):
    return x.bit_length()
