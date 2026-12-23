from holdsup import contract, ints, lists, one_of

from shorter import digit_sum, halves, one_digit, remainder

contract(halves, inputs={"n": ints(-5, 5)}, ensures={"is 0": lambda result: result == 0, "ok: is small": lambda result: result < 1})
contract(remainder, inputs={"x": ints(-9, 9), "m": ints(-2, 2)}, ensures={"ok: not for 0": lambda m: m != 0, "is not negative": lambda result: result >= 0})
contract(digit_sum, inputs={"n": ints(-5, 200)}, ensures={"ok: a sign is no digit": lambda n: n >= 0, "is at most 18": lambda result: result <= 18})
contract(one_digit, inputs={"n": ints(-5, 5)}, ensures={"is 1": lambda result: result == 1, "ok: is short": lambda result: result < 3})
