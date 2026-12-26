"""Built-in functions that need a loop, written in the Python that the translator reads.

They are translated like any other function, once for each combination of types. None of them can fail by itself: the caller
has already dealt with that, so that a failure is reported in the user's file.

`_same` is how a list compares its items: `is` or `==`. `_fmod` is C's `fmod`. `_floor` rounds a float down to a float.
"""

import math


def total(xs, start):
    out = start
    for x in xs:
        out = out + x
    return out


def product(xs, start):
    out = start
    for x in xs:
        out = out * x
    return out


def gcd(a, b):
    a = abs(a)
    b = abs(b)
    while b != 0:
        a, b = b, a % b
    return a


def isqrt(n):
    step = 1
    while step * step * 4 <= n:
        step = step * 2
    out = 0
    while step > 0:
        if (out + step) * (out + step) <= n:
            out = out + step
        step = step // 2
    return out


def smallest(xs):
    # The first item is not compared with anything, so one that has no order is fine if it is alone.
    best = xs[0]
    for i in range(1, len(xs)):
        if xs[i] < best:
            best = xs[i]
    return best


def largest(xs):
    best = xs[0]
    for i in range(1, len(xs)):
        if xs[i] > best:
            best = xs[i]
    return best


def smallest_by(xs, keys):
    best = xs[0]
    low = keys[0]
    for i in range(1, len(xs)):
        if keys[i] < low:
            best = xs[i]
            low = keys[i]
    return best


def largest_by(xs, keys):
    best = xs[0]
    high = keys[0]
    for i in range(1, len(xs)):
        if keys[i] > high:
            best = xs[i]
            high = keys[i]
    return best


def some(xs):
    for x in xs:
        if x:
            return True
    return False


def every(xs):
    for x in xs:
        if not x:
            return False
    return True


def contains(xs, v):
    for x in xs:
        if _same(x, v):
            return True
    return False


def count(xs, v):
    n = 0
    for x in xs:
        if _same(x, v):
            n += 1
    return n


def position(xs, v):
    for i, x in enumerate(xs):
        if _same(x, v):
            return i
    return None


def equal(a, b):
    if len(a) != len(b):
        return False
    for i in range(len(a)):
        if not _same(a[i], b[i]):
            return False
    return True


def widen(xs, empty):
    """`xs` as a list that could also hold what is in `empty`, which has no items."""
    out = []
    for x in xs:
        out.append(x)
    for x in empty:
        out.append(x)
    return out


def concat(a, b):
    out = []
    for x in a:
        out.append(x)
    for x in b:
        out.append(x)
    return out


def repeat(xs, n):
    out = []
    for _ in range(n):
        for x in xs:
            out.append(x)
    return out


def part(xs, low, high):
    n = len(xs)
    if low is None:
        low = 0
    elif low < 0:
        low = max(low + n, 0)
    if high is None:
        high = n
    elif high < 0:
        high = high + n
    out = []
    for i in range(low, min(high, n)):
        out.append(xs[i])
    return out


def stride(xs, low, high, step):
    # As in `PySlice_AdjustIndices` in CPython's sliceobject.c. `step` is not 0.
    n = len(xs)
    first = -1 if step < 0 else 0
    last = n - 1 if step < 0 else n
    if low is None:
        low = last if step < 0 else first
    elif low < 0:
        low = max(low + n, first)
    else:
        low = min(low, last)
    if high is None:
        high = first if step < 0 else last
    elif high < 0:
        high = max(high + n, first)
    else:
        high = min(high, last)
    out = []
    for i in range(low, high, step):
        out.append(xs[i])
    return out


def backwards(xs):
    n = len(xs)
    out = []
    for i in range(n):
        out.append(xs[n - 1 - i])
    return out


def nans(xs):
    return [x != x for x in xs]


def ordered(xs, reverse):
    # Every stable sort gives the same list. Python's is stable in both directions.
    out = []
    for x in xs:
        i = len(out)
        out.append(x)
        while i > 0 and (x > out[i - 1] if reverse else x < out[i - 1]):
            out[i] = out[i - 1]
            i -= 1
        out[i] = x
    return out


def ordered_by(xs, keys, reverse):
    # The same, with every item's key moving along with it.
    out = []
    sizes = []
    for j in range(len(xs)):
        k = keys[j]
        i = len(out)
        out.append(xs[j])
        sizes.append(k)
        while i > 0 and (k > sizes[i - 1] if reverse else k < sizes[i - 1]):
            out[i] = out[i - 1]
            sizes[i] = sizes[i - 1]
            i -= 1
        out[i] = xs[j]
        sizes[i] = k
    return out


def starts(xs):
    # The first item of every group that `itertools.groupby` makes. It compares each item with the first of its group.
    out = []
    for x in xs:
        if not out or not _same(out[-1], x):
            out.append(x)
    return out


# The next two make the same comparisons as `bisect` does, in C and in Python, so they agree on unsorted lists and NaN too.
def bisect_left(xs, x, low, high):
    while low < high:
        middle = (low + high) // 2
        if xs[middle] < x:
            low = middle + 1
        else:
            high = middle
    return low


def bisect_right(xs, x, low, high):
    while low < high:
        middle = (low + high) // 2
        if x < xs[middle]:
            high = middle
        else:
            low = middle + 1
    return low


def shifted_left(x, n):
    # `n` is from 0 to 64. Each step multiplies by a constant, which is easier to reason about than a power that is unknown.
    if n >= 64:
        return x * 18446744073709551616
    if n >= 32:
        x = x * 4294967296
        n = n - 32
    if n >= 16:
        x = x * 65536
        n = n - 16
    if n >= 8:
        x = x * 256
        n = n - 8
    if n >= 4:
        x = x * 16
        n = n - 4
    if n >= 2:
        x = x * 4
        n = n - 2
    if n >= 1:
        x = x * 2
    return x


def shifted_right(x, n):
    # The same. Rounding down twice is rounding down once by the product.
    if n >= 64:
        return x // 18446744073709551616
    if n >= 32:
        x = x // 4294967296
        n = n - 32
    if n >= 16:
        x = x // 65536
        n = n - 16
    if n >= 8:
        x = x // 256
        n = n - 8
    if n >= 4:
        x = x // 16
        n = n - 4
    if n >= 2:
        x = x // 4
        n = n - 2
    if n >= 1:
        x = x // 2
    return x


def bits_of_both(a, b):
    """`a & b` for numbers from 0 to 2**16 - 1."""
    out = 0
    unit = 1
    for _ in range(16):
        if a // unit % 2 == 1 and b // unit % 2 == 1:
            out += unit
        unit = unit * 2
    return out


def more_bits_of_both(a, b):
    """`a & b` for numbers from -(2**64) to 2**64 - 1. A negative one has endlessly many ones in front."""
    out = -18446744073709551616 if a < 0 and b < 0 else 0
    out += bits_of_both(a % 65536, b % 65536)
    out += bits_of_both(a // 65536 % 65536, b // 65536 % 65536) * 65536
    out += bits_of_both(a // 4294967296 % 65536, b // 4294967296 % 65536) * 4294967296
    out += bits_of_both(a // 281474976710656 % 65536, b // 281474976710656 % 65536) * 281474976710656
    return out


def bit_length(x):
    # For numbers below 2**64.
    if x < 0:
        x = -x
    n = 0
    if x >= 4294967296:
        x = x // 4294967296
        n = n + 32
    if x >= 65536:
        x = x // 65536
        n = n + 16
    if x >= 256:
        x = x // 256
        n = n + 8
    if x >= 16:
        x = x // 16
        n = n + 4
    if x >= 4:
        x = x // 4
        n = n + 2
    if x >= 2:
        x = x // 2
        n = n + 1
    return n + x


def half_even(x):
    size = abs(x)
    low = _floor(size)
    # Exact, because `size` has at least as many digits behind the point as the difference.
    rest = size - low
    n = int(low)
    if rest > 0.5 or (rest == 0.5 and n % 2 == 1):
        n += 1
    return n if x >= 0 else -n


# The next two follow `_float_div_mod` in CPython's floatobject.c step by step.
def float_mod(x, y):
    mod = _fmod(x, y)
    if mod:
        if (y < 0) != (mod < 0):
            mod += y
    else:
        mod = math.copysign(0.0, y)
    return mod


def float_floordiv(x, y):
    mod = _fmod(x, y)
    div = (x - mod) / y
    if mod:
        if (y < 0) != (mod < 0):
            div -= 1.0
    if div:
        down = _floor(div)
        if div - down > 0.5:
            down += 1.0
        return down
    return math.copysign(0.0, x / y)


def digits(n):
    left = -n if n < 0 else n
    out = []
    while left > 9:
        out.append(("0", "1", "2", "3", "4", "5", "6", "7", "8", "9")[left % 10])
        left = left // 10
    out.append(("0", "1", "2", "3", "4", "5", "6", "7", "8", "9")[left])
    if n < 0:
        out.append("-")
    out.reverse()
    return out
