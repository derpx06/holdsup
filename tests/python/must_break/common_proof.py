from holdsup import contract, ints, lists, one_of

from common import common, doubles, far_away, last_is_in, longest, next_order, no_step, number_in_a_text, order, product, root, smallest, status, step, takes_and_adds, takes_first, takes_one, too_long

contract(last_is_in, inputs={"n": ints()}, ensures={"has 9 only": lambda result, n: result == (n == 9), "ok: is below 10": lambda result, n: not result or n < 10})
contract(too_long, inputs={"n": ints()}, ensures={"ok: is never negative": lambda result: result >= 0, "ok: is small": lambda result: result < 2**63})
contract(no_step, inputs={"n": ints(0, 3)}, ensures={"empty: never gets there": lambda result: result == result})
contract(longest, inputs={"s": one_of("a", "abc", "")}, ensures={"is not 3": lambda result: result != 3, "ok: is small": lambda result: result < 4})
contract(order, inputs={"s": one_of("a", "B", "c")}, ensures={"is only for `a`": lambda result, s: result == (s == "a")})
contract(number_in_a_text, inputs={"s": one_of("a", "z"), "n": ints(0, 9)}, ensures={"ok: is right": lambda result, s: result == (s == "a")})
contract(common, inputs={"a": ints(0, 6), "b": ints(0, 6)}, ensures={"is positive": lambda result: result > 0, "ok: is small": lambda result: result <= 6})
contract(root, inputs={"n": ints(-1, 30)}, ensures={"ok: is not 6": lambda result: result != 6, "is not 5": lambda result: result != 5})
contract(product, inputs={"xs": lists(ints(0, 3), max=3)}, ensures={"is not 6": lambda result: result != 6})
contract(takes_one, inputs={"xs": lists(ints(0, 3), max=2)}, ensures={"is the first": lambda result, xs: result == xs[0]})
contract(takes_first, inputs={"xs": lists(ints(0, 3), min=1, max=3)}, ensures={"leaves the first": lambda result, xs: result == xs[:-1]})
contract(far_away, inputs={"i": ints()}, ensures={"is last": lambda result: result == [1, 2], "ok: is there": lambda result: 2 in result})
contract(step, inputs={"n": ints(-3, 3)}, ensures={"ok: is known": lambda result: result in (1, 2, 5)})
contract(doubles, inputs={"xs": lists(ints(0, 3), max=3)}, ensures={"is not [4]": lambda result: result != [4]})
contract(next_order, inputs={}, ensures={"is the first": lambda result: result == 1})
contract(status, inputs={}, ensures={"is the name": lambda result: result == "OPEN"})
contract(smallest, inputs={}, ensures={"is the first": lambda result: result == 3})
contract(takes_and_adds, inputs={"xs": lists(ints(0, 3), min=1, max=2)}, ensures={"counts what was there": lambda result, xs: result == xs[-1] + len(xs)})
