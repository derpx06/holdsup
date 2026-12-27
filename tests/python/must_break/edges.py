"""Where Python fails, or doesn't, at the edge of what it takes: a list of one item, a size of more than 64 bits, a place behind the end."""


def highest(scores):
    if not scores:
        return 0
    return max(scores)


def lowest(scores, other):
    return min(scores, default=other)


def last_name(names):
    return max(names)


def first_of_part(scores):
    return min(scores[:1], default=0)


def only_one(score):
    return max((score,))


def picked(scores):
    return max(s for s in scores)


def of_pairs(a, b):
    return max([(a, b)])[0]


def not_a_number(x):
    return min([x])


def filled(n):
    return "ab".zfill(-(2**63) - n)


def on_the_left(text, n):
    return text.ljust(-(2**63) - n)


def on_the_right(text, n):
    return text.rjust(-(2**63) - n, "-")


def in_the_middle(text, n):
    return text.center(-(2**63) - n)


def parted(text, n):
    return text.split(",", 2**63 - 1 + n)


def all_parts(text, n):
    return text.split(sep=",", maxsplit=-(2**63) - n)


def far_away(text, n):
    return text.find([None, "a"][n], 9)


def at_the_end(text, n):
    return text.rindex([None, ""][n], 1)


def many(text, n):
    return text.count([7, "a"][n], 9)


def begins(text, n):
    return text.startswith([None, "a"][n], 9)


def ends(text, n):
    return text.endswith(("a", [None, "b"][n]), 9)


def open_format(n):
    return "{".format(n) if n == 1 else "x"


def closed_format(n):
    return "a}".format(n) if n == 1 else "x"


def unknown_conversion(n):
    return "{!z}".format(n) if n == 1 else "x"
