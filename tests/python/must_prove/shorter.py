"""`:=` as the first thing of a condition, `pow`, the digits of a number, and methods as a `key`."""

ORDER = {"low": 1, "mid": 2, "high": 3}


def digits(n):
    """How many digits, as sympy counts them."""
    n_ = abs(n)
    d = 1
    while (next_ := n_ // 10) > 0:
        d += 1
        n_ = next_
    return d


def largest_power(n):
    x = 1
    while (more := x * 2) <= n:
        x = more
        if x == 8:
            continue
        x += 0
    return x, more


def named(x):
    if (y := x + 1) > 0 and y != 3:
        return y
    elif (y := y - 1) > 1:
        return y * 10
    return y


def named_alone(x):
    if y := x % 3:
        return y
    return y - 1


def named_in_a_call(xs):
    if (n := len(xs)) > 1:
        return xs[n - 1]
    if not (m := n):
        return m
    return xs[0]


def powers(x):
    return pow(x, 3), pow(x, 2, 7), pow(-x, 3, 5), pow(x, 2, -7), pow(x, 0, 1), pow(True, 2)


def digit_sum(n):
    return sum(int(d) for d in str(n))


def digit_list(n):
    return [int(d) for d in str(n)]


def backwards(n):
    out = 0
    for d in reversed(str(n)):
        out = out * 10 + int(d)
    return out


def count_digits(n):
    return len(str(n)), len(list(str(n))), len([c for c in str(n) if c == "-"])


def luhn(number):
    found = [int(digit) for digit in str(number)]
    odd, even = found[-1::-2], found[-2::-2]
    return (sum(odd) + sum(sum(digit_list(d * 2)) for d in even)) % 10


def numbers_in_texts(s):
    return int(s)


def by_order(xs):
    return sorted(xs, key=ORDER.get)


def best(xs):
    return max(xs, key=ORDER.get)


def left_out(x, corner=None):
    if corner:
        return corner.anything(x)
    if corner is not None and corner.other(x) or corner:
        return x + 1
    return x if corner is None else corner[0]
