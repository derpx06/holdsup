defmodule Box do
  defstruct [:width, :height, unit: "cm"]
end

defmodule Shop do
  def apply_discount(price, off), do: max(0, price - off)

  def half(x), do: x / 2

  def kind(x) when x == 0, do: if(<<x::float-64>> == <<0::64>>, do: :zero, else: :minus_zero)
  def kind(_), do: :other

  def following(n), do: n + 1

  def total(xs), do: Enum.sum(xs)

  def area(box), do: box.width * box.height

  def greeting(nil), do: "Hello"
  def greeting(name), do: "Hello, #{name}"

  def noisy(n) do
    IO.puts("to standard output")
    IO.puts(:stdio, "{}")
    {shell, run} = if match?({:win32, _}, :os.type()), do: {"cmd", "/c"}, else: {"sh", "-c"}
    System.cmd(shell, [run, "echo from a child process"], into: IO.stream())
    if IO.gets("") == :eof, do: n, else: -1
  end

  def divide(a, b), do: div(a, b)

  def swap({a, b}), do: {b, a}

  def spend(balance, amount), do: balance - amount

  def echo(v), do: v
end
