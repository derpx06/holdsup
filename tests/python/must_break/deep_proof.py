from holdsup import contract, ints

from deep import points, rank

contract(points, inputs={"place": ints(-5, 1000)}, ensures={"in-range": lambda result: 0 <= result <= 25})
contract(rank, inputs={"code": ints(-5, 1000)}, ensures={"known": lambda result, code: (result >= 0) == (0 <= code < 199)})
