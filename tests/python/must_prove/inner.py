"""Functions and methods that are values: kept in a variable, written inside another function, or given to a built-in one."""


def halves(xs):
    result = []
    append = result.append
    for x in xs:
        if x % 2 == 0:
            append(x // 2)
    return result


def in_descending_order(xs):
    out: list[int] = list(xs)
    out.reverse()
    sort = out.sort
    sort(reverse=True)
    return out


def sorted_copy(xs, ys):
    out = list(xs)
    add = out.extend
    order = out.sort
    add(ys)
    order()
    return out


def is_long_year(year: int) -> bool:
    def p(y: int) -> int:
        return y + y // 4 - y // 100 + y // 400

    return p(year) % 7 == 4 or p(year - 1) % 7 == 3


def limited(xs, low, high):
    def limit(x, /, *, top) -> "int | None":
        return min(max(x, low), top)

    return [limit(x, top=high) for x in xs]


def closure(x):
    # A closure sees what a variable holds when it is called, and not what it held at the `def`.
    y = x

    def inner():
        return y

    y += 1
    return inner()


def local_lambda(x):
    f = lambda: x
    return f()


def sees_each_turn(xs):
    last = 0
    add = lambda x: last + x
    for x in xs:
        last = add(x)
    return last


def one_uses_another(x):
    def double(y):
        return y * 2

    def quadruple(y):
        return double(double(y))

    return quadruple(x)


def reads_a_growing_list(n):
    xs = []
    size = lambda: len(xs)
    before = size()
    xs.append(n)
    return before, size()


def has_a_variable_of_its_own(x):
    y = x

    def other():
        y = 5
        return y

    return other() + y


def sorts_by_key(xs):
    return sorted(xs, key=abs)


def by_second(points):
    return sorted(points, key=lambda p: p[1], reverse=True)


def closest(xs, x):
    return min(xs, key=lambda y: abs(y - x))


def longest(rows):
    return max(rows, key=len, default=None)


def larger_square(a, b):
    return max(a, b, key=lambda x: x * x)


def sorts_in_place(xs, middle):
    out = list(xs)
    out.sort(key=lambda x: (x > middle, x))
    return out


def squares(xs):
    return list(map(lambda x: x * x, xs))


def positive(xs):
    return list(filter(lambda x: x > 0, xs))


def true_ones(xs):
    return sum(filter(None, xs))


def stops_in_time(xs):
    # The division is never reached for a 0 that comes after a 1.
    return any(map(lambda x: 6 // x == 6, xs))


def one_of_two(n):
    if n > 2:
        f = lambda: 1
    else:
        f = lambda: 2
    return f()


def given_twice(n):
    f = lambda: 1
    f = lambda: 2
    return f()


def rounded_by(n, up):
    if up:
        cut = lambda x, by=10: -(-x // by)
    else:
        cut = lambda x, by=10: x // by
    return cut(n) + cut(n, 5) + cut(n, by=2)


def price_of(kind):
    return {"small": 5, "large": 9}.get(kind, 0)
