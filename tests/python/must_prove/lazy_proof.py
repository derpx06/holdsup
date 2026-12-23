from holdsup import contract, ints, lists

from lazy import any_deep, any_numbered, any_pair, breaks, ends_first, every_one, first_numbered, first_pair, not_all, returns_early

contract(any_pair, inputs={"x": ints()}, ensures={"is true": lambda result: result})
contract(any_numbered, inputs={"x": ints()}, ensures={"is true": lambda result: result})
contract(any_deep, inputs={"x": ints()}, ensures={"is true": lambda result: result})
contract(not_all, inputs={"x": ints()}, ensures={"is false": lambda result: not result})
contract(first_pair, inputs={"x": ints()}, ensures={"is the first": lambda result: result == (1, 6)})
contract(first_numbered, inputs={"x": ints()}, ensures={"is the first": lambda result: result == (5, 6)})
contract(returns_early, inputs={"x": ints()}, ensures={"is the first": lambda result: result == 6})
contract(breaks, inputs={"x": ints()}, ensures={"is the first": lambda result: result == 6})
contract(ends_first, inputs={"x": ints()}, ensures={"is the first": lambda result: result == [6]})
contract(every_one, inputs={"xs": lists(ints(1, 3), max=3)}, ensures={"has as many": lambda result, xs: len(result) == len(xs)})
