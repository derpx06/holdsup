"""`:=`, `pow`, and the digits of a number, where they fail."""


def halves(n):
    k = 0
    while (n := n // 2) >= 0:
        k += 1
        if k > 5:
            break
    return n


def remainder(x, m):
    return pow(x, 2, m)


def digit_sum(n):
    return sum(int(d) for d in str(n))


def one_digit(n):
    return len(str(n))
