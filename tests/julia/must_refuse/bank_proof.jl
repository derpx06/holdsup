using Holdsup
include("bank.jl")

contract(spend;
    inputs = (balance = int(0, 100), amount = int(0, 100)),
    requires = [
        "enough money" => i -> i.amount < i.balance,
        "not enough money" => i -> i.amount > i.balance,
    ],
    ensures = ["never in debt" => result -> result >= 0])
