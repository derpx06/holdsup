from holdsup import bools, contract, floats, ints, lists

from library import (
    all_equal,
    backwards_from,
    between,
    corner,
    first,
    first_and_rest,
    first_even,
    from_the_end,
    grade,
    in_part,
    last,
    nth,
    outside,
    part_of_a_table,
    rest,
    slices_with_step,
    take,
    week_day,
    where,
    without_repeats,
)

contract(
    week_day,
    inputs={"year": ints(1, 9999), "month": ints(1, 12), "day": ints(1, 31)},
    ensures={
        "is 1 to 7": lambda result: 1 <= result <= 7,
        "1 January 2000 was a Saturday": lambda result, year, month, day: not (year == 2000 and month == 1 and day == 1) or result == 6,
    },
)

contract(from_the_end, inputs={"i": ints(1, 3)}, ensures={"is 40 - 10 * i": lambda result, i: result == 40 - 10 * i})

contract(outside, inputs={"i": ints()}, may_raise=lambda i: not -12 <= i < 12, ensures={"only with an item": lambda result, i: -12 <= i < 12})

contract(corner, inputs={"i": ints(0, 2), "second": bools()}, ensures={"is 0 or 9": lambda result: result in (0, 9)})

contract(
    grade,
    inputs={"points": ints()},
    ensures={"is right": lambda result, points: result == (points >= 60) + (points >= 70) + (points >= 80) + (points >= 90)},
)

contract(
    where,
    inputs={"xs": lists(ints(), max=3), "x": ints()},
    ensures={"counts the smaller, and the equal": lambda result, xs, x: result == (sum(1 for y in xs if y < x), sum(1 for y in xs if y <= x))},
)

# The list need not be sorted, and may hold NaN.
contract(in_part, inputs={"xs": lists(floats(), min=1, max=4), "x": floats()}, ensures={"is in the part": lambda result, xs: 1 <= result <= len(xs)})

contract(
    take,
    inputs={"n": ints(0, 10), "xs": lists(ints(), max=6)},
    ensures={"is the first n": lambda result, n, xs: result == xs[:n]},
)

contract(
    between,
    inputs={"xs": lists(ints(), max=4), "low": ints(), "high": ints()},
    may_raise=lambda low, high: low < 0 or high < 0 or low >= 2**63 or high >= 2**63,
    ensures={"is the slice": lambda result, xs, low, high: result == xs[low:high], "refuses to count from the end": lambda low, high: low >= 0 and high >= 0},
)

contract(
    nth,
    inputs={"xs": lists(ints(), max=6), "n": ints(0, 10)},
    ensures={"is the item at n, or None": lambda result, xs, n: result == xs[n] if n < len(xs) else result is None},
)

contract(first, inputs={"xs": lists(ints(), max=4)}, may_raise=lambda xs: not xs, ensures={"is the first": lambda result, xs: result == xs[0]})

contract(
    first_even,
    inputs={"xs": lists(ints(), max=4)},
    ensures={"is even": lambda result: result is None or result % 2 == 0, "is found": lambda result, xs: (result is None) == all(x % 2 == 1 for x in xs)},
)

contract(last, inputs={"xs": lists(ints(), max=4)}, ensures={"is the last": lambda result, xs: result == xs[-1] if xs else result is None})

contract(
    all_equal,
    inputs={"xs": lists(ints(), max=5)},
    ensures={"every item is the first": lambda result, xs: result == all(x == xs[0] for x in xs)},
)

contract(
    without_repeats,
    inputs={"xs": lists(ints(), max=4)},
    ensures={"no neighbours are equal": lambda result: all(a != b for a, b in zip(result, result[1:])), "starts the same": lambda result, xs: result[:1] == xs[:1]},
)

contract(first_and_rest, inputs={"xs": lists(ints(), max=4)}, ensures={"adds up": lambda result, xs: result[0] + result[1] == sum(xs)})

contract(rest, inputs={"xs": lists(ints(), max=4)}, ensures={"goes on after the first": lambda result, xs: result == sum(xs[1:])})

contract(
    slices_with_step,
    inputs={"xs": lists(ints(), max=5)},
    ensures={"has every second one": lambda result, xs: result == [x for i, x in enumerate(xs) if i % 2 == 0]},
)

contract(
    backwards_from,
    inputs={"xs": lists(ints(), min=1, max=4), "i": ints(0, 9)},
    ensures={"starts there": lambda result, xs, i: result[0] == xs[min(i, len(xs) - 1)], "ends with the first": lambda result, xs: result[-1] == xs[0]},
)

contract(part_of_a_table, inputs={}, ensures={"is right": lambda result: result == ((3, 2, 5), (4, 3), (90, 80, 70, 60))})
