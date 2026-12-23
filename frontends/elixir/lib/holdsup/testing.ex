defmodule Holdsup.Testing do
  @moduledoc """
  Runs contracts as tests of ExUnit. Each rule is a test of its own:

      defmodule ContractsTest do
        use ExUnit.Case
        import Holdsup.Testing

        check_contracts(["test"])
      end
  """

  @doc """
  Checks the proof files in these files and folders, or in the whole project.

  A test that passes is no proof. holdsup can only run Elixir code on many inputs, which it calls TESTED. `:accept` says which verdicts
  besides PROVEN pass: `["BOUNDED", "TESTED", "UNKNOWN"]` or some of them.

  It needs holdsup's engine, on PATH or where the environment variable HOLDSUP_BIN says.

  `mix test --stale` and `--failed` leave out what passed before, also when the code has changed since. Nothing here can prevent that.
  """
  defmacro check_contracts(paths \\ [], options \\ []) do
    quote bind_quoted: [paths: paths, options: options] do
      for {name, ok, message} <- Holdsup.Testing.run(paths, options) do
        test name do
          assert unquote(ok), unquote(message)
        end
      end
    end
  end

  @doc false
  # The name of each rule, whether it passes, and what to say about it.
  def run(paths, options) do
    accept = Keyword.validate!(options, accept: ["TESTED"])[:accept]
    set = System.get_env("HOLDSUP_BIN", "")
    paths = for p <- paths, do: if(String.starts_with?(p, "-"), do: "./" <> p, else: p)
    arguments = ["check", "--json", "--language", "elixir"] ++ Enum.flat_map(accept, &["--accept", &1]) ++ paths

    output =
      try do
        elem(System.cmd(if(set == "", do: "holdsup", else: set), arguments), 0)
      rescue
        e in ErlangError ->
          raise "holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.\n#{inspect(e.original)}"
      end

    # Elixir can't catch standard error, so that is already on the screen.
    case JSON.decode(output) do
      {:ok, %{"schema" => 1, "errors" => [], "results" => []}} -> raise "holdsup found no contracts"
      {:ok, %{"schema" => 1, "errors" => [], "results" => rules}} -> rules |> Enum.map_reduce(MapSet.new(), &named/2) |> elem(0)
      {:ok, %{"schema" => 1, "errors" => errors}} -> raise Enum.map_join(errors, "\n", &"#{&1["file"]}:#{&1["line"]}: #{&1["message"]}")
      {:ok, %{}} -> raise "this version of holdsup prints results that this package can't read"
      _ -> raise "holdsup stopped without a result. The reason is above"
    end
  end

  # ExUnit wants a name only once, and two rules can have the same id.
  defp named(rule, seen) do
    name = Stream.iterate(rule["id"], &(&1 <> "'")) |> Enum.find(&(&1 not in seen))
    {{name, rule["ok"] == true, rule["message"]}, MapSet.put(seen, name)}
  end
end
