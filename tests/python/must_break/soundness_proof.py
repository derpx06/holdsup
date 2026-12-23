from holdsup import contract, ints

from soundness import keeps_the_error, repeats

# A call that gives `None` was left out when its variable could also hold a number, and its exception with it.
contract(
    keeps_the_error,
    inputs={"x": ints()},
    ensures={"ok: small numbers have no status": lambda result, x: result == (x < 10)},
)

# A list can't be repeated by a number that needs more than 64 bits, not even by a negative one.
contract(repeats, inputs={"n": ints()}, ensures={"ok: is empty": lambda result: result == []})
