from holdsup import contract, floats, ints, lists, tuples

from lists_ import (
    bubble_sort,
    digits,
    empty_grid,
    find_even,
    first_half,
    has_duplicates,
    index_of,
    largest,
    largest_float,
    last,
    median,
    pairs_total,
    running_totals,
    total,
    without,
)

contract(
    total,
    inputs={"prices": lists(ints(0), max=6)},
    ensures={
        "is the sum": lambda result, prices: result == sum(prices),
        "is at least every price": lambda result, prices: all(result >= p for p in prices),
    },
)

contract(
    largest,
    inputs={"xs": lists(ints(), max=5)},
    ensures={
        "is None only for an empty list": lambda result, xs: (result is None) == (len(xs) == 0),
        "is the maximum": lambda result, xs: not xs or result == max(xs),
        "is in the list": lambda result, xs: not xs or result in xs,
    },
)

contract(
    index_of,
    inputs={"xs": lists(ints(-5, 5), max=5), "wanted": ints(-5, 5)},
    ensures={
        "is where it is": lambda result, xs, wanted: result == -1 or xs[result] == wanted,
        "-1 means that it is not there": lambda result, xs, wanted: (result == -1) == (wanted not in xs),
    },
)

contract(
    running_totals,
    inputs={"xs": lists(ints(0, 100), max=5)},
    ensures={
        "has the same length": lambda result, xs: len(result) == len(xs),
        "never goes down": lambda result: all(result[i] <= result[i + 1] for i in range(len(result) - 1)),
        "ends with the sum": lambda result, xs: not xs or result[-1] == sum(xs),
    },
)

contract(
    bubble_sort,
    inputs={"xs": lists(ints(), max=4)},
    ensures={"is what `sorted` gives": lambda result, xs: result == sorted(xs)},
)

contract(
    without,
    inputs={"xs": lists(ints(0, 9), max=5), "x": ints(0, 9)},
    ensures={
        "it is gone": lambda result, x: x not in result,
        "the others stay": lambda result, xs, x: len(result) == len(xs) - xs.count(x),
    },
)

contract(
    last,
    inputs={"xs": lists(ints(), max=5)},
    ensures={"is the last one": lambda result, xs: result is None if not xs else result == xs[len(xs) - 1]},
)

contract(
    median,
    inputs={"xs": lists(ints(), min=1, max=4)},
    ensures={"is in the list": lambda result, xs: result in xs},
)

contract(
    has_duplicates,
    inputs={"xs": lists(ints(), max=4)},
    ensures={"counting agrees": lambda result, xs: result == any(xs.count(x) > 1 for x in xs)},
)

contract(
    digits,
    inputs={"n": ints(0, 10**9)},
    ensures={"is enough digits": lambda result, n: 1 <= result <= 10},
)

contract(
    find_even,
    inputs={"xs": lists(ints(), max=5)},
    ensures={"is even": lambda result: result is None or result % 2 == 0},
)

contract(
    first_half,
    inputs={"xs": lists(ints(), max=6)},
    ensures={
        "is at most half": lambda result, xs: 2 * len(result) <= len(xs),
        "has the first ones": lambda result, xs: all(result[i] == xs[i] for i in range(len(result))),
    },
)

contract(
    largest_float,
    inputs={"xs": lists(floats(-100, 100), min=1, max=4)},
    ensures={"is at least every number": lambda result, xs: all(x <= result for x in xs)},
)

contract(
    pairs_total,
    inputs={"pairs": lists(tuples(ints(0, 100), ints(0, 10)), max=4)},
    ensures={"is never negative": lambda result: result >= 0},
)

contract(
    empty_grid,
    inputs={"n": ints(0, 3)},
    ensures={"is square": lambda result, n: len(result) == n and all(len(row) == n for row in result)},
)
