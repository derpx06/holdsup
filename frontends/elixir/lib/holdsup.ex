defmodule Holdsup do
  @moduledoc """
  What `*_proof.exs` files import: `contract/2`, and the ranges for its inputs.
  """

  defmodule Domain do
    @moduledoc "A range. `vir` is its form in docs/VIR.md, and `decode` makes a value from its JSON."
    @enforce_keys [:vir, :decode]
    defstruct [:vir, :decode]
  end

  alias __MODULE__.Domain

  @biggest 1.7976931348623157e308

  @doc "Every integer, or those from `min` to `max`. `nil` leaves an end open."
  def int(min \\ nil, max \\ nil) do
    ends = for e <- [min, max], do: e && Integer.to_string(e)
    %Domain{vir: %{int_range: ends}, decode: &if(is_binary(&1), do: String.to_integer(&1), else: &1)}
  end

  @doc "Every float from `min` to `max`, or every float there is. Elixir has no NaN and no infinities."
  def number(min \\ -@biggest, max \\ @biggest) do
    bits = fn x ->
      <<b::64>> = <<x::float-64>>
      "0x" <> String.pad_leading(Integer.to_string(b, 16), 16, "0")
    end

    %Domain{vir: %{f64_range: [bits.(min), bits.(max)]}, decode: &if(&1 == "-0", do: -0.0, else: &1 / 1)}
  end

  def boolean, do: %Domain{vir: %{bool_any: true}, decode: & &1}

  @doc "One of these atoms or strings."
  def one_of(values) do
    %Domain{
      vir: %{union_of: for(v <- values, do: [to_string(v), %{unit_any: true}])},
      decode: fn j -> Enum.find(values, &(to_string(&1) == j)) end
    }
  end

  @doc "Lists with a length from `:min` (0 if left out) to `:max`."
  def list(%Domain{} = item, size) do
    vir = %{array_of: item.vir, min: size[:min] || 0, max: Keyword.fetch!(size, :max)}
    %Domain{vir: vir, decode: &Enum.map(&1, item.decode)}
  end

  @doc "A tuple with exactly these items: `tuple({int(0, 9), boolean()})`."
  def tuple(items) do
    items = Tuple.to_list(items)

    %Domain{
      vir: %{record_of: for({d, i} <- Enum.with_index(items), do: [to_string(i), d.vir])},
      decode: fn j -> Enum.zip_with(items, j, & &1.decode.(&2)) |> List.to_tuple() end
    }
  end

  @doc "A map or struct with ranges for some of its fields: `record(%Box{width: int(0, 50)})`."
  def record(shape) do
    fields = for {n, %Domain{} = d} <- if(is_struct(shape), do: Map.from_struct(shape), else: shape), do: {n, d}

    %Domain{
      vir: %{record_of: for({n, d} <- fields, do: [to_string(n), d.vir])},
      decode: fn j -> Enum.reduce(fields, shape, fn {n, d}, out -> %{out | n => d.decode.(j[to_string(n)])} end) end
    }
  end

  @doc "A value or nil."
  def optional(%Domain{} = item), do: %Domain{vir: %{option_of: item.vir}, decode: &(&1 && item.decode.(&1))}

  @doc """
  States what a function must do for every input in the ranges.

    * `:inputs` - a range for every argument, by name and in order
    * `:ensures` - rules by name. Each takes the result, and a map of the inputs if it needs them
    * `:requires` - rules that callers promise. Each takes a map of the inputs
    * `:may_fail` - takes a map of the inputs, and says whether the function may raise
    * `:name` - what to call the function, if it has no name

  A rule holds if it returns `true`.
  """
  defmacro contract(function, parts) do
    texts =
      for {group, rules} when group in [:requires, :ensures] <- parts, is_list(rules), {name, rule} <- rules, into: %{} do
        {{group, name}, text(rule)}
      end

    texts = Map.put(texts, :may_fail, text(parts[:may_fail]))

    quote do
      Holdsup.declare(unquote(function), unquote(parts), unquote(Macro.escape(texts)), __ENV__.file, __ENV__.line)
    end
  end

  defp text({:fn, _, [{:->, _, [_, body]}]}), do: Macro.to_string(body)
  defp text(rule), do: Macro.to_string(rule)

  @doc false
  def declare(function, parts, texts, file, line) do
    parts = Keyword.validate!(parts, [:inputs, :may_fail, :name, ensures: [], requires: []])
    info = Function.info(function)
    name = parts[:name] || if(info[:type] == :external, do: "#{inspect(info[:module])}.#{info[:name]}", else: "function")
    count = length(parts[:inputs])

    # A mistake in the contract is not a bug in the code under test.
    info[:arity] == count || raise ArgumentError, "#{file}:#{line}: `#{name}` takes #{info[:arity]} arguments, but there are #{count} inputs"

    for {n, r} <- parts[:ensures], not (is_function(r, 1) or is_function(r, 2)) do
      raise ArgumentError, "#{file}:#{line}: the rule `#{n}` must take the result, or the result and the inputs"
    end

    for {n, r} <- parts[:requires] ++ List.wrap(parts[:may_fail] && {:may_fail, parts[:may_fail]}), not is_function(r, 1) do
      raise ArgumentError, "#{file}:#{line}: the rule `#{n}` must take the inputs"
    end

    contract = %{function: function, name: name, parts: Map.new(parts), texts: texts, file: file, line: line}
    Application.put_env(:holdsup, :contracts, declared() ++ [contract])
  end

  @doc false
  def declared, do: Application.get_env(:holdsup, :contracts, [])
end
