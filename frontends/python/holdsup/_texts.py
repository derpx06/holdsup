"""The functions that texts need, written in VIR, as in frontends/typescript/src/texts.js and frontends/go/cmd/holdsup-go/texts.go.

A text is a list of its code points, so its length and every place in it are what Python says, also for half a character. These
functions compare, copy and count numbers, and never fail. What only holds for ASCII is only called for ASCII.

A text that gets longer than `TEXT_SIZE` meets the capacity limit of `push`, so it is never cut off. Each round of a loop does 8
characters, so that 16 rounds are enough for all of them.
"""

from ._types import CAPACITY, TEXT_SIZE, vir

# Whole numbers with more digits than this are not written out.
DIGITS = 16
TEXT = vir((("str", None),))
TEXTS = vir((("list", (("str", None),)),))

YES, NO = {"bool": True}, {"bool": False}
# What `str.isspace` says yes to, which is what `strip` and `split` leave out. It is the same in Python 3.10 to 3.15.
SPACE = ((9, 13), (28, 32), (133, 133), (160, 160), (5760, 5760), (8192, 8202), (8232, 8233), (8239, 8239), (8287, 8287), (12288, 12288))
# `int` leaves out fewer.
SPACE_AROUND_NUMBERS = ((9, 13), (32, 32))
DIGIT, UPPER, LOWER = ((48, 57),), ((65, 90),), ((97, 122),)
# The tests of a whole text that need a character, and hold if they do for every one of them. For ASCII, but `SPACE` is for all texts.
EVERY = {"isdigit": DIGIT, "isdecimal": DIGIT, "isnumeric": DIGIT, "isalpha": UPPER + LOWER, "isalnum": DIGIT + UPPER + LOWER, "isspace": SPACE}


def op(name, *args):
    return {"op": name, "args": list(args)}


def number(i):
    return {"int": str(i)}


def written(s):
    """A text that is known."""
    return {"array": [number(ord(c)) for c in s], "elem": "int", "max": TEXT_SIZE}


def all_of(es, how="and"):
    """`a and b and ...` as a tree, because the core only reads JSON up to some depth."""
    if len(es) < 2:
        return es[0] if es else YES if how == "and" else NO
    return {how: [all_of(es[: len(es) // 2], how), all_of(es[len(es) // 2 :], how)]}


add = lambda a, b: op("int.add", a, b)
sub = lambda a, b: op("int.sub", a, b)
lt = lambda a, b: op("int.lt", a, b)
le = lambda a, b: op("int.le", a, b)
eq = lambda a, b: op("int.eq", a, b)
no = lambda e: op("bool.not", e)
cond = lambda c, a, b: {"cond": [c, a, b]}
size = lambda xs: {"len": xs}
at = lambda xs, i: {"index": i, "of": xs}
when = lambda test, *do: {"if": test, "then": list(do), "else": []}
let = lambda name, t, value: {"let": name, "type": t, "value": value}
put = lambda name, value: {"set": name, "value": value}
push = lambda name, value: {"push": name, "value": value}
answer = lambda e: {"return": e}
xs, ys, new, n, i, out, low, high = ({"var": x} for x in ("xs", "ys", "new", "n", "i", "out", "low", "high"))
ZERO, ONE = number(0), number(1)


def one_of(c, ranges):
    return all_of([eq(c, number(a)) if a == b else {"and": [le(number(a), c), le(c, number(b))]} for a, b in ranges], "or")


def exactly(s):
    return tuple((ord(c), ord(c)) for c in sorted(set(s)))


def here(s, i):
    """The known text `s` stands in `xs` from `i` on."""
    return {"and": [{"and": [le(ZERO, i), le(add(i, number(len(s))), size(xs))]}, all_of([eq(at(xs, add(i, number(k))), number(ord(c))) for k, c in enumerate(s)])]}


def each(end, do):
    """`for i in range(end): do(i)`. `end` must not change."""
    places = [add(i, number(k)) if k else i for k in range(8)]
    return [let("i", "int", ZERO), {"while": lt(i, end), "body": [when(lt(p, end), *do(p)) for p in places], "step": [put("i", add(i, number(8)))]}]


def walk(*do):
    """A loop over `xs`, where `do` moves `i` on itself."""
    return [let("i", "int", ZERO), {"while": lt(i, size(xs)), "body": [when(lt(i, size(xs)), *do) for _ in range(8)], "step": []}]


def within(n, most):
    """`n`, which is from 0 to `most`. Written like this, the core knows that too."""
    f = lambda e: op("int.to_f64", e)
    return op("f64.to_int", op("f64.js_max", {"f64": "0x0000000000000000"}, op("f64.js_min", f(n), f(most))))


def function(what, by, call):
    """The parameters, the result and the code of one of these. `by` is what it is made for, and `call` gives a call of another one."""
    text = lambda name: [name, TEXT]
    start = let("out", TEXT, written(""))
    copy = lambda of: each(size(of), lambda i: [push("out", at(of, i))])
    changed = lambda do: ([text("xs")], TEXT, [let("out", TEXT, xs), *each(size(xs), do), answer(out)])
    replace = lambda i, value: {"set_index": "out", "index": i, "value": value}
    if what == "digits":
        # A whole number in the base `by`. The code around it only asks for numbers that fit.
        m = {"var": "m"}
        letter = lambda d: add(number(48), d) if by <= 10 else cond(lt(d, number(10)), add(number(48), d), add(number(87), d))

        def write(count, *sign):
            items = [op("int.floordiv", m, number(by ** (count - 1 - k))) if k < count - 1 else m for k in range(count)]
            return answer({"array": [*sign, *(letter(op("int.floormod", d, number(by)) if k else d) for k, d in enumerate(items))], "elem": "int", "max": TEXT_SIZE})

        code = [let("m", "int", cond(lt(n, ZERO), op("int.neg", n), n))]
        for count in range(1, DIGITS + 1):
            code.append(when(lt(m, number(by**count)), {"if": lt(n, ZERO), "then": [write(count, number(45))], "else": [write(count)]}))
        return [["n", "int"]], TEXT, [*code, answer(written(""))]
    if what == "number":
        # `int(xs)` for ASCII, or nothing. 0 is before the number, 1 behind its sign, 2 behind a digit, 3 behind a `_`, and 4 behind it.
        state, total, minus = {"var": "state"}, {"var": "total"}, {"var": "minus"}
        nothing = answer({"none": "int"})

        def step(p):
            c = at(xs, p)
            digit = [when(eq(state, number(4)), nothing), put("total", add(op("int.mul", total, number(10)), sub(c, number(48)))), put("state", number(2))]
            space = [when(one_of(state, ((1, 1), (3, 3))), nothing), when(eq(state, number(2)), put("state", number(4)))]
            sign = [when(no(eq(state, ZERO)), nothing), put("minus", eq(c, number(45))), put("state", ONE)]
            line = [when(no(eq(state, number(2))), nothing), put("state", number(3))]
            other = {"if": one_of(c, exactly("+-")), "then": sign, "else": [{"if": eq(c, number(95)), "then": line, "else": [nothing]}]}
            return [{"if": one_of(c, DIGIT), "then": digit, "else": [{"if": one_of(c, SPACE_AROUND_NUMBERS), "then": space, "else": [other]}]}]

        done = [when(no(one_of(state, ((2, 2), (4, 4)))), nothing), answer({"some": cond(minus, op("int.neg", total), total)})]
        return [text("xs")], {"option": "int"}, [let("state", "int", ZERO), let("total", "int", ZERO), let("minus", "bool", NO), *each(size(xs), step), *done]
    if what == "concat":
        return [text("xs"), text("ys")], TEXT, [let("out", TEXT, xs), *copy(ys), answer(out)]
    if what == "append":
        # `xs + by`
        return [text("xs")], TEXT, [let("out", TEXT, xs), *(push("out", number(ord(c))) for c in by), answer(out)]
    if what == "part":
        # `n` characters, each `by` places behind the one before, from `low` on. All of them are there.
        return [text("xs"), ["low", "int"], ["n", "int"]], TEXT, [start, *each(within(n, size(xs)), lambda i: [push("out", at(xs, add(low, i if by == 1 else op("int.mul", number(by), i))))]), answer(out)]
    if what == "filler":
        # `n` characters: `ys` as often as it fits, and the start of it. Or only the character `by`.
        if by:
            return [["n", "int"]], TEXT, [start, *each(n, lambda i: [push("out", number(ord(by)))]), answer(out)]
        return [text("ys"), ["n", "int"]], TEXT, [start, when(eq(size(ys), ZERO), answer(out)), *each(n, lambda i: [push("out", at(ys, op("int.floormod", i, size(ys))))]), answer(out)]
    if what == "stands":
        # `ys` stands in `xs` from `n` on.
        code = each(size(ys), lambda i: [when(no(eq(at(xs, add(n, i)), at(ys, i))), answer(NO))])
        return [text("xs"), text("ys"), ["n", "int"]], "bool", [when(no({"and": [le(ZERO, n), le(add(n, size(ys)), size(xs))]}), answer(NO)), *code, answer(YES)]
    if what == "is":
        return [text("xs")], "bool", [answer({"and": [eq(size(xs), number(len(by))), here(by, ZERO)]})]
    if what == "starts":
        return [text("xs")], "bool", [answer(here(by, ZERO))]
    if what == "ends":
        return [text("xs")], "bool", [answer(here(by, sub(size(xs), number(len(by)))))]
    if what in ("find", "last"):
        # The first or the last place of `by`, or of `ys` if that is `None`, or -1. An empty text also stands at the end.
        found = lambda p: call("stands", None, xs, ys, p) if by is None else here(by, p)
        end = sub(add(size(xs), ONE), size(ys) if by is None else number(len(by)))
        if what == "find":
            code = [*each(end, lambda i: [when(found(i), answer(i))]), answer(number(-1))]
        else:
            code = [let("place", "int", number(-1)), *each(end, lambda i: [when(found(i), put("place", i))]), answer({"var": "place"})]
        return [text("xs"), *([text("ys")] if by is None else [])], "int", code
    if what == "among":
        # `ys in by`. Mostly, `ys` is one character.
        rest = [let("xs", TEXT, written(by)), *(when(call("stands", None, xs, ys, number(k)), answer(YES)) for k in range(len(by) - 1)), answer(NO)]
        return [text("ys")], "bool", [when(eq(size(ys), ZERO), answer(YES)), when(eq(size(ys), ONE), answer(one_of(at(ys, ZERO), exactly(by)))), *rest]
    if what == "times":
        # How often one character stands in `xs`.
        return [text("xs")], "int", [let("out", "int", ZERO), *each(size(xs), lambda i: [when(eq(at(xs, i), number(ord(by))), put("out", add(out, ONE)))]), answer(out)]
    if what == "count":
        # How often `ys` does, which isn't empty, each behind the one before.
        found = {"if": call("stands", None, xs, ys, i), "then": [put("out", add(out, ONE)), put("i", add(i, size(ys)))], "else": [put("i", add(i, ONE))]}
        return [text("xs"), text("ys")], "int", [let("out", "int", ZERO), *walk(found), answer(out)]
    if what == "before":
        # `xs < ys`
        code = each(cond(lt(size(xs), size(ys)), size(xs), size(ys)), lambda i: [when(lt(at(xs, i), at(ys, i)), answer(YES)), when(lt(at(ys, i), at(xs, i)), answer(NO))])
        return [text("xs"), text("ys")], "bool", [*code, answer(lt(size(xs), size(ys)))]
    if what == "every":
        # There are characters, and all of them are in these ranges.
        return [text("xs")], "bool", [when(eq(size(xs), ZERO), answer(NO)), *each(size(xs), lambda i: [when(no(one_of(at(xs, i), by)), answer(NO))]), answer(YES)]
    if what == "ascii":
        return [text("xs")], "bool", [*each(size(xs), lambda i: [when(lt(number(127), at(xs, i)), answer(NO))]), answer(YES)]
    if what == "cased":
        # There are letters, and all of them are in these ranges.
        letter = lambda i: when(one_of(at(xs, i), UPPER + LOWER), when(no(one_of(at(xs, i), by)), answer(NO)), put("found", YES))
        return [text("xs")], "bool", [let("found", "bool", NO), *each(size(xs), lambda i: [letter(i)]), answer({"var": "found"})]
    # The next ones are for ASCII.
    upper = lambda i: when(one_of(at(xs, i), LOWER), replace(i, sub(at(xs, i), number(32))))
    lower = lambda i: when(one_of(at(xs, i), UPPER), replace(i, add(at(xs, i), number(32))))
    if what == "upper":
        return changed(lambda i: [upper(i)])
    if what == "lower":
        return changed(lambda i: [lower(i)])
    if what == "swapcase":
        return changed(lambda i: [upper(i), lower(i)])
    if what == "capitalize":
        return changed(lambda i: [{"if": eq(i, ZERO), "then": [upper(i)], "else": [lower(i)]}])
    if what == "title":
        first = lambda i: {"or": [eq(i, ZERO), no(one_of(at(xs, sub(i, ONE)), UPPER + LOWER))]}
        return changed(lambda i: [{"if": first(i), "then": [upper(i)], "else": [lower(i)]}])
    # And these are for all texts again.
    if what == "swap":
        # The second character of `by` instead of each one that is the first.
        return changed(lambda i: [when(eq(at(xs, i), number(ord(by[0]))), replace(i, number(ord(by[1]))))])
    if what == "drop":
        # Without one character.
        return [text("xs")], TEXT, [start, *each(size(xs), lambda i: [when(no(eq(at(xs, i), number(ord(by)))), push("out", at(xs, i)))]), answer(out)]
    if what == "replace":
        # `new` instead of each `ys`, which isn't empty.
        found = {"if": call("stands", None, xs, ys, i), "then": [put("out", call("concat", None, out, new)), put("i", add(i, size(ys)))], "else": [push("out", at(xs, i)), put("i", add(i, ONE))]}
        return [text("xs"), text("ys"), text("new")], TEXT, [start, *walk(found), answer(out)]
    if what in ("strip", "lstrip", "rstrip"):
        # `low` is the first character that stays, and `high` the place behind the last one.
        left = lambda i: [when(lt(i, low), put("low", i))] if what != "rstrip" else []
        right = lambda i: [put("high", add(i, ONE))] if what != "lstrip" else []
        begin = [let("low", "int", ZERO if what == "rstrip" else size(xs)), let("high", "int", size(xs) if what == "lstrip" else ZERO)]
        code = each(size(xs), lambda i: [when(no(one_of(at(xs, i), by)), *left(i), *right(i))])
        return [text("xs")], TEXT, [*begin, *code, answer(cond(lt(low, high), call("part", 1, xs, low, sub(high, low)), written("")))]
    if what in ("split", "words"):
        # What stands between each `by`, but only the first `n` of them count. Or between whitespace.
        word = {"var": "word"}
        begin = [let("out", TEXTS, {"array": [], "elem": TEXT, "max": CAPACITY}), let("word", TEXT, written(""))]
        cut = [push("out", word), put("word", written(""))]
        if what == "words":
            some = lt(ZERO, size(word))
            code = each(size(xs), lambda i: [{"if": one_of(at(xs, i), SPACE), "then": [when(some, *cut)], "else": [push("word", at(xs, i))]}])
            return [text("xs")], TEXTS, [*begin, *code, when(some, push("out", word)), answer(out)]
        more = lt(size(out), n)
        if len(by) == 1:
            code = each(size(xs), lambda i: [{"if": {"and": [eq(at(xs, i), number(ord(by))), more]}, "then": cut, "else": [push("word", at(xs, i))]}])
        else:
            code = walk({"if": {"and": [here(by, i), more]}, "then": [*cut, put("i", add(i, number(len(by))))], "else": [push("word", at(xs, i)), put("i", add(i, ONE))]})
        return [text("xs"), ["n", "int"]], TEXTS, [*begin, *code, push("out", word), answer(out)]
    if what == "join":
        return [["xs", TEXTS], text("ys")], TEXT, [start, *each(size(xs), lambda i: [when(lt(ZERO, i), put("out", call("concat", None, out, ys))), put("out", call("concat", None, out, at(xs, i)))]), answer(out)]
    if what == "characters":
        one = lambda i: {"array": [at(xs, i)], "elem": "int", "max": TEXT_SIZE}
        return [text("xs")], TEXTS, [let("out", TEXTS, {"array": [], "elem": TEXT, "max": CAPACITY}), *each(size(xs), lambda i: [push("out", one(i))]), answer(out)]
    if what == "groups":
        # Digits with `by` between each three of them, counted from the end.
        third = lambda i: {"and": [lt(ZERO, i), eq(op("int.floormod", sub(size(xs), i), number(3)), ZERO)]}
        return [text("xs")], TEXT, [start, *each(size(xs), lambda i: [when(third(i), push("out", number(ord(by)))), push("out", at(xs, i))]), answer(out)]
    raise KeyError(what)
