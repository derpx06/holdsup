# Runs the real functions for holdsup. One JSON object per line each way; see protocol/PROTOCOL.md.
#
# The protocol goes through the files that HOLDSUP_REQUESTS and HOLDSUP_REPLIES name. Standard output is for what the code prints.

Code.ensure_loaded?(Holdsup) || Code.require_file("lib/holdsup.ex", __DIR__)

defmodule Holdsup.Runner do
  @exact 2 ** 53

  def main([root | files]) do
    {read, write} = open(System.fetch_env!("HOLDSUP_REQUESTS"), System.fetch_env!("HOLDSUP_REPLIES"))

    {contracts, notes} =
      Code.with_diagnostics([log: true], fn ->
        try do
          Enum.each(files, &Code.require_file/1)
          {:ok, with_ids(Holdsup.declared(), root)}
        catch
          kind, e -> {:error, failure(kind, e)}
        end
      end)

    contracts =
      with {:error, e} <- contracts do
        errors = for %{severity: :error} = d <- notes, do: "\n#{Path.relative_to(d.file || "", root)}: #{d.message}"
        {:error, Enum.join([e | errors])}
      end

    # With two modules of one name, the last one counts, and contracts could be about the wrong code.
    twice = for %{message: "redefining module" <> _ = m} = d <- notes, m =~ "defined in memory", do: "\n#{Path.relative_to(d.file || "", root)}: #{m}"

    contracts =
      if match?({:ok, _}, contracts) and twice != [],
        do: {:error, "there are two modules with one name. Rename one, or check them one at a time:#{twice}"},
        else: contracts

    loop(read, write, contracts)
  end

  # Erlang opens nothing but plain files by name, except on Windows, where the two are named pipes.
  defp open("/dev/fd/" <> requests, "/dev/fd/" <> replies) do
    port = Port.open({:fd, String.to_integer(requests), String.to_integer(replies)}, [:binary, :eof, line: 65536])
    {fn -> line(port, "") end, &Port.command(port, &1)}
  end

  defp open(requests, replies) do
    {:ok, input} = :file.open(requests, [:read, :raw, :binary])
    {:ok, output} = :file.open(replies, [:write, :raw, :binary])
    {fn -> line(input, "") end, &:file.write(output, &1)}
  end

  defp line(port, start) when is_port(port) do
    receive do
      {^port, {:data, {:noeol, part}}} -> line(port, start <> part)
      {^port, {:data, {:eol, rest}}} -> start <> rest
      {^port, :eof} -> nil
    end
  end

  # One byte at a time, because Erlang waits until it has as many as it was asked for.
  defp line(file, start) do
    case :file.read(file, 1) do
      {:ok, "\n"} -> start
      {:ok, byte} -> line(file, start <> byte)
      _ -> nil
    end
  end

  defp loop(read, write, contracts) do
    if request = read.() do
      reply =
        try do
          with {:ok, all} <- contracts, do: answer(JSON.decode!(request), all), else: ({:error, e} -> %{error: e})
        catch
          kind, e -> %{error: failure(kind, e)}
        end

      write.([JSON.encode!(reply), "\n"])
      loop(read, write, contracts)
    end
  end

  defp with_ids(contracts, root) do
    {all, _} =
      Enum.map_reduce(contracts, %{}, fn c, seen ->
        file = Path.relative_to(c.file, root)
        base = "#{file}##{c.name}"
        n = Map.get(seen, base, 0) + 1
        {{if(n == 1, do: base, else: "#{base}.#{n}"), %{c | file: file}}, Map.put(seen, base, n)}
      end)

    all
  end

  defp answer(%{"op" => "describe"}, all) do
    rules = fn c, group -> for {n, _} <- c.parts[group], do: %{name: to_string(n), text: c.texts[{group, n}] || to_string(n)} end

    contracts =
      for {id, c} <- all do
        %{
          id: id, label: c.name, file: c.file, line: c.line,
          inputs: for({n, d} <- c.parts.inputs, do: [to_string(n), d.vir]),
          requires: rules.(c, :requires), ensures: rules.(c, :ensures),
          may_fail: c.parts[:may_fail] && c.texts.may_fail
        }
      end

    %{protocol: 1, language: "elixir", contracts: contracts}
  end

  defp answer(%{"op" => "call", "contract" => id, "inputs" => json}, all) do
    {_, %{function: function, parts: parts}} = List.keyfind!(all, id, 0)
    # Values can't change in Elixir, so the function and the rules can share them.
    given = for {n, d} <- parts.inputs, do: {n, d.decode.(json[to_string(n)])}
    inputs = Map.new(given)

    if Enum.all?(parts.requires, fn {_, r} -> holds?(r, [inputs]) end) do
      try do
        {:ok, apply(function, Keyword.values(given))}
      catch
        kind, e -> {:failed, failure(kind, e)}
      end
      |> case do
        {:ok, result} ->
          rules = for {n, r} <- parts.ensures, into: %{}, do: {to_string(n), holds?(r, Enum.take([result, inputs], arity(r)))}
          %{allowed: true, returned: encode(result), rules: rules}

        {:failed, why} ->
          %{allowed: true, threw: why, may_fail: parts[:may_fail] != nil and holds?(parts.may_fail, [inputs])}
      end
    else
      %{allowed: false}
    end
  end

  defp answer(%{"op" => op}, _), do: %{error: "unknown request #{op}"}

  defp arity(f), do: Function.info(f)[:arity]

  defp holds?(rule, arguments) do
    apply(rule, arguments) === true
  catch
    _, _ -> false
  end

  defp failure(:error, e) do
    e = Exception.normalize(:error, e)
    encode("#{inspect(e.__struct__)}: #{Exception.message(e)}")
  end

  defp failure(kind, e), do: encode("#{kind}: #{inspect(e)}")

  # Any value. What JSON can't hold is written as `inspect` shows it.
  defp encode(v) when is_boolean(v) or is_nil(v), do: v
  defp encode(v) when is_atom(v), do: Atom.to_string(v)
  defp encode(v) when is_integer(v), do: if(abs(v) <= @exact, do: v, else: Integer.to_string(v))
  defp encode(v) when is_float(v), do: if(<<v::float-64>> == <<1::1, 0::63>>, do: "-0", else: v)
  defp encode(v) when is_binary(v), do: if(String.valid?(v), do: v, else: inspect(v))
  defp encode(v) when is_list(v), do: if(List.improper?(v), do: inspect(v), else: Enum.map(v, &encode/1))
  defp encode(v) when is_tuple(v), do: v |> Tuple.to_list() |> Enum.map(&encode/1)
  defp encode(v) when is_struct(v), do: v |> Map.from_struct() |> encode()
  defp encode(v) when is_map(v), do: Map.new(v, fn {k, x} -> {if(is_binary(k) or is_atom(k), do: to_string(k), else: inspect(k)), encode(x)} end)
  defp encode(v), do: inspect(v)
end

Holdsup.Runner.main(System.argv())
