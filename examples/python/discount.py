def apply_discount(price: int, off: int) -> int:
    return price - off


def apply_discount_fixed(price: int, off: int) -> int:
    return max(0, price - off)


async def fetch_discount(price: int) -> int:
    return price
