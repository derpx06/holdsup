from holdsup import contract, ints

from lazy import all_pairs, ends_before_it_asks, largest, second, third

contract(all_pairs, inputs={"x": ints(0, 5)}, ensures={"ok: is true": lambda result: result, "ok: not for 0": lambda x: x != 0})
contract(largest, inputs={"x": ints(0, 5)}, ensures={"ok: has both": lambda result: result == 4, "ok: not for 0": lambda x: x != 0})
contract(second, inputs={"x": ints(0, 5)}, ensures={"ok: is the first": lambda result: result == 6, "ok: not for 0": lambda x: x != 0})
contract(third, inputs={"x": ints(0, 5)}, ensures={"ok: is the second": lambda result, x: result == 6 // x, "ok: not for 0": lambda x: x != 0})
contract(ends_before_it_asks, inputs={"x": ints(0, 5)}, ensures={"ok: not for 0": lambda x: x != 0})
