"""Programs that an earlier version of the translator got wrong."""


def refuse_negative(x):
    if x < 0:
        raise ValueError("negative")


def keeps_the_error(x):
    status = 0
    if x < 10:
        status = refuse_negative(x)
    return status is None


def repeats(n):
    return [1] * n if n < 1 else []


BY = {(0, 0): "a", (1, 0): "b"}


def a_list_or_a_number(n, m):
    r = 4 if n % 100003 == 518 and m % 10007 == 1234 else [1]
    if n % 7 == 6:
        return 0 if (r, 0) in BY else 1
    return 3


def only_a_number(n, how):
    r = [1] if n == 3 else (n, [2]) if n == 2 else n
    if n in (2, 3):
        return "a"
    return ((r, 0) in BY, BY.get((r, 0), "none"), BY[r, 0] if n in (0, 1) else None)[how]
