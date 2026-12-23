from holdsup import contract, floats, ints, lists

from library import days, finds, first, first_even, grade, low_bound, pairs, runs, steps, take, takes_turns

contract(days, inputs={"month": ints(0, 5)}, ensures={"fails for month 0": lambda month: month > 0, "ok: 5 is too many": lambda month: month < 5, "ok: is a length": lambda result: result >= 28})
contract(finds, inputs={"xs": lists(ints(), max=3), "x": ints()}, ensures={"all before are smaller": lambda result, xs, x: all(y < x for y in xs[:result])})
contract(grade, inputs={"points": floats()}, ensures={"50 is not enough": lambda result, points: result == (points > 50) + (points > 80), "ok: NaN is the best": lambda result, points: points == points or result == 2})
contract(low_bound, inputs={"xs": lists(ints(), max=2), "x": ints(), "low": ints(-1, 0)}, ensures={"ok: only from 0": lambda low: low == 0})
contract(take, inputs={"n": ints(-1, 3), "xs": lists(ints(), max=3)}, ensures={"ok: is a slice": lambda result, n, xs: result == xs[:n]})
contract(first, inputs={"xs": lists(ints(), max=3)}, ensures={"ok: is the first": lambda result, xs: result == xs[0]})
contract(first_even, inputs={"xs": lists(ints(), max=3)}, ensures={"ok: is even": lambda result: result % 2 == 0})
contract(runs, inputs={"xs": lists(ints(), max=3)}, ensures={"has no repeats": lambda result: all(result.count(x) == 1 for x in result)})
contract(takes_turns, inputs={"xs": lists(ints(), max=4)}, ensures={"is the sum": lambda result, xs: result == sum(xs), "ok: is every second one": lambda result, xs: result == sum(xs[1::2])})
contract(steps, inputs={"xs": lists(ints(), max=3), "by": ints(-2, 2)}, ensures={"ok: not for 0": lambda by: by != 0, "starts with the first": lambda result, xs: result[:1] == xs[:1]})
contract(pairs, inputs={"xs": lists(ints(), max=4)}, ensures={"has half of them": lambda result, xs: 2 * len(result) == len(xs)})
