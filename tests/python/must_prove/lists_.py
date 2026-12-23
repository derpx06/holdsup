import math


def total(prices):
    result = 0
    for p in prices:
        result += p
    return result


def largest(xs):
    best = None
    for x in xs:
        if best is None or x > best:
            best = x
    return best


def index_of(xs, wanted):
    for i, x in enumerate(xs):
        if x == wanted:
            return i
    return -1


def running_totals(xs):
    out = []
    so_far = 0
    for x in xs:
        so_far += x
        out.append(so_far)
    return out


def bubble_sort(xs):
    xs = list(xs)
    for end in range(len(xs) - 1, 0, -1):
        for i in range(end):
            if xs[i] > xs[i + 1]:
                xs[i], xs[i + 1] = xs[i + 1], xs[i]
    return xs


def without(xs, x):
    return [y for y in xs if y != x]


def last(xs):
    return xs[-1] if xs else None


def median(xs):
    ordered = sorted(xs)
    return ordered[len(ordered) // 2]


def has_duplicates(xs):
    for i in range(len(xs)):
        for j in range(i):
            if xs[i] == xs[j]:
                return True
    return False


def digits(n):
    count = 1
    while n >= 10:
        n //= 10
        count += 1
    return count


def find_even(xs):
    for x in xs:
        if x % 2 == 0:
            found = x
            break
    else:
        return None
    return found


def first_half(xs):
    return xs[: len(xs) // 2]


def largest_float(xs):
    best = -math.inf
    for x in xs:
        if x > best:
            best = x
    return best


def pairs_total(pairs):
    return sum(price * count for price, count in pairs)


def empty_grid(n):
    return [[0] * n for _ in range(n)]
