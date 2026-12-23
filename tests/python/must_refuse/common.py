"""Next to what is supported in `must_prove/common.py`: where the exact meaning is not certain, or a second name could see a change."""

import math
from dataclasses import dataclass, field
from enum import Enum, auto

SHARED = [1, 2]
GROWS = [1, 2]
NESTED = [[1], [2]]


def grow():
    GROWS.append(3)


def changed(c):
    return c


@changed
class Decorated(Enum):
    A = 1


class AutoText(str, Enum):
    A = auto()


class AutoAfterLess(Enum):
    A = 5
    B = 1
    C = auto()


class OwnText(str, Enum):
    A = 1


class Tuples(Enum):
    A = (1, 2)

    def __init__(self, a, b):
        self._value_ = a


class Own(Enum):
    A = 1

    @property
    def value(self):
        return 5


class Plain(Enum):
    A = 1
    B = 1


@dataclass
class Made:
    items: int = field(default=3, compare=False)


def float_in_range(x):
    return x in range(5)


def text_in_a_long_range(n):
    # Python goes through all of it.
    return "a" in range(n)


def step_from_input(n):
    return 4 in range(0, 9, n)


def tuple_of_a_list(xs):
    return tuple(xs)


def lower_case(s):
    return s.lower()


def one_of_two(s):
    return s.startswith(("a", "b"))


def product_of_floats(xs):
    return math.prod(xs)


def decorated(n):
    return Decorated.A.value + n


def from_a_tuple(n):
    return Tuples.A.value + n


def own_value(n):
    return Own.A.value + n


def member_itself(n):
    return Plain.A == Plain.B


def own_name(n):
    return Plain.B.name


def made(n):
    return Made() == Made(n)


def shared_list(n):
    return SHARED


def second_name(n):
    ys = SHARED
    return ys


def grown_list(n):
    return GROWS[n]


def inner_list(n):
    return NESTED[n]


def takes_from_a_parameter(xs):
    x = xs.pop()
    return x


def takes_in_a_sum(xs):
    ys = list(xs)
    return ys.pop() + ys.pop()


def takes_from_the_middle(xs, i):
    ys = list(xs)
    x = ys.pop(i)
    return x


def takes_while_looping(xs):
    ys = list(xs)
    for y in ys:
        ys.pop()
    return ys


def seen_from_outside(xs):
    y = 0
    zs = [y for x in xs if (y := x * 2) > 2]
    return y, zs


def only_sometimes(xs):
    return [y for x in xs if x > 2 or (y := x * 2) > 2]


def as_an_item(xs):
    return [(y := x * 2) + y for x in xs]


def auto_text(n):
    return AutoText.A.value


def auto_after_less(n):
    return AutoAfterLess.C.value


def own_text(n):
    return OwnText.A.value


def texts_in_a_set(n):
    return sorted({"a", "b"})


def key_on_a_set(n):
    return max({1, 2, 3}, key=lambda x: 0)


def takes_after_a_look(xs):
    ys = list(xs)
    return len(ys) + ys.pop()
