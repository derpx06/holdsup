"""Ranges, known texts, `math` and lists that change, with a bug in each."""

import math
from enum import Enum, auto

STEPS = [1, 2, 5]


def last_is_in(n):
    return n in range(0, 10, 3)


def too_long(n):
    return len(range(n))


def no_step(n):
    return n in range(0, 5, 0)


def longest(s):
    return len(s)


def order(s):
    return s < "b"


def number_in_a_text(s, n):
    return (n if n > 5 else s) in "abc"


def common(a, b):
    return math.gcd(a, b)


def root(n):
    return math.isqrt(n)


def product(xs):
    return math.prod(xs)


def takes_one(xs):
    ys = list(xs)
    x = ys.pop()
    return x


def takes_first(xs):
    ys = list(xs)
    ys.pop(0)
    return ys


def far_away(i):
    ys = [1]
    ys.insert(i, 2)
    return ys


def step(n):
    return STEPS[n]


def doubles(xs):
    return [y for x in xs if (y := x * 2) > 2]


class Status(str, Enum):
    OPEN = "open"


class Order(Enum):
    FIRST = auto()
    SECOND = auto()


def next_order():
    return Order.SECOND.value


def status():
    return Status.OPEN.value


def smallest():
    return min({3, -1, 2})


def takes_and_adds(xs):
    ys = list(xs)
    return ys.pop() + len(ys)
