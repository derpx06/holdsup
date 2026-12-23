from holdsup import contract, ints, lists, one_of, optional, record

from shop import SHIPPING, Item, checkout, checkout_fixed, reserve, split_payment, subtotal

ITEMS = lists(record(Item, price=ints(0, 1000_00), count=ints(1, 20)), max=4)
COUPON = optional(one_of("TEN_PERCENT", "FIVE_EURO"))

# Breaks: a coupon of five euro on an empty order gives money back.
contract(
    checkout,
    inputs={"items": ITEMS, "coupon": COUPON},
    ensures={
        "is never negative": lambda result: result >= 0,
        "a coupon never makes it dearer": lambda result, items: result <= checkout(items),
        "at most the shipping is added": lambda result, items: result <= subtotal(items) + SHIPPING,
    },
)

contract(
    checkout_fixed,
    inputs={"items": ITEMS, "coupon": COUPON},
    ensures={
        "is never negative": lambda result: result >= 0,
        "a coupon never makes it dearer": lambda result, items: result <= checkout_fixed(items),
        "at most the shipping is added": lambda result, items: result <= subtotal(items) + SHIPPING,
    },
)

contract(
    split_payment,
    inputs={"total": ints(0), "people": ints(1, 8)},
    ensures={
        "nothing is lost": lambda result, total: sum(result) == total,
        "everyone pays": lambda result, people: len(result) == people,
        "the difference is one cent at most": lambda result: max(result) - min(result) <= 1,
    },
)

contract(
    reserve,
    inputs={"stock": record(dict, on_hand=ints(0), reserved=ints(0)), "wanted": ints(1)},
    requires={"no more is reserved than there is": lambda stock: stock["reserved"] <= stock["on_hand"]},
    may_raise=lambda stock, wanted: stock["reserved"] + wanted > stock["on_hand"],
    ensures={"no more is reserved than there is": lambda result: result["reserved"] <= result["on_hand"]},
)
