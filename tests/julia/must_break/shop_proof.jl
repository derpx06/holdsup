using Holdsup
include("shop.jl")

contract(apply_discount;
    inputs = (price = int(0, 1_000_000), off = int(0, 1_000_000)),
    ensures = [
        "never negative" => result -> result >= 0,
        "ok: never above the price" => (result, i) -> result <= i.price,
    ])

contract(average; inputs = (xs = list(int(0, 9), max = 4),))

contract(divide;
    inputs = (a = int(-100, 100), b = int(-5, 5)),
    may_fail = i -> i.b == 1)

contract(clamped;
    inputs = (x = number(),),
    ensures = [
        "from 0 to 1" => result -> 0 <= result <= 1,
        "ok: from 0 to 1 for numbers" => (result, i) -> isnan(i.x) || 0 <= result <= 1,
    ])

contract(negate;
    inputs = (x = number(-1, 1),),
    ensures = ["no minus zero" => result -> result !== -0.0])

contract(through_float;
    inputs = (n = int(-2^62, 2^62),),
    ensures = [
        "exact" => (result, i) -> result == i.n,
        "ok: exact for small numbers" => (result, i) -> abs(i.n) > 2^53 || result == i.n,
    ])

contract(add_one;
    inputs = (n = int(),),
    ensures = ["grows" => (result, i) -> result > i.n])

contract(largest;
    inputs = (xs = list(int(-9, 9), min = 1, max = 4),),
    ensures = ["is in the list" => (result, i) -> result in i.xs])

contract(shipping;
    inputs = (order = record(Order, total = int(0, 100), country = one_of("NL", "DE")),),
    ensures = ["free from 50" => (result, i) -> i.order.total < 50 || result == 0])

contract(tip;
    inputs = (given = optional(int(0, 20)),),
    ensures = [
        "keeps what was given" => (result, i) -> i.given === nothing || result == i.given,
        "ok: 5 if nothing was given" => (result, i) -> i.given !== nothing || result == 5,
    ])

contract(with_total!;
    inputs = (xs = list(int(0, 9), max = 3),),
    ensures = [
        "same length" => (result, i) -> length(result) == length(i.xs),
        "ok: one longer" => (result, i) -> length(result) == length(i.xs) + 1,
    ])

contract(countdown; inputs = (n = int(0, 9),))

contract(deep; inputs = (n = int(0, 3),))

contract(noisy;
    inputs = (n = int(0, 9),),
    ensures = ["stays the same" => (result, i) -> result == i.n, "only true is true" => result -> result])
