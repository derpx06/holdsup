defmodule Discount do
  def apply_discount(price, off), do: price - off

  def apply_discount_fixed(price, off), do: max(0, price - off)
end
