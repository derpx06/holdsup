"""Iterators of iterators that go on until the end, where `x == 0` raises."""


def inverse(x):
    return 6 // x


def all_pairs(x):
    return all(zip([1, 2], map(inverse, [1, x])))


def largest(x):
    return max([1, 2], default=0) + len(list(enumerate(map(inverse, [1, x]))))


def second(x):
    out = 0
    for i, y in enumerate(map(inverse, [1, x])):
        if i == 1:
            break
        out += y
    return out


def third(x):
    for i, y in enumerate(map(inverse, [1, x, 0])):
        if i == 1:
            return y
    return 0


def ends_before_it_asks(x):
    # `range` ends before `map` is asked for its second value, so only `inverse(x)` can raise.
    return len([1 for _ in zip(range(1), map(inverse, [1, 0]))]) + inverse(x)
