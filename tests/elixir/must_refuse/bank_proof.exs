import Holdsup

defmodule Bank do
  def spend(balance, amount), do: balance - amount
end

contract &Bank.spend/2,
  inputs: [balance: int(0, 100), amount: int(0, 100)],
  requires: [
    "enough money": fn i -> i.amount < i.balance end,
    "not enough money": fn i -> i.amount > i.balance end
  ],
  ensures: ["never in debt": fn result -> result >= 0 end]
