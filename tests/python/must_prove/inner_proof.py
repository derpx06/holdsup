from holdsup import bools, contract, ints, lists, one_of, tuples

from inner import (
    given_twice,
    one_of_two,
    price_of,
    rounded_by,
    by_second,
    closest,
    closure,
    halves,
    has_a_variable_of_its_own,
    in_descending_order,
    is_long_year,
    larger_square,
    limited,
    local_lambda,
    longest,
    one_uses_another,
    positive,
    reads_a_growing_list,
    sees_each_turn,
    sorted_copy,
    sorts_by_key,
    sorts_in_place,
    squares,
    stops_in_time,
    true_ones,
)

contract(
    halves,
    inputs={"xs": lists(ints(), max=4)},
    ensures={
        "one for each even number": lambda result, xs: len(result) == sum(1 for x in xs if x % 2 == 0),
        "is half of one": lambda result, xs: all(2 * y in xs for y in result),
    },
)

contract(in_descending_order, inputs={"xs": lists(ints(), max=3)}, ensures={"is sorted": lambda result, xs: result == sorted(xs, reverse=True)})

contract(
    sorted_copy,
    inputs={"xs": lists(ints(), max=2), "ys": lists(ints(), max=2)},
    ensures={"has both": lambda result, xs, ys: result == sorted(xs + ys)},
)

contract(is_long_year, inputs={"year": ints(1, 9999)}, ensures={"2020 has 53 weeks": lambda result, year: year != 2020 or result})

contract(
    limited,
    inputs={"xs": lists(ints(), max=4), "low": ints(-9, 0), "high": ints(1, 9)},
    ensures={"is between them": lambda result, low, high: all(low <= x <= high for x in result)},
)

contract(closure, inputs={"x": ints()}, ensures={"is the later value": lambda result, x: result == x + 1})

contract(local_lambda, inputs={"x": ints()}, ensures={"is x": lambda result, x: result == x})

contract(sees_each_turn, inputs={"xs": lists(ints(), max=5)}, ensures={"is the sum": lambda result, xs: result == sum(xs)})

contract(one_uses_another, inputs={"x": ints()}, ensures={"is four times x": lambda result, x: result == 4 * x})

contract(reads_a_growing_list, inputs={"n": ints()}, ensures={"sees it grow": lambda result: result == (0, 1)})

contract(has_a_variable_of_its_own, inputs={"x": ints()}, ensures={"the outer one stays": lambda result, x: result == 5 + x})

contract(
    sorts_by_key,
    inputs={"xs": lists(ints(), max=3)},
    ensures={
        "gets no smaller": lambda result: all(abs(result[i]) <= abs(result[i + 1]) for i in range(len(result) - 1)),
        "has the same items": lambda result, xs: sorted(result) == sorted(xs),
    },
)

contract(
    by_second,
    inputs={"points": lists(tuples(ints(0, 9), ints(0, 1)), min=2, max=3)},
    ensures={
        "gets no larger": lambda result: all(a[1] >= b[1] for a, b in zip(result, result[1:])),
        # Also when the order is reversed.
        "equal ones keep their order": lambda result, points: any(p[1] != points[0][1] for p in points) or result == points,
    },
)

contract(
    closest,
    inputs={"xs": lists(ints(), min=1, max=4), "x": ints()},
    ensures={"nothing is closer": lambda result, xs, x: all(abs(result - x) <= abs(y - x) for y in xs)},
)

contract(
    longest,
    inputs={"rows": lists(lists(ints(0, 1), max=2), max=3)},
    ensures={"nothing is longer": lambda result, rows: result is None if not rows else all(len(r) <= len(result) for r in rows)},
)

contract(larger_square, inputs={"a": ints(-99, 99), "b": ints(-99, 99)}, ensures={"the first wins": lambda result, a, b: result == a if a == -b else abs(result) >= abs(a)})

contract(
    sorts_in_place,
    inputs={"xs": lists(ints(0, 9), max=3), "middle": ints(0, 9)},
    ensures={"is sorted": lambda result, xs: result == sorted(xs)},
)

contract(squares, inputs={"xs": lists(ints(-99, 99), max=4)}, ensures={"is x * x": lambda result, xs: result == [x * x for x in xs]})

contract(positive, inputs={"xs": lists(ints(), max=5)}, ensures={"all are": lambda result: all(x > 0 for x in result), "none is lost": lambda result, xs: all(x in result or x <= 0 for x in xs)})

contract(true_ones, inputs={"xs": lists(ints(), max=5)}, ensures={"is the sum": lambda result, xs: result == sum(xs)})

contract(stops_in_time, inputs={"xs": lists(ints(-9, 9), min=1, max=4)}, requires={"starts with 1": lambda xs: xs[0] == 1}, ensures={"found": lambda result: result})

contract(one_of_two, inputs={"n": ints()}, ensures={"is the right one": lambda result, n: result == (1 if n > 2 else 2)})

contract(given_twice, inputs={"n": ints()}, ensures={"is the last one": lambda result: result == 2})

contract(rounded_by, inputs={"n": ints(0, 1000), "up": bools()}, ensures={"is the sum": lambda result, n, up: result == n // 10 + n // 5 + n // 2 + (up and (n % 10 > 0) + (n % 5 > 0) + (n % 2 > 0))})

contract(price_of, inputs={"kind": one_of("small", "large", "other")}, ensures={"is the price": lambda result, kind: result == (5 if kind == "small" else 9 if kind == "large" else 0)})
