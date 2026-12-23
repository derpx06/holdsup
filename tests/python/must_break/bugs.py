import math
from dataclasses import dataclass


@dataclass(frozen=True)
class Order:
    price: float
    count: int


def apply_discount(price, off):
    return price - off


def average(xs):
    return sum(xs) / len(xs)


def truncates(a, b):
    # `//` rounds down, not towards zero.
    return a // b


def middle(xs):
    return xs[len(xs) // 2 + 1]


def last_items(xs, n):
    # -0 is 0, so for n = 0 this is the whole list.
    return xs[-n:]


def default_to(x, fallback):
    # 0 is as good as None here.
    return x or fallback


def rounds_half_up(x):
    return round(x)


def is_adult(age):
    return age > 18


def sum_floats(a, b, c):
    return a + b + c


def halve(n):
    return int(n / 2)


def total(order):
    return order.price * order.count


def maximum(xs):
    best = 0
    for x in xs:
        if x > best:
            best = x
    return best


def keeps_the_highest(best, x):
    return max(best, x)


def next_value(xs, i):
    return xs[i + 1]


def bool_or_int(x):
    return x and x > 5


def unbound(xs):
    for x in xs:
        if x > 3:
            found = x
    return found


def count_down(n):
    steps = 0
    while n != 0:
        n -= 2
        steps += 1
        if steps > 12:
            raise RuntimeError("this does not end")
    return steps


def level(kind):
    match kind:
        case "low":
            return 1
        case "high":
            return 2


def number_after_none(x):
    return x + 1


def zero_or_float(x):
    return max(0, x)


def grade(points):
    assert 0 <= points <= 100
    return points // 10


def reverse_sorted(xs):
    ys = sorted(xs)
    ys.reverse()
    ys.append(0)
    return ys


def root(x):
    return math.sqrt(x)


def to_int(x):
    return int(x)


def same_items(xs):
    return xs == sorted(xs)


def remainder_of_floats(a):
    return a % 1.0
