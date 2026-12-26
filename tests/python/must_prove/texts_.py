"""Texts of any kind, up to a length."""


def size(text):
    return len(text)


def ends(text):
    return text[:1] + text[-1:]


def middle(text, low, high):
    return text[low:high]


def every_second(text):
    return text[1::2]


def turned(text):
    return text[::-1]


def tidy(text):
    return text.strip()


def slug(title):
    return title.strip().lower().replace(" ", "-")


def shorter(text, limit):
    return text if len(text) <= limit else text[: limit - 1] + "…"


def hidden(card):
    return "*" * (len(card) - 4) + card[-4:]


def code(n):
    return f"{n:05d}/{n:x}"


def in_columns(name, n):
    return f"{name:<8}|{n:+,}|{n:>6}"


def centred(text, width):
    return text.center(width, "·")


def same_centre(text):
    return f"{text:^4}"


def amount(text):
    return int(text) if text.isdigit() else -1


def loose_number(text):
    return int(text)


def written_number(n):
    return int(str(n))


def key_of(line):
    key, sign, value = line.partition("=")
    return key + sign + value, key


def last_part(path):
    return path.rsplit("/", 1)[-1]


def words(line):
    return line.split()


def fields(line):
    return line.split(",")


def head_and_rest(line):
    head, *rest = line.split(",")
    return len(rest), head


def listed(names):
    return ", ".join(names)


def only_letters(text):
    return "".join(c for c in text if "a" <= c <= "z")


def shifted(text):
    return "".join(chr(ord(c) + 1) for c in text)


def place(text, what):
    return text.find(what)


def behind(text, start):
    return text.find("", start)


def is_link(url):
    return url.startswith(("http:", "https:"))


def level(name):
    return {"low": 1, "high": 2}.get(name, 0)


def first_in_order(a, b):
    return min(a, b)


def in_order(names):
    return sorted(names)


def many(text):
    return text.count("aa")


def loud(text):
    return text.upper()


def halves(text):
    return len(text), text == "\ud83d\ude00", ord(text[0])


def template(name, n):
    return "{1}: {0!s:>3} {n:02}".format(n, name, n=n)


def either(text):
    return text or None


def with_tail(names):
    out = ""
    for name in names:
        out += name[:1]
    return out


def dashes(n):
    out = ""
    for _ in range(n):
        out += "-"
    return out


def one_of_two(s):
    return s.startswith(("a", "b"))


def sorts_by_text(xs):
    return sorted(xs, key=lambda x: "a" if x > 2 else "b")


def makes_text(x):
    return f"{x}"


def joins_text(kind):
    return kind + "!"


def text_of_a_number(x):
    return str(x) == "5"


def loops_over_text(kind):
    n = 0
    for _ in kind:
        n += 1
    return n


def unpacks_star(xs):
    first, *rest = xs
    return first
