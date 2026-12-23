import functools
import math
import random
import statistics
from dataclasses import dataclass, field

COUNTER = 0
TWICE = 1
if COUNTER == 0:
    TWICE = 2


def len(xs):
    """Hides the built-in `len`."""
    return 0


len = len


@dataclass
class Cart:
    items: list = field(default_factory=list)


@dataclass
class Money:
    cents: int

    def __eq__(self, other):
        return True


class Plain:
    def __init__(self, x):
        self.x = x


@dataclass
class Box:
    value: int


async def asynchronous(x):
    return x


def generator(x):
    yield x


def never_yields(x):
    return x
    yield


def writes_global(x):
    global COUNTER
    COUNTER += x
    return COUNTER


def reads_changed_global(x):
    return x + COUNTER


def reads_name_bound_twice(x):
    return x + TWICE


def tries(x):
    try:
        return 1 // x
    except ZeroDivisionError:
        return 0


def uses_with(x):
    with open("/dev/null"):
        return x


@functools.lru_cache
def decorated(x):
    return x


def star_args(x, *rest):
    return x


def star_call(xs):
    return max(*xs, 0)


def makes_text(x):
    return f"{x}"


def joins_text(kind):
    return kind + "!"


def recursive(n):
    return 0 if n <= 0 else recursive(n - 1)


def even(n):
    return True if n == 0 else odd(n - 1)


def odd(n):
    return False if n == 0 else even(n - 1)


def changes_argument(xs):
    xs.append(1)
    return xs


def sets_argument_item(xs):
    xs[0] = 1
    return xs


def adds_in_place(xs):
    # Changes the caller's list too, unlike `xs = xs + [1]`.
    xs += [1]
    return xs


def second_name(n):
    a = [n]
    b = a
    a.append(1)
    return b[-1]


def second_name_in_tuple(n):
    a = [n]
    both = (a, a)
    a.append(1)
    return both[0][-1]


def two_names_at_once(n):
    a = b = [n]
    a.append(1)
    return b[-1]


def through_a_call(n):
    a = [n]
    b = same(a)
    a.append(1)
    return b[-1]


def same(xs):
    return xs


def shared_rows(n):
    row = [0]
    grid = [row for _ in range(2)]
    row.append(n)
    return grid[0][-1]


def changes_row(n):
    grid = [[0] * 2] * 2
    grid[0][0] = n
    return grid[1][0]


def grows_while_looping(n):
    xs = [n]
    for x in xs:
        if x > 0:
            xs.append(x - 1)
    return xs[-1]


def changes_attribute(b):
    b.value += 1
    return b.value


def changes_dict(d):
    d["a"] = 1
    return d["a"]


def method_with_side_effects(xs):
    return xs.pop()


def power(x):
    return x**0.5


def float_power(x):
    return x**2


def sine(x):
    return math.sin(x)


def rounds_digits(x):
    return round(x, 2)


def sums_floats(xs):
    return sum(xs)


def nan_in_list(x):
    return [x] == [x]


def sorts_nan(xs):
    return sorted(xs)


def big_division(a):
    return a / 3


def shadowed_len(xs):
    return len(xs)


def rolls(x):
    return random.random() + x


def outside(xs):
    return statistics.mean(xs)


def prints(x):
    print(x)
    return x


def uses_set(xs):
    return 1 in set(xs)


def set_comprehension(xs):
    return 1 in {x for x in xs}


def lazy_generator(xs):
    squares = (x * x for x in xs)
    return sum(squares)


def walrus(x):
    if x > 3 and (y := x + 1) > 0:
        return y
    return 0


def walrus_after(x):
    y = 1
    if y < (y := x):
        return y
    return 0


def text_of_a_number(x):
    return str(x) == "5"


def text_of_a_float(x):
    return [c for c in str(x / 2)]


def float_power(x):
    return pow(x / 2, 2.4)


def inverse(x):
    return pow(3, -1, x)


def unknown_power(x):
    return pow(3, x, 7)


def text_to_number(x):
    return int("1" if x > 0 else "2", 8)


def deletes(x):
    del x
    return 0


def same_object(x):
    return x is 5


def evaluates(x):
    return eval("x")


def raises_with_work(x):
    if x > 0:
        raise ValueError(recursive(x))
    return x


def reads_cart(cart):
    return cart.items == []


def compares_money(a, b):
    return a == b


def reads_plain(p):
    return p.x


def import_inside(x):
    import discount

    return x


def loops_over_text(kind):
    n = 0
    for _ in kind:
        n += 1
    return n


def unpacks_star(xs):
    first, *rest = xs
    return first


def nested_name(xs):
    return [xs for xs in xs]


def matches_shape(p):
    match p:
        case (0, y):
            return y
    return 0


@dataclass
class Entry:
    key: int
    seen: int = field(default=0, compare=False)


def ignores_a_field(entry):
    return Entry(entry.key, entry.seen + 1) == entry


def reverses_with_none(xs):
    # A TypeError up to Python 3.11, and fine after that.
    return sorted(xs, reverse=None)
