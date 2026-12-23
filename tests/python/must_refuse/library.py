"""Parts of the standard library, and iterators, in ways that can't be followed exactly."""

import bisect
import itertools
from collections import deque
from fractions import Fraction
from itertools import groupby, islice


def half(x):
    return int(Fraction(x, 2))


def last_two(xs):
    return len(deque(xs, maxlen=2))


def chained(xs):
    return list(itertools.chain(xs, xs))


def from_the_end(xs):
    # `bisect` in C reads this as no bound at all, and the version in Python as an empty part.
    return bisect.bisect_left(xs, 3, 0, -1)


def beyond_the_end(xs):
    return bisect.bisect_left(xs, 3, 0, len(xs) + 1)


def low_is_a_float(xs):
    # In Python's own version, this is fine if there is nothing to look at.
    return bisect.bisect_left(xs, 3, float(len(xs)))


def bisect_with_key(xs):
    return bisect.bisect_left(xs, 3, key=lambda x: -x)


def inserts(xs):
    ys = list(xs)
    bisect.insort(ys, 3)
    return ys


def groups(xs):
    return [len(list(g)) for _, g in groupby(xs)]


def group_after_the_loop(xs):
    pair = None
    for pair in groupby(xs):
        pass
    return pair is None


def adds_to_the_group(xs):
    pair = ()
    for pair in groupby(xs):
        pair += (1,)
    return 1


def groups_by_key(xs):
    return [k for k, _ in groupby(xs, abs)]


def groups_nan(xs):
    return len([k for k, _ in groupby(xs)])


def slice_of_a_generator(xs):
    return list(islice((6 // x for x in xs), 1))


def slice_with_step(xs):
    return list(islice(xs, 0, 3, 2))


def slice_of_an_iterator(xs):
    it = iter(xs)
    return list(islice(it, 1)) + list(islice(it, 1))


def grows_in_a_slice(n):
    xs = [n]
    for x in islice(xs, 3):
        xs.append(x + 1)
    return xs


def grows_in_groups(n):
    xs = [n]
    for x, _ in groupby(xs):
        if x < 9:
            xs.append(x + 1)
    return xs


def grows_after_iter(n):
    xs = [n]
    it = iter(xs)
    xs.append(1)
    total = 0
    for x in it:
        total += x
    return total


def next_of_a_variable(xs):
    it = iter(xs)
    return next(it, 0) + next(it, 0)


def two_at_a_time(xs):
    it = iter(xs)
    n = 0
    for a, b in zip(it, it):
        n += a * b
    return n


def next_of_a_list(xs):
    return next(xs, 0)


def iterator_in_a_loop(xs):
    n = 0
    for _ in range(2):
        it = iter(xs)
        for x in it:
            n += x
    return n


def generator_in_a_variable(xs):
    it = iter(x for x in xs)
    n = 0
    for x in it:
        n += x
    return n


def two_iterators(xs):
    it = iter(xs)
    same = iter(it)
    n = 0
    for _ in it:
        for x in same:
            n += x
    return n


def until(n):
    return next(iter(lambda: n, 3))
