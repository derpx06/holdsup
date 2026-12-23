from holdsup import contract, floats, ints, lists, one_of

from common import about_a_set, about_texts, any_double, change_case, enums, fixed_tuples, from_the_front, in_ranges, large_doubles, last_first, lengths, level_name, method_that_takes, mixed_enums, next_step, options, other_things_in_ranges, product, puts_in, reads_shared_list, shared_factor, takes_and_adds, takes_and_compares, through_a_tuple, walrus_in_a_list, whole_root

contract(
    in_ranges,
    inputs={"n": ints(), "m": ints()},
    ensures={"are right": lambda result, n, m: result == (0 <= n < 5, -3 <= n < m, n == 1 or n == 5 or n == 9 or n == 13 or n == 17, n == 9 or n == 6 or n == 3 or n == 0 or n == -3 or n == -6, n < 0 or n > 2, m > 1)},
)
contract(other_things_in_ranges, inputs={"s": one_of("a", "1"), "x": lists(ints(), max=1)}, ensures={"are not there": lambda result: result == (False, False)})

contract(
    lengths,
    inputs={"a": ints(-20, 20), "b": ints(-20, 20)},
    ensures={"are right": lambda result, a, b: result == (max(b, 0), max(b - a, 0), max((b - a + 2) // 3, 0), max((b - a + 2) // 3, 0))},
)
contract(fixed_tuples, inputs={"a": ints(), "b": ints()}, ensures={"are right": lambda result, a, b: result == ((a, b), 2)})
contract(through_a_tuple, inputs={"xs": lists(ints(), max=3)}, ensures={"are right": lambda result, xs: result == (sum(xs), len(xs), 3 in xs, sum(xs) + len(xs))})

contract(
    about_texts,
    inputs={"s": one_of("", "a", "abc", "bcd", "c", " a ", "\u00e9")},
    ensures={
        "length": lambda result, s: result[0] == (0 if s == "" else 3 if s == "abc" or s == "bcd" or s == " a " else 1),
        "order": lambda result, s: result[1] == (s == "" or s == "a" or s == "abc" or s == " a ") and result[2] == (s != "" and s != " a "),
        "ends": lambda result, s: result[3] == (s == "a" or s == "abc") and result[4] == (s == "abc" or s == "c"),
        "parts": lambda result, s: result[5] == (s != " a " and s != "\u00e9") and result[6] == (s == "abc" or s == "bcd"),
        "without spaces": lambda result, s: s == "\u00e9" or result[7] == (s == "a" or s == " a "),
        "largest": lambda result, s: result[8] == ("aa" if s == "" or s == "a" or s == " a " else s),
    },
    requires={"ASCII": lambda s: s != "\u00e9"},
)
contract(change_case, inputs={"s": one_of("yes", "Yes", "no")}, ensures={"are right": lambda result, s: result == (s != "no", "NO" if s == "no" else "YES")})

contract(
    shared_factor,
    inputs={"a": ints(-6, 6), "b": ints(-6, 6)},
    ensures={
        "divides both": lambda result, a, b: result[0] == 0 and a == b == 0 or result[0] > 0 and a % result[0] == 0 and b % result[0] == 0,
        "is the largest": lambda result, a, b: all(a % d != 0 or b % d != 0 or a == b == 0 or d <= result[0] for d in range(1, 7)),
        "of others": lambda result, a: result[1] == abs(a) and result[2] == 0 and result[3] == result[0],
    },
)
contract(whole_root, inputs={"n": ints(0, 400)}, ensures={"is right": lambda result, n: result >= 0 and result * result <= n < (result + 1) * (result + 1)})
contract(product, inputs={"xs": lists(ints(-5, 5), max=2)}, ensures={"is right": lambda result, xs: result == ((1 if len(xs) == 0 else xs[0] if len(xs) == 1 else xs[0] * xs[1]), 2 * result[0], 8, 1)})

contract(enums, inputs={"n": ints()}, ensures={"are right": lambda result, n: result == (n - 14, "red", n < 9, False)})
contract(options, inputs={"n": ints()}, ensures={"are right": lambda result, n: result == (n + 3, "low", "mid")})

contract(last_first, inputs={"xs": lists(ints(), max=3)}, ensures={"is backwards": lambda result, xs: result == xs[::-1]})
contract(from_the_front, inputs={"xs": lists(ints(), min=2, max=4)}, ensures={"are right": lambda result, xs: result == (xs[0], xs[1:-1], 1)})
contract(
    puts_in,
    inputs={"xs": lists(ints(), max=3), "i": ints(-5, 5), "v": ints()},
    ensures={"is there": lambda result, xs, i, v: result == xs[:i] + [v] + xs[i:], "is one longer": lambda result, xs: len(result) == len(xs) + 1},
)

contract(next_step, inputs={"n": ints()}, ensures={"is right": lambda result, n: result == (1 if n <= 1 else 2 if n <= 2 else 5 if n <= 5 else 10 if n <= 10 else 40)})
contract(level_name, inputs={"n": ints(0, 2)}, ensures={"are right": lambda result, n: result == ("low" if n == 0 else "mid" if n == 1 else "high", 1, True, 10, [2, 5])})

contract(large_doubles, inputs={"xs": lists(ints(), max=3)}, ensures={"are right": lambda result, xs: result == [x * 2 for x in xs if x > 1]})
contract(any_double, inputs={"xs": lists(ints(), max=3)}, ensures={"is right": lambda result, xs: result == (2 in xs)})

contract(method_that_takes, inputs={"n": ints(0, 5)}, ensures={"is empty": lambda result: result == []})
contract(reads_shared_list, inputs={"x": ints(-5, 5)}, ensures={"is one more": lambda result, x: result == x + 1})
contract(walrus_in_a_list, inputs={"xs": lists(ints(-5, 5), max=2)}, ensures={"are one more": lambda result, xs: result == [x + 1 for x in xs if x >= 0]})
contract(mixed_enums, inputs={}, ensures={"are right": lambda result: result == ("open", "closed", 1, 2, 11, 2)})
contract(about_a_set, inputs={"x": ints(0, 1)}, ensures={"is right": lambda result: result == (12, -3, 14, [-3, 5, 12], [12, 5, -3], 3)})
contract(takes_and_adds, inputs={"xs": lists(ints(-9, 9), min=2, max=3)}, ensures={"is right": lambda result, xs: result == (xs[-1] + 1, -2 * xs[0], xs[1:-1])})
contract(takes_and_compares, inputs={"xs": lists(ints(-9, 9), min=1, max=3)}, ensures={"sees the shorter list": lambda result, xs: result == (xs[-1] > len(xs) - 1)})
