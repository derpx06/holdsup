from __future__ import annotations

from dataclasses import dataclass

# Everything is in cents.
FREE_SHIPPING_FROM = 50_00
SHIPPING = 4_95


@dataclass(frozen=True)
class Item:
    price: int
    count: int


class OutOfStock(Exception):
    pass


def subtotal(items: list[Item]) -> int:
    return sum(item.price * item.count for item in items)


def discount(amount: int, coupon: str | None) -> int:
    match coupon:
        case "TEN_PERCENT":
            return amount // 10
        case "FIVE_EURO":
            return 5_00
        case _:
            return 0


def checkout(items: list[Item], coupon: str | None = None) -> int:
    """What the customer pays, with shipping."""
    amount = subtotal(items)
    amount -= discount(amount, coupon)
    if amount < FREE_SHIPPING_FROM:
        amount += SHIPPING
    return amount


def checkout_fixed(items: list[Item], coupon: str | None = None) -> int:
    full = subtotal(items)
    amount = max(0, full - discount(full, coupon))
    if full < FREE_SHIPPING_FROM:
        amount += SHIPPING
    return amount


def split_payment(total: int, people: int) -> list[int]:
    """Shares that differ by one cent at most, and that add up to the total."""
    share, left = divmod(total, people)
    return [share + 1 if i < left else share for i in range(people)]


def reserve(stock: dict[str, int], wanted: int) -> dict[str, int]:
    free = stock["on_hand"] - stock["reserved"]
    if wanted > free:
        raise OutOfStock(f"{wanted} wanted, {free} left")
    return {"on_hand": stock["on_hand"], "reserved": stock["reserved"] + wanted}
