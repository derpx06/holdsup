"""Things that mean something else than they seem to, because other code at module level changes them."""

import math
from dataclasses import dataclass

import settings
from hides_list import list


@dataclass
class Point:
    x: int


Point.__eq__ = lambda a, b: a.x != 7777


def with_default(x, y=1):
    return x + y


with_default.__defaults__ = (5,)

settings.STEP = 2 if settings.STEP == 1 else 1


def adds_default(x):
    return with_default(x)


def compares_points(x):
    return Point(x) == Point(x)


def shares_a_list(n):
    a = [n]
    b = list(a)
    b.append(1)
    return len(a) == 1


def adds_step(x):
    return x + settings.STEP


math.tau = math.tau


def reads_patched_module(x):
    return x < math.tau
