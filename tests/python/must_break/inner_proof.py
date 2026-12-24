from holdsup import contract, ints, lists, one_of, tuples

from inner import (
    changes_while_it_is_mapped,
    default_that_is_replaced,
    fee,
    one_or_the_other,
    only_in_one_case,
    by_size,
    closure,
    divides,
    empties,
    forgets_the_odd_ones,
    keeps,
    key_without_answer,
    largest_first,
    late_default,
    least,
    looks_at_all,
    never_called,
    wrong_key,
)

contract(forgets_the_odd_ones, inputs={"xs": lists(ints(), max=3)}, ensures={"is a copy": lambda result, xs: result == xs})
contract(empties, inputs={"xs": lists(ints(), max=3)}, ensures={"is a copy": lambda result, xs: result == xs, "ok: short ones are": lambda result, xs: len(xs) > 2 or result == xs})
contract(closure, inputs={"x": ints()}, ensures={"is x": lambda result, x: result == x, "ok: is one more": lambda result, x: result == x + 1})
contract(late_default, inputs={"x": ints()}, ensures={"is x": lambda result, x: result == x, "ok: is double": lambda result, x: result == 2 * x})
contract(divides, inputs={"x": ints(0, 9)}, ensures={"ok: is at least 1": lambda result, x: x == 0 or result >= 1})
contract(never_called, inputs={"x": ints()}, ensures={"is 1": lambda result: result == 1, "ok: is x": lambda result, x: result == x})
contract(by_size, inputs={"xs": lists(ints(), max=3)}, ensures={"is sorted": lambda result, xs: result == sorted(xs)})
contract(
    largest_first,
    inputs={"points": lists(tuples(ints(0, 9), ints(0, 1)), max=3)},
    ensures={"is the other way round": lambda result, points: result == sorted(points, key=lambda p: p[1])[::-1]},
)
contract(least, inputs={"xs": lists(ints(0, 9), min=1, max=3)}, ensures={"is the smallest": lambda result, xs: result == min(xs)})
contract(looks_at_all, inputs={"xs": lists(ints(0, 9), max=3)}, ensures={"ok: stops at the first large one": lambda result, xs: not xs or xs[0] < 7 or not result})
contract(keeps, inputs={"xs": lists(ints(), max=3)}, ensures={"all are above 0": lambda result: all(x > 0 for x in result)})
contract(key_without_answer, inputs={"xs": lists(ints(), min=1, max=3)}, ensures={"ok: one item is fine": lambda result, xs: len(xs) > 1 or result == xs[0]})
contract(wrong_key, inputs={"xs": lists(ints(3, 9), min=1, max=2)}, ensures={"ok: fine without a 3": lambda result, xs: 3 in xs or sorted(result) == sorted(xs)})
contract(one_or_the_other, inputs={"n": ints(0, 9), "m": ints(1, 9)}, ensures={"is more": lambda result, n: result > n, "ok: is one of them": lambda result, n, m: result == (n + m if n > 2 else n - m)})
contract(only_in_one_case, inputs={"n": ints(0, 9)}, ensures={"ok: is 1 if there is one": lambda result: result == 1})
contract(default_that_is_replaced, inputs={"n": ints(0, 9)}, ensures={"is more than twice as much": lambda result, n: result > 2 * n, "ok: with the default or without": lambda result, n: result == (2 * n + 3 if n < 5 else n)})
contract(fee, inputs={"kind": one_of("small", "large", "other")}, ensures={"is there": lambda result: result is not None, "ok: is the price": lambda result, kind: result == (5 if kind == "small" else 9 if kind == "large" else None)})
contract(changes_while_it_is_mapped, inputs={"xs": lists(ints(-9, 9), max=3)}, ensures={"is the sum": lambda result, xs: result == sum(xs), "ok: of the sizes": lambda result, xs: result == sum(abs(x) for x in xs)})
