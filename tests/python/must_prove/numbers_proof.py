from holdsup import bools, contract, floats, ints

from numbers_ import (
    add_up,
    average,
    clamp,
    cube,
    fee,
    halfway,
    is_leap,
    larger_than_any_float,
    low_bits,
    percent,
    remainder,
    root,
    safe_divide,
    sign,
    split_bill,
    times_eight,
    to_cents,
    truth_is_a_number,
    whole_part,
    window,
    wrap_angle,
)

contract(
    split_bill,
    inputs={"total": ints(0), "people": ints(1, 50)},
    ensures={
        "nothing is lost": lambda result, total, people: result[0] * people + result[1] == total,
        "less than one cent each is left": lambda result, people: 0 <= result[1] < people,
    },
)

contract(
    halfway,
    inputs={"low": ints(), "high": ints()},
    requires={"low comes first": lambda low, high: low < high},
    ensures={"is between them": lambda result, low, high: low <= result < high},
)

contract(
    sign,
    inputs={"x": ints()},
    ensures={
        "is -1, 0 or 1": lambda result: result in (-1, 0, 1),
        "has the sign of x": lambda result, x: (result < 0) == (x < 0) and (result == 0) == (x == 0),
        "is an integer": lambda result: isinstance(result, int) and not isinstance(result, bool),
    },
)

contract(
    average,
    inputs={"a": ints(0, 1000), "b": ints(0, 1000)},
    ensures={
        "is between them": lambda result, a, b: min(a, b) <= result <= max(a, b),
        "is a float": lambda result: isinstance(result, float),
    },
)

contract(
    percent,
    inputs={"part": ints(0, 1000), "whole": ints(0, 1000)},
    requires={"it is a part": lambda part, whole: part <= whole},
    ensures={"is a percentage": lambda result: 0 <= result <= 100},
)

contract(
    safe_divide,
    inputs={"a": ints(-1000, 1000), "b": ints(-1000, 1000)},
    ensures={"dividing by zero is infinite": lambda result, b: b != 0 or result > 10**300},
)

contract(
    clamp,
    inputs={"x": floats(), "low": ints(0, 10), "high": ints(20, 30)},
    requires={"x is a number": lambda x: x == x},
    ensures={"is in the range": lambda result, low, high: low <= result <= high},
)

contract(
    wrap_angle,
    inputs={"degrees": ints()},
    ensures={"is an angle, also for negative input": lambda result: 0 <= result < 360},
)

contract(
    to_cents,
    inputs={"euros": floats(0, 1000)},
    ensures={
        "is a whole number": lambda result: isinstance(result, int),
        "is at most 100000": lambda result: 0 <= result <= 100_000,
    },
)

contract(
    remainder,
    inputs={"a": ints(), "b": ints(-10, 10)},
    may_raise=lambda b: b == 0,
    ensures={"has the sign of b": lambda result, b: result == 0 or (result < 0) == (b < 0)},
)

contract(
    window,
    inputs={"now": ints(0)},
    ensures={
        "starts on the hour": lambda result: result % 3600 == 0,
        "is less than an hour ago": lambda result, now: now - 3600 < result <= now,
    },
)

contract(
    is_leap,
    inputs={"year": ints(1583, 4000)},
    ensures={"every fourth year at most": lambda result, year: not result or year % 4 == 0},
)

contract(
    fee,
    inputs={"amount": ints(0), "member": bools(), "waived": bools()},
    ensures={
        "is never negative": lambda result: result >= 0,
        "is nothing when waived": lambda result, waived: not waived or result == 0,
        "is at least 1 for others": lambda result, member, waived: member or waived or result >= 1,
    },
)

# The parameters that are left out have their defaults.
contract(
    fee,
    inputs={"amount": ints(0)},
    ensures={"is at least 1": lambda result: result >= 1},
)

contract(
    larger_than_any_float,
    inputs={"n": ints(2**53)},
    ensures={"adding one is noticed": lambda result: result},
)

contract(
    add_up,
    inputs={"a": ints(), "b": ints(), "c": ints()},
    ensures={"the order does not matter for integers": lambda result, a, b, c: result == c + a + b},
)

contract(low_bits, inputs={"x": ints()}, ensures={"fits a byte": lambda result: 0 <= result <= 255})

contract(times_eight, inputs={"x": ints()}, ensures={"shifting is multiplying": lambda result: result})

contract(cube, inputs={"x": ints(-100, 100)}, ensures={"keeps the sign": lambda result, x: (result < 0) == (x < 0)})

contract(truth_is_a_number, inputs={"flag": bools()}, ensures={"is 1 or 2": lambda result, flag: result == (2 if flag else 1)})

contract(
    whole_part,
    inputs={"x": floats(-1000, 1000)},
    ensures={"x is between them": lambda result, x: result[0] <= x <= result[1] and result[1] - result[0] <= 1},
)

contract(root, inputs={"x": floats()}, ensures={"is never negative": lambda result: result >= 0})
