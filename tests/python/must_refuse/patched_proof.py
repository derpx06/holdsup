from holdsup import contract, ints

from patched import adds_default, adds_step, compares_points, reads_patched_module, shares_a_list

contract(adds_default, inputs={"x": ints(0, 10**9)}, ensures={"adds 1": lambda result, x: result == x + 1})
contract(compares_points, inputs={"x": ints(0, 10**9)}, ensures={"is equal": lambda result: result})
contract(shares_a_list, inputs={"n": ints()}, ensures={"has one item": lambda result: result})
contract(adds_step, inputs={"x": ints(0, 10**9)}, ensures={"adds 1": lambda result, x: result == x + 1})
contract(reads_patched_module, inputs={"x": ints(0, 10**9)}, ensures={"is below tau": lambda result, x: result == (x < 6.28)})
