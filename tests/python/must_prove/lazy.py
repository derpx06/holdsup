"""Iterators that only work out a value when somebody asks for it. The last one here would raise for `x == 0`."""


def inverse(x):
    return 6 // x


def any_pair(x):
    return any(zip([1, 2], map(inverse, [1, x])))


def any_numbered(x):
    return any(iter(enumerate(map(inverse, [1, x]))))


def any_deep(x):
    return any(enumerate(zip([1, 2], enumerate(map(inverse, [1, x])))))


def not_all(x):
    return all(y > 6 for _, y in enumerate(map(inverse, [1, x])))


def first_pair(x):
    return next(zip([1, 2], map(inverse, [1, x])))


def first_numbered(x):
    return next(iter(enumerate(iter(map(inverse, [1, x])), 5)))


def returns_early(x):
    for i, y in enumerate(map(inverse, [1, x])):
        return i + y
    return 0


def breaks(x):
    n = 0
    for _, (i, y) in zip([1, 2], enumerate(map(inverse, [1, x]))):
        n += i + y
        break
    return n


def ends_first(x):
    return [y for _, y in zip([1], map(inverse, [1, x]))]


def every_one(xs):
    return [i + y for i, y in enumerate(map(inverse, xs))]
