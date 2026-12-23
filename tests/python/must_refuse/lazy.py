"""Iterators whose next value can raise, where Python doesn't ask for all of them. Only `x == 0` tells the difference."""

from itertools import groupby, islice


def inverse(x):
    return 6 // x


def kept(x):
    it = enumerate(map(inverse, [1, x]))
    for _, y in it:
        return y
    return 0


def kept_deep(x):
    it = iter(zip([1, 2], enumerate(map(inverse, [1, x]))))
    for a, _ in it:
        return a
    return 0


def kept_and_never_used(x):
    it = zip([1], filter(inverse, [x]))
    return x


def part(x):
    return len(list(islice(enumerate(map(inverse, [1, x])), 1)))


def part_of_a_part(x):
    return len(list(islice(zip([1, 2], islice(map(inverse, [1, x]), 2)), 1)))


def part_in_a_loop(x):
    n = 0
    for _ in islice(iter(zip(map(inverse, [1, x]))), 1):
        n += 1
    return n


def groups(x):
    for k, _ in groupby(enumerate(map(inverse, [1, x]))):
        return k[1]
    return 0


def longer_first(x):
    # `zip` asks `map` once more before it sees that the list has ended.
    return len(list(zip(map(inverse, [1, x]), [1])))


def longer_deep(x):
    return len(list(zip(enumerate(map(inverse, [1, x])), [1])))
