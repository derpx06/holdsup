using Holdsup
include("shop.jl")

contract(apply_discount;
    inputs = (price = int(0, 1_000_000), off = int(0, 1_000_000)),
    ensures = [
        "never negative" => result -> result >= 0,
        "never above the price" => (result, i) -> result <= i.price,
    ])

contract(half;
    inputs = (x = number(-1000, 1000),),
    ensures = ["twice is the whole" => (result, i) -> result * 2 == i.x || abs(i.x) < 1e-300])

contract(kind;
    inputs = (x = number(),),
    ensures = [
        "NaN" => (result, i) -> (result == :nan) == (i.x != i.x),
        "infinities" => (result, i) -> (result == :infinite) == (abs(i.x) == Inf),
        "minus zero" => (result, i) -> (result == :minus_zero) == (string(i.x) == "-0.0"),
    ])

contract(following;
    inputs = (n = int(BigInt),),
    ensures = ["exact" => (result, i) -> result - 1 == i.n && result isa BigInt])

contract(total;
    inputs = (xs = list(int(-100, 100), max = 6),),
    ensures = ["within bounds" => (result, i) -> abs(result) <= 100 * length(i.xs)])

contract(area;
    inputs = (box = record(Box, width = int(0, 50), height = int(0, 50)),),
    ensures = ["zero only without a side" => (result, i) -> (result == 0) == (i.box.width == 0 || i.box.height == 0)])

contract(greeting;
    inputs = (name = optional(one_of("Ann", "Bob")),),
    ensures = ["names the person" => (result, i) -> endswith(result, something(i.name, "Hello"))])

contract(drain!;
    inputs = (xs = list(int(0, 9), max = 5),),
    ensures = ["counts what it was given" => (result, i) -> result == length(i.xs)])

contract(noisy;
    inputs = (n = int(0, 9),),
    ensures = ["still answers" => (result, i) -> result == i.n])

contract(divide;
    inputs = (a = int(-100, 100), b = int(-5, 5)),
    may_fail = i -> i.b == 0,
    ensures = ["rounds towards zero" => (result, i) -> result * i.b + rem(i.a, i.b) == i.a])

contract(swap;
    inputs = (pair = tuple_of(int(0, 9), bool()),),
    ensures = ["swapped" => (result, i) -> result == (i.pair[2], i.pair[1])])

contract(spend;
    inputs = (balance = int(0, 1000), amount = int(0, 1000)),
    requires = ["enough money" => i -> i.amount <= i.balance],
    ensures = ["never in debt" => result -> result >= 0])

contract(echo;
    inputs = (v = record(
        n = int(), big = int(BigInt), small = int(UInt8), x = number(), flag = bool(), kind = one_of(:card, :cash),
        xs = list(number(), max = 3), pair = tuple_of(int(), bool()), note = optional(int()),
    ),),
    ensures = [
        "has the right types" => v -> v.n isa Int && v.big isa BigInt && v.small isa UInt8 && v.x isa Float64 && v.kind isa Symbol && v.xs isa Vector{Float64},
    ])
