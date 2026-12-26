def pick(xs, ys, n):
    return xs if n > 2 else ys


def itself(xs):
    return xs


def in_order(xs):
    xs.sort()
    return xs
