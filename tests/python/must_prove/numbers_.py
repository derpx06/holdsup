import math

CENTS = 100
RATE_LIMIT = 60 * 60


def split_bill(total, people):
    """Whole cents for everyone, and what is left over."""
    share, rest = divmod(total, people)
    return share, rest


def halfway(low, high):
    return (low + high) // 2


def sign(x):
    return (x > 0) - (x < 0)


def average(a: int, b: int) -> float:
    return (a + b) / 2


def percent(part, whole):
    if whole == 0:
        return 0.0
    return part / whole * 100


def safe_divide(a, b):
    return a / b if b else math.inf


def clamp(x, low, high):
    return max(low, min(x, high))


def wrap_angle(degrees):
    return degrees % 360


def to_cents(euros):
    return round(euros * CENTS)


def remainder(a, b):
    return a % b


def window(now):
    return now - now % RATE_LIMIT


def is_leap(year):
    return year % 4 == 0 and (year % 100 != 0 or year % 400 == 0)


def fee(amount, member=False, *, waived=False):
    if waived or member and amount > 100:
        return 0
    return max(1, amount * 3 // 100)


def larger_than_any_float(n):
    # Comparing is exact, also where the nearest float is another number.
    return n + 1 > float(2**53) if n >= 2**53 else False


def add_up(a, b, c):
    total = a
    total += b
    total += c
    return total


def low_bits(x):
    return x & 255


def times_eight(x):
    return x << 3 == x * 8 and x >> 3 == x // 8


def cube(x):
    return x**3


def truth_is_a_number(flag):
    return flag + 1


def whole_part(x):
    return math.floor(x), math.ceil(x)


def root(x):
    return math.sqrt(x) if x > 0 else 0.0
