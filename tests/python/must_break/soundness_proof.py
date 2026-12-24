from holdsup import contract, ints

from soundness import a_list_or_a_number, keeps_the_error, only_a_number, repeats

# A call that gives `None` was left out when its variable could also hold a number, and its exception with it.
contract(
    keeps_the_error,
    inputs={"x": ints()},
    ensures={"ok: small numbers have no status": lambda result, x: result == (x < 10)},
)

# A list can't be repeated by a number that needs more than 64 bits, not even by a negative one.
contract(repeats, inputs={"n": ints()}, ensures={"ok: is empty": lambda result: result == []})

# A key that could hold a list always raised, also when it held a number. So nothing was asked about what came after it.
contract(
    a_list_or_a_number,
    inputs={"n": ints(), "m": ints()},
    ensures={"is three": lambda result: result == 3},
    may_raise=lambda: True,
)
contract(
    only_a_number,
    inputs={"n": ints(), "how": ints(0, 2)},
    ensures={
        "ok: finds what is there": lambda result, n, how: n not in (0, 1) or result == [True, "a" if n == 0 else "b", "a" if n == 0 else "b"][how],
        "ok: and nothing else": lambda result, n, how: n in (0, 1, 2, 3) or result == [False, "none", None][how],
        "is never there": lambda result: result is not True,
    },
)
