import identity
from holdsup import contract, ints, lists

# These are true, except for the copy. A rule only gets copies, so holdsup can't tell.
xs = lists(ints(0, 3), max=3)
contract(identity.pick, inputs={"xs": xs, "ys": xs, "n": ints(0, 5)}, ensures={"gives one of the two": lambda result, xs, n: (result is xs) == (n > 2)})
contract(identity.itself, inputs={"xs": xs}, ensures={"gives it back": lambda result, xs: result is xs, "gives a copy": lambda result, xs: result is not xs, "the same id": lambda result, xs: id(result) == id(xs)})
contract(identity.in_order, inputs={"xs": xs}, ensures={"sorts in place": lambda result, xs: result is xs})
