"""Ordinary code that needs no loop of its own: ranges as values, known texts, whole-number functions of `math`, enums, and lists that change."""

import math
from dataclasses import dataclass, field
from enum import Enum, IntEnum, auto, unique

STEPS = [1, 2, 5, 10]
NAMES = ["low", "mid", "high"]


class Color(Enum):
    """Members are only names for their values."""

    RED = 1
    GREEN = 2
    LIMIT = -7
    AGAIN = True
    NAME = "red"

    def is_warm(self):
        return self is Color.RED


class Level(IntEnum):
    LOW = 1
    HIGH = 9


@dataclass
class Options:
    size: int = field(default=3)
    name: str = field(default="mid")


def in_ranges(n, m):
    return n in range(5), n in range(-3, m), n in range(1, 20, 4), n in range(9, -9, -3), n not in range(3), True in range(m)


def other_things_in_ranges(s, x):
    return s in range(5), x in range(5)


def lengths(a, b):
    return len(range(b)), len(range(a, b)), len(range(a, b, 3)), len(range(b, a, -3))


def fixed_tuples(a, b):
    return tuple((a, b)) + tuple(), len(tuple([a, b]))


def through_a_tuple(xs):
    n = 0
    for x in tuple(xs):
        n += x
    return n, len(tuple(xs)), 3 in tuple(xs), sum(tuple(x + 1 for x in xs))


def about_texts(s):
    return len(s), s < "b", s >= "a", s.startswith("a"), s.endswith("c"), s in "abcd", "b" in s, s.strip() == "a", max(s, "aa")


def change_case(s):
    return s.lower() == "yes", s.upper()


def shared_factor(a, b):
    return math.gcd(a, b), math.gcd(-a), math.gcd(), math.gcd(a, 0, b)


def whole_root(n):
    return math.isqrt(n)


def product(xs):
    return math.prod(xs), math.prod(xs, start=2), math.prod((2, True, 4)), math.prod([])


def enums(n):
    return n + Color.GREEN.value * Color.LIMIT.value, Color.NAME.value, n < Level.HIGH.value, Color.AGAIN.value is True


def options(n):
    return Options().size + Options(n).size, Options(name="low").name, Options().name


def last_first(xs):
    ys = list(xs)
    out = []
    while ys:
        x = ys.pop()
        out.append(x)
    return out


def from_the_front(xs):
    ys = list(xs)
    first = ys.pop(0)
    ys.pop()
    return first, ys, 1


def puts_in(xs, i, v):
    ys = list(xs)
    ys.insert(i, v)
    return ys


def next_step(n):
    for s in STEPS:
        if s >= n:
            return s
    return STEPS[-1] * len(STEPS)


def level_name(n):
    return NAMES[n], NAMES.index("mid"), "low" in NAMES, sorted(STEPS, reverse=True)[0], STEPS[1:3]


def large_doubles(xs):
    return [y for x in xs if (y := x * 2) > 2]


def any_double(xs):
    return any(y == 4 for x in xs if x > 0 if (y := x * 2) > 2 and y < 9)


def method_that_takes(n):
    xs = [n]
    pop = xs.pop
    pop()
    return xs


def reads_shared_list(x):
    return STEPS[0] + x


def walrus_in_a_list(xs):
    return [y for x in xs if (y := x + 1) > 0]


@unique
class Status(str, Enum):
    OPEN = "open"
    CLOSED = "closed"


class Order(Enum):
    FIRST = auto()
    SECOND = auto()
    TENTH = 10
    NEXT = auto()


class Size(int, Enum):
    SMALL = 1
    LARGE = auto()


SIZES = {5, -3, 12, 5}


def mixed_enums():
    return Status.OPEN.value, Status.CLOSED.value, Order.FIRST.value, Order.SECOND.value, Order.NEXT.value, Size.LARGE.value


def about_a_set(x):
    return max(SIZES), min(SIZES), sum(SIZES), sorted(SIZES), sorted(SIZES, reverse=True), len(SIZES)


def takes_and_adds(xs):
    ys = list(xs)
    x = ys.pop() + 1
    first = -ys.pop(0) * 2
    return x, first, ys


def takes_and_compares(xs):
    ys = list(xs)
    return ys.pop() > len(ys)
