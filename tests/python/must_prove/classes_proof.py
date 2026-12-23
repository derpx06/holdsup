from holdsup import contract, ints

from classes import constants, pairs, slots, spots

contract(pairs, inputs={"x": ints()}, ensures={"adds 6": lambda result, x: result == x + 6})
contract(spots, inputs={"x": ints()}, ensures={"adds 2": lambda result, x: result == x + 2})
contract(slots, inputs={"x": ints(0, 100)}, ensures={"adds 5.5": lambda result, x: result == x + 5.5})
contract(constants, inputs={"x": ints()}, ensures={"is true": lambda result: result}, may_raise=lambda x: x < 0)
