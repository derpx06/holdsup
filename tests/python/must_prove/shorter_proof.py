from holdsup import contract, ints, lists, one_of

from shorter import backwards, best, by_order, count_digits, digit_list, digit_sum, digits, largest_power, left_out, luhn, named, named_alone, named_in_a_call, numbers_in_texts, powers

contract(digits, inputs={"n": ints(-9999, 9999)}, ensures={"are right": lambda result, n: result == 1 + (abs(n) > 9) + (abs(n) > 99) + (abs(n) > 999)})

contract(largest_power, inputs={"n": ints(1, 1000)}, ensures={"fits": lambda result, n: result[0] <= n < result[1] == 2 * result[0]})

contract(named, inputs={"x": ints()}, ensures={"is right": lambda result, x: result == (20 if x == 2 else x + 1 if x >= 0 else x)})

contract(named_alone, inputs={"x": ints()}, ensures={"is right": lambda result, x: result == (x % 3 or -1)})

contract(named_in_a_call, inputs={"xs": lists(ints(), max=3)}, ensures={"is the last": lambda result, xs: result == (xs[-1] if xs else 0)})

contract(
    powers,
    inputs={"x": ints(-50, 50)},
    ensures={"are right": lambda result, x: result == (x * x * x, x * x % 7, -x * x * x % 5, x * x % -7, 0, 1)},
)

contract(digit_sum, inputs={"n": ints(0, 9999)}, ensures={"is right": lambda result, n: result == n % 10 + n // 10 % 10 + n // 100 % 10 + n // 1000})

contract(digit_list, inputs={"n": ints(0, 999)}, ensures={"is right": lambda result, n: result == ([n] if n < 10 else [n // 10, n % 10] if n < 100 else [n // 100, n // 10 % 10, n % 10])})

contract(backwards, inputs={"n": ints(100, 999)}, ensures={"is right": lambda result, n: result == n % 10 * 100 + n // 10 % 10 * 10 + n // 100})

contract(
    count_digits,
    inputs={"n": ints(-9999, 9999)},
    ensures={"count the sign": lambda result, n: result == (1 + (abs(n) > 9) + (abs(n) > 99) + (abs(n) > 999) + (n < 0), result[0], int(n < 0))},
)

contract(luhn, inputs={"number": ints(0, 999)}, ensures={"is a digit": lambda result: 0 <= result <= 9})

contract(
    numbers_in_texts,
    inputs={"s": one_of("7", " -12 ", "1_000", "x", "")},
    may_raise=lambda s: s == "x" or s == "",
    ensures={"is right": lambda result, s: result == (7 if s == "7" else -12 if s == " -12 " else 1000)},
)

contract(by_order, inputs={"xs": lists(one_of("high", "low", "mid"), max=3)}, ensures={"low comes first": lambda result, xs: "low" not in xs or result[0] == "low"})

contract(best, inputs={"xs": lists(one_of("high", "low", "mid"), min=1, max=3)}, ensures={"is high": lambda result, xs: (result == "high") == ("high" in xs)})

contract(left_out, inputs={"x": ints()}, ensures={"is x": lambda result, x: result == x})
