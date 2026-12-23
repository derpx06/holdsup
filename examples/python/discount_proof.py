from holdsup import contract, ints

from discount import apply_discount, apply_discount_fixed, fetch_discount

contract(
    apply_discount,
    inputs={"price": ints(0, 1_000_000), "off": ints(0, 1_000_000)},
    ensures={
        "never negative": lambda result: result >= 0,
        "never above the price": lambda result, price: result <= price,
    },
)

contract(
    apply_discount_fixed,
    inputs={"price": ints(0, 1_000_000), "off": ints(0, 1_000_000)},
    ensures={
        "never negative": lambda result: result >= 0,
        "never above the price": lambda result, price: result <= price,
    },
)

# Python runs this, but holdsup can't read async code. It says so, and proves nothing.
contract(
    fetch_discount,
    inputs={"price": ints(0, 1_000_000)},
    ensures={"is there": lambda result: result is not None},
)

# The two rules in `requires` can't both hold, so this contract checks nothing.
contract(
    apply_discount_fixed,
    inputs={"price": ints(0, 100), "off": ints(0, 100)},
    requires={
        "price is above off": lambda price, off: price > off,
        "off is above price": lambda price, off: off > price,
    },
    ensures={"never negative": lambda result: result >= 0},
)
