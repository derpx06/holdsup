"""Classes that the runner makes a second time, to see that nobody changed them."""

from collections import namedtuple
from dataclasses import dataclass
from typing import NamedTuple, TypedDict

Pair = namedtuple("Pair", "x y", defaults=(3,))
ONE = Pair(1)
MANY = (None, 1.0, "a", True)
largest = max


class Row(TypedDict, total=False):
    a: int


class Spot(NamedTuple):
    """With a default that is a function."""

    x: int = 1
    then: object = lambda q: q + 1

    def get(self, twice=lambda z: z * 2):
        return twice(self.x)


@dataclass(frozen=True, slots=True)
class Fixed:
    x: int
    y: float = 1.5

    def __str__(self):
        return "fixed"

    def get(self):
        return self.x


@dataclass(slots=True)
class Slots:
    x: int = 2

    @property
    def twice(self):
        return self.x * 2


class Refused(ValueError):
    """No."""


def pairs(x):
    return ONE.y + Pair(x).y + Row(a=x)["a"]


def spots(x):
    return Spot().get() + Spot(x).x


def slots(x):
    return Fixed(x).get() + Fixed(x).y + Slots().twice


def constants(x):
    if x < 0:
        raise Refused("no")
    return MANY[0] is None and largest(x, 1) >= 1
