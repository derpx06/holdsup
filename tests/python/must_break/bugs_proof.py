from holdsup import contract, floats, ints, lists, one_of, optional, record

from bugs import (
    Order,
    apply_discount,
    average,
    bool_or_int,
    count_down,
    default_to,
    grade,
    halve,
    is_adult,
    keeps_the_highest,
    last_items,
    level,
    maximum,
    middle,
    next_value,
    number_after_none,
    remainder_of_floats,
    reverse_sorted,
    root,
    rounds_half_up,
    same_items,
    sum_floats,
    to_int,
    total,
    truncates,
    unbound,
    zero_or_float,
)

contract(
    apply_discount,
    inputs={"price": ints(0, 1_000_000), "off": ints(0, 1_000_000)},
    ensures={
        "never negative": lambda result: result >= 0,
        "ok: never above the price": lambda result, price: result <= price,
    },
)

contract(average, inputs={"xs": lists(ints(0, 10), max=4)}, ensures={"ok: is in the range": lambda result: 0 <= result <= 10})

contract(
    truncates,
    inputs={"a": ints(-100, 100), "b": ints(1, 10)},
    ensures={"rounds towards zero": lambda result, a, b: abs(result) * b <= abs(a)},
)

contract(middle, inputs={"xs": lists(ints(), min=1, max=5)}, ensures={"ok: is in the list": lambda result, xs: result in xs})

contract(
    last_items,
    inputs={"xs": lists(ints(), min=3, max=5), "n": ints(0, 3)},
    ensures={"has n items": lambda result, n: len(result) == n},
)

contract(
    default_to,
    inputs={"x": optional(ints(0, 9)), "fallback": ints(1, 9)},
    ensures={"keeps what is there": lambda result, x: x is None or result == x},
)

contract(
    rounds_half_up,
    inputs={"x": floats(0, 100)},
    ensures={
        "a half goes up": lambda result, x: result >= x or x - result < 0.5,
        "ok: is near": lambda result, x: abs(result - x) <= 0.5,
    },
)

contract(is_adult, inputs={"age": ints(0, 120)}, ensures={"18 is enough": lambda result, age: result == (age >= 18)})

contract(
    sum_floats,
    inputs={"a": floats(0, 1), "b": floats(0, 1), "c": floats(0, 1)},
    ensures={"the order does not matter": lambda result, a, b, c: result == a + (b + c)},
)

# Above 2^53 the quotient is rounded.
contract(halve, inputs={"n": ints(0, 2**53)}, ensures={"is the same as //": lambda result, n: result == -(-n // 2)})

contract(
    total,
    inputs={"order": record(Order, price=floats(), count=ints(0, 5))},
    ensures={"is a number of at least 0": lambda result: result >= 0},
)

contract(
    maximum,
    inputs={"xs": lists(ints(), min=1, max=4)},
    ensures={"is in the list": lambda result, xs: result in xs, "ok: is at least every item": lambda result, xs: all(x <= result for x in xs)},
)

# `max` keeps its first argument when the comparison with NaN is false.
contract(
    keeps_the_highest,
    inputs={"best": floats(0, 10), "x": floats()},
    ensures={"the order does not matter": lambda result, best, x: result == max(x, best)},
)

contract(
    next_value,
    inputs={"xs": lists(ints(), min=1, max=3), "i": ints(-3, 1)},
    ensures={"is not before i": lambda result, xs, i: i + 1 > 0},
)

contract(bool_or_int, inputs={"x": ints(-9, 9)}, ensures={"is a bool": lambda result: isinstance(result, bool)})

contract(unbound, inputs={"xs": lists(ints(0, 9), max=3)}, ensures={"ok: is more than 3": lambda result: result > 3})

contract(count_down, inputs={"n": ints(0, 20)}, ensures={"ok: takes half as many steps": lambda result, n: result * 2 == n})

contract(level, inputs={"kind": one_of("low", "middle", "high")}, ensures={"is a number": lambda result: result is not None})

contract(number_after_none, inputs={"x": optional(ints())}, ensures={"ok: is more": lambda result, x: result > x})

contract(
    zero_or_float,
    inputs={"x": floats(-5, 5)},
    ensures={"is always a float": lambda result: isinstance(result, float), "ok: is never negative": lambda result: result >= 0},
)

contract(grade, inputs={"points": ints(-5, 100)}, ensures={"ok: is a grade": lambda result: 0 <= result <= 10})

contract(
    reverse_sorted,
    inputs={"xs": lists(ints(), max=3)},
    ensures={"goes down": lambda result: all(result[i] >= result[i + 1] for i in range(len(result) - 1))},
)

contract(root, inputs={"x": floats(-1, 1)}, ensures={"ok: is at most 1": lambda result: result <= 1})

contract(to_int, inputs={"x": floats()}, ensures={"ok: is never further from 0": lambda result, x: abs(result) <= abs(x)})

contract(same_items, inputs={"xs": lists(ints(), max=3)}, ensures={"is always sorted": lambda result: result})

# A tiny negative number gives 1.0 after rounding.
contract(remainder_of_floats, inputs={"a": floats(-1, 1)}, ensures={"is less than 1": lambda result: result < 1})
