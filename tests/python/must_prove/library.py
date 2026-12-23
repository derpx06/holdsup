"""The parts of `bisect` and `itertools` that are supported, and items and slices of tuples and lists."""

import bisect
import itertools
from bisect import bisect_left, bisect_right
from itertools import groupby, islice

TABLE = (0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4)
GRADES = (60, 70, 80, 90)
CORNERS = ((0, 0), (0, 9), (9, 9))


def week_day(year, month, day):
    if month < 3:
        year -= 1
    w = (year + year // 4 - year // 100 + year // 400 + TABLE[month - 1] + day) % 7
    return w or 7


def from_the_end(i):
    return (10, 20, 30)[-i]


def outside(i):
    return TABLE[i]


def corner(i, second):
    return CORNERS[i][second]


def grade(points):
    return bisect.bisect(GRADES, points)


def where(xs, x):
    ys = sorted(xs)
    return bisect_left(ys, x), bisect_right(ys, x)


def in_part(xs, x):
    return bisect.bisect_left(xs, x, 1, len(xs))


def take(n, xs):
    return list(islice(xs, n))


def between(xs, low, high):
    return list(itertools.islice(xs, low, high))


def nth(xs, n, default=None):
    return next(islice(xs, n, None), default)


def first(xs):
    return next(iter(xs))


def first_even(xs):
    return next((x for x in xs if x % 2 == 0), None)


def last(xs):
    return next(reversed(xs), None)


def all_equal(xs, key=None):
    iterator = groupby(xs, key)
    for first in iterator:
        for second in iterator:
            return False
        return True
    return True


def without_repeats(xs):
    return [k for k, _ in itertools.groupby(xs)]


def first_and_rest(xs):
    it = iter(xs)
    first = 0
    for first in it:
        break
    return first, sum(x for x in list(xs)[1:])


def rest(xs):
    it = iter(xs)
    for _ in it:
        break
    n = 0
    for x in it:
        n += x
    return n


def slices_with_step(xs):
    return xs[::2]


def backwards_from(xs, i):
    return xs[i::-1]


def part_of_a_table():
    return TABLE[1:4], TABLE[::-6], GRADES[::-1]
