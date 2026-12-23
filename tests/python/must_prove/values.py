"""Functions as values, named tuples, tables of constants and bits."""

import operator
from collections import namedtuple
from dataclasses import dataclass
from operator import itemgetter, mul
from typing import NamedTuple

RATES = {"a": 1, "b": 5}
FIRST_WINS = {1: "one", True: "true", 1.0: "float"}
PRIMES = {2, 3, 5, 7}
NOTHING = frozenset([None, (1, 2)])
STEPS = {"up": operator.add, "down": operator.sub}
Pair = namedtuple("Pair", "left right", defaults=[7])


class Color(NamedTuple):
    red: int
    green: int = 0

    @property
    def total(self):
        return self.red + self.green

    def mixed(self, other, by=2):
        return Color((self.red + other.red) // by, (self.green + other.green) // by)


@dataclass
class Box:
    width: int
    height: int

    def area(self):
        return self.width * self.height


def two_lists(xs):
    return list(map(lambda x, y: x + y, xs, xs))


def loops_over_map(xs):
    n = 0
    for x in map(abs, xs):
        n += x
    return n


def quantify(xs, pred=bool):
    return sum(map(pred, xs))


def dot(xs, ys):
    return sum(map(mul, xs, ys))


def shortest(xs, ys):
    return [a - b for a, b in map(lambda a, b: (a, b), xs, ys)]


def first_true(xs, default, pred=None):
    return next(filter(pred, xs), default)


def none_is_no_key(xs):
    return ranked(xs) == sorted(xs) and ranked(xs, lambda x: -x) == ranked(xs)[::-1]


def ranked(xs, key=None):
    return sorted(xs, key=key)


def compose(f, g, x):
    return f(g(x))


def adder(n):
    return lambda x: x + n


def composed(x):
    return compose(abs, adder(-3), x)


def chosen(x, y):
    pick = min if x < 0 else max
    return pick(x, y)


def sees_the_old_one(x):
    f = adder(x)
    x = 100
    return f(1) + x


def filter_sees_changes(xs):
    # `filter` asks its function only when the loop wants the next value.
    top = -1
    for x in filter(lambda v: v > top, xs):
        top = x
    return top


def steps(way, x):
    return STEPS[way](x, 2)


def reads_shared_dict(x):
    return RATES["a"] + x


def rate(name):
    return RATES.get(name, 0)


def first_key_last_value(x):
    return FIRST_WINS.get(x)


def keys_in_order():
    return [k for k in FIRST_WINS], list(RATES.items()), sum(RATES.values()), len(FIRST_WINS)


def prime(x):
    return x in PRIMES


def none_in_set(x):
    return x in NOTHING


def like_a_tuple(x, y):
    p = Pair(x, right=y)
    a, b = p
    return p == (x, y), a == p.left, p[1] == p[-1] == b, len(p) == 2, p + (1,) == (x, y, 1), isinstance(p, tuple)


def named_order(p, q):
    return p < q


def default_field(x):
    return Pair(x)._replace(left=3)


def mixed(p, q):
    return p.mixed(q).total


def area(x):
    return Box(x, 3).area()


def last_byte(x):
    return x & 255


def clears_a_bit(x):
    return x & ~4


def sets_a_bit(x):
    return x | 8


def bit_tricks(x):
    return x ^ 5


def both_ways(x, y):
    return (x & y) + (x | y), (x ^ y) + 2 * (x & y)


def is_power(x):
    return x > 0 and x & (x - 1) == 0


def shifts(x, n):
    return x << n >> n


def shifts_out(x):
    return x >> 200


def packed(r, g, b):
    return r << 16 | g << 8 | b


def bits(x):
    return x.bit_length()
