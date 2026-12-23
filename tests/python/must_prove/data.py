from dataclasses import dataclass
from typing import Optional, TypedDict

VOWELS = ("a", "e")


@dataclass(frozen=True)
class Line:
    """One line of an order."""

    price: int
    count: int = 1
    discount: Optional[int] = None


@dataclass
class Point:
    x: int
    y: int


class Account(TypedDict):
    balance: int
    limit: int


class Declined(Exception):
    """Not enough money."""


def line_total(line: Line) -> int:
    total = line.price * line.count
    if line.discount is not None:
        total = max(0, total - line.discount)
    return total


def move(p: Point, dx: int) -> Point:
    return Point(p.x + dx, y=p.y)


def withdraw(account: Account, amount: int) -> Account:
    if amount > account["balance"] + account["limit"]:
        raise Declined(f"can't take {amount}")
    return {"limit": account["limit"], "balance": account["balance"] - amount}


def default_to(x, fallback):
    return fallback if x is None else x


def level(kind):
    match kind:
        case "low" | "none":
            return 0
        case "high":
            return 2
        case _:
            return 1


def swap(pair):
    a, b = pair
    a, b = b, a
    return a, b


def shipping(kind, weight):
    if kind == "express":
        cost = 20
    elif kind == "normal":
        cost = 5 + weight
    else:
        cost = 0
    assert cost >= 0, "never happens"
    return cost


def is_vowel(letter):
    return letter in VOWELS


def lookup(row, name):
    return row[name]
