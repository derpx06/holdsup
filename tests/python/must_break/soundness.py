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
