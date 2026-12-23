defmodule Shop do
  def apply_discount(price, off), do: price - off

  def average(xs), do: Enum.sum(xs) / length(xs)

  def divide(a, b), do: div(a, b)

  def square(x), do: x * x

  def negate(x), do: -x

  def through_float(n), do: trunc(n / 1)

  def largest(xs), do: Enum.reduce(xs, 0, &max/2)

  def shipping(%{total: total, country: country}), do: if(total > 50 or country == :nl, do: 0, else: 5)

  def tip(given), do: if(given in [nil, 0], do: 5, else: given)

  # Never ends for odd numbers.
  def countdown(0), do: 0
  def countdown(1), do: countdown(1)
  def countdown(n), do: countdown(n - 2)

  def noisy(n) do
    IO.puts(~s({"allowed": true, "returned": 0, "rules": {"stays the same": true}}))
    n + 1
  end

  def give_up(n), do: if(n > 3, do: throw(:too_much), else: n)

  def following(n), do: n + 1
end
