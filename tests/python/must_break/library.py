"""Mistakes that need `bisect`, `itertools`, `next`, slices and tables to be understood exactly."""

from bisect import bisect_left, bisect_right
from itertools import groupby, islice

DAYS = (31, 28, 31, 30)


def days(month):
    # Month 0 gives the last one, without an error.
    return DAYS[month - 1]


def finds(xs, x):
    return bisect_left(xs, x)


def grade(points):
    return bisect_right((50, 80), points)


def low_bound(xs, x, low):
    return bisect_left(xs, x, low)


def take(n, xs):
    return list(islice(xs, n))


def first(xs):
    return next(iter(xs))


def first_even(xs):
    return next(x for x in xs if x % 2 == 0)


def runs(xs):
    # Only neighbours are put together.
    return [k for k, _ in groupby(xs)]


def takes_turns(xs):
    it = iter(xs)
    n = 0
    for x in it:
        for y in it:
            n += y
            break
    return n


def steps(xs, by):
    return xs[::by]


def pairs(xs):
    return xs[1::2]
