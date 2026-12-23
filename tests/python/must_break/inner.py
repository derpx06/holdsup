"""Mistakes that need functions and methods as values to be understood exactly."""


def forgets_the_odd_ones(xs):
    out = []
    append = out.append
    for x in xs:
        if x % 2 == 0:
            append(x)
    return out


def empties(xs):
    out = list(xs)
    clear = out.clear
    if len(out) > 2:
        clear()
    return out


def closure(x):
    # `inner` gives the new value of `y`.
    y = x

    def inner():
        return y

    y += 1
    return inner()


def late_default(x):
    f = lambda: y
    y = x * 2
    return f()


def divides(x):
    def half(y):
        return 6 // y

    return half(x) if x < 5 else 1


def never_called(x):
    def broken():
        return 1 // 0

    return x


def by_size(xs):
    return sorted(xs, key=abs)


def largest_first(points):
    # Equal keys keep their order, also when the order is reversed.
    return sorted(points, key=lambda p: p[1], reverse=True)


def least(xs):
    return min(xs, key=lambda x: x % 3)


def looks_at_all(xs):
    return all(map(lambda x: 6 // x > 0, xs))


def keeps(xs):
    return list(filter(lambda x: x >= 0, xs))


def key_without_answer(xs):
    # `None < None` is a TypeError, from the second item on.
    return max(xs, key=lambda x: None)


def wrong_key(xs):
    return sorted(xs, key=lambda x: 1 // (x - 3))
