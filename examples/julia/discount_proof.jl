using Holdsup
include("discount.jl")

contract(apply_discount;
    inputs = (price = int(0, 1_000_000), off = int(0, 1_000_000)),
    ensures = [
        "never negative" => result -> result >= 0,
        "never above the price" => (result, i) -> result <= i.price,
    ])

contract(apply_discount_fixed;
    inputs = (price = int(0, 1_000_000), off = int(0, 1_000_000)),
    ensures = [
        "never negative" => result -> result >= 0,
        "never above the price" => (result, i) -> result <= i.price,
    ])
