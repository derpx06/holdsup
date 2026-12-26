"""What holdsup can't say about texts, because it would depend on the version of Python, or isn't translated."""

import re


class Name(str):
    def __len__(self):
        return 0


def loud(text):
    return text.upper()


def folded(text):
    return text.casefold()


def is_number(text):
    return text.isdigit()


def is_word(text):
    return text.isalnum()


def number(text):
    return int(text)


def hexadecimal(text):
    return int(text, 16)


def real(text):
    return float(text)


def price(x):
    return f"{x:.2f}"


def written(x):
    return str(x)


def quoted(text):
    return repr(text)


def in_width(text, width):
    return f"{text:>{width}}"


def old_way(n):
    return "%05d" % n


def matches(text):
    return re.fullmatch("[a-z]+", text) is not None


def letters(text):
    return len(set(text))


def lines(text):
    return text.splitlines()


def between(text):
    return text.replace("", "-")


def from_the_end(line):
    return line.rsplit(",", 2)


def own_kind(text):
    return len(Name(text))


def bytes_of(text):
    return len(text.encode())


def list_as_text(xs):
    return f"{xs}"


def signs(text, which):
    return text.strip(which)


def other_digits(x):
    # 2 since Python 3.14, and an error before that.
    return int("\U0001e5f3" if x > 5 else "1")


def other_decimal(x):
    return float("\u0663.5") + x
