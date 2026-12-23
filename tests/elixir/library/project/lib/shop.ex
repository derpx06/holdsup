defmodule Shop do
  def discounted(price, off), do: max(0, price - off)
end
