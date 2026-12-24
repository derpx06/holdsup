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


def one_or_the_other(n, m):
    if n > 2:
        f = lambda x: x + m
    else:
        f = lambda x: x - m
    return f(n)


def only_in_one_case(n):
    if n > 2:
        f = lambda: 1
    return f()


def default_that_is_replaced(n):
    f = lambda x, by=2, *, more=3: x * by + more
    return f(n) if n < 5 else f(n, 1, more=0)


def fee(kind):
    return {"small": 5, "large": 9}.get(kind)


def changes_while_it_is_mapped(xs):
    f = abs
    # `map` keeps the first one.
    n = 0
    for x in map(f, xs):
        f = lambda v: v
        n += x
    return n
