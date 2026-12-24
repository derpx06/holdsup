from holdsup import contract, ints

from deep import deeply_nested, points, rank

contract(points, inputs={"place": ints(-5, 1000)}, ensures={"in-range": lambda result: 0 <= result <= 25, "the-last": lambda result, place: place != 199 or result == 18})
contract(deeply_nested, inputs={"x": ints(-5, 5)}, ensures={"counts": lambda result, x: result == 70 + abs(x)})
contract(rank, inputs={"code": ints(-5, 1000)}, ensures={"known": lambda result, code: (result >= 0) == (0 <= code < 200)})
