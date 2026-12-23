from holdsup import contract, ints

from lazy import groups, kept, kept_and_never_used, kept_deep, longer_deep, longer_first, part, part_in_a_loop, part_of_a_part

contract(kept, inputs={"x": ints(0, 5)}, ensures={"is itself": lambda result: result == result}, may_raise=lambda: True)
contract(kept_deep, inputs={"x": ints(0, 5)}, ensures={"is itself": lambda result: result == result}, may_raise=lambda: True)
contract(kept_and_never_used, inputs={"x": ints(0, 5)}, ensures={"is itself": lambda result: result == result}, may_raise=lambda: True)
contract(part, inputs={"x": ints(0, 5)}, ensures={"is itself": lambda result: result == result}, may_raise=lambda: True)
contract(part_of_a_part, inputs={"x": ints(0, 5)}, ensures={"is itself": lambda result: result == result}, may_raise=lambda: True)
contract(part_in_a_loop, inputs={"x": ints(0, 5)}, ensures={"is itself": lambda result: result == result}, may_raise=lambda: True)
contract(groups, inputs={"x": ints(0, 5)}, ensures={"is itself": lambda result: result == result}, may_raise=lambda: True)
contract(longer_first, inputs={"x": ints(0, 5)}, ensures={"is itself": lambda result: result == result}, may_raise=lambda: True)
contract(longer_deep, inputs={"x": ints(0, 5)}, ensures={"is itself": lambda result: result == result}, may_raise=lambda: True)
