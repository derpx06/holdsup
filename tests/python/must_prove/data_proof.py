from holdsup import contract, ints, one_of, optional, record, tuples

from data import Account, Line, Point, default_to, is_vowel, level, line_total, lookup, move, shipping, swap, withdraw

contract(
    line_total,
    inputs={"line": record(Line, price=ints(0, 1000), count=ints(0, 99), discount=optional(ints(0, 500)))},
    ensures={
        "is never negative": lambda result: result >= 0,
        "a discount never adds": lambda result, line: result <= line.price * line.count,
        "no discount changes nothing": lambda result, line: line.discount is not None or result == line_total(Line(line.price, line.count)),
    },
)

contract(
    move,
    inputs={"p": record(Point, x=ints(), y=ints()), "dx": ints()},
    ensures={
        "y stays": lambda result, p: result.y == p.y,
        "moving nowhere gives an equal point": lambda result, p, dx: dx != 0 or result == p,
    },
)

contract(
    withdraw,
    inputs={"account": record(Account, balance=ints(0), limit=ints(0, 500)), "amount": ints(1)},
    may_raise=lambda account, amount: amount > account["balance"] + account["limit"],
    ensures={
        "stays within the limit": lambda result: result["balance"] >= -result["limit"],
        "the limit stays": lambda result, account: result["limit"] == account["limit"],
    },
)

contract(
    default_to,
    inputs={"x": optional(ints(0, 9)), "fallback": ints(10, 20)},
    ensures={
        "is never None": lambda result: result is not None,
        "keeps what is there, also 0": lambda result, x: x is None or result == x,
    },
)

contract(
    level,
    inputs={"kind": one_of("low", "none", "normal", "high")},
    ensures={
        "is a level": lambda result: 0 <= result <= 2,
        "high is the highest": lambda result, kind: (result == 2) == (kind == "high"),
    },
)

contract(
    swap,
    inputs={"pair": tuples(ints(), one_of("a", "b"))},
    ensures={"twice changes nothing": lambda result, pair: swap(result) == pair},
)

contract(
    shipping,
    inputs={"kind": one_of("express", "normal", "pickup"), "weight": ints(0, 100)},
    ensures={"only a pickup is free": lambda result, kind: (result == 0) == (kind == "pickup")},
)

contract(
    is_vowel,
    inputs={"letter": one_of("a", "b", "e")},
    ensures={"b is not a vowel": lambda result, letter: result == (letter != "b")},
)

contract(
    lookup,
    inputs={"row": record(dict, a=ints(0, 5), b=ints(10, 15)), "name": one_of("a", "b", "c")},
    may_raise=lambda name: name == "c",
    ensures={"b is the larger one": lambda result, name: (result >= 10) == (name == "b")},
)
