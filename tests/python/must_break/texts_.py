"""What one could think that Python's texts do, and they don't."""


def itself(text):
    return text


def tidy(text):
    return text.strip()


def number(text):
    return int(text)


def digits(text):
    return text.isdigit()


def short(text, limit):
    return text[:limit] + "..."


def middle(text, start):
    return text[start:]


def last(text):
    return text[-1]


def parts(line):
    return line.split(",")


def words(line):
    return line.split(" ")


def second(line):
    return line.split("=")[1]


def without_prefix(text):
    return text.lstrip("ab")


def tags(text):
    return text.replace("<b>", "")


def padded(n):
    return f"{n:03d}"


def filled(text):
    return text.zfill(4)


def named(name):
    return f"Hello, {name}!"


def together(a, b):
    return a + "/" + b


def smaller(a, b):
    return a < b


def fits(names):
    return len(", ".join(names))


def titled(text):
    return text.title()


def looked_up(name):
    return {"low": 1, "high": 2}[name]


def found(text):
    return text.index("@")


def starts(text):
    return text.startswith("a", 1)


def one_character(text):
    return ord(text)


def next_one(n):
    return chr(n)
