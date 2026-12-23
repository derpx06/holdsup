# Elixir

holdsup can only test Elixir code on many inputs. The best answer is `TESTED`, which is **not a proof**. The names of proof files end with `_proof.exs`.

```elixir
import Holdsup

contract &Price.apply_discount/2,
  # A range for every argument, in order.
  inputs: [price: int(0, 1_000_000), off: int(0, 100)],
  requires: ["it fits": fn %{price: price, off: off} -> off <= price end],
  # Rules take the result, or the result and the inputs.
  ensures: [
    "never negative": fn result -> result >= 0 end,
    "never above the price": fn result, %{price: price} -> result <= price end
  ],
  # Leave out if it must never raise.
  may_fail: fn %{price: price} -> price == 0 end
```

- **Ranges:** `int(min, max)`; without bounds: integers of any size. `number(min, max)` for floats, `boolean()`, `one_of([:card, :cash])`, `list(item, max: 5)`,
  `tuple({a, b})`, `record(%Box{width: int(0, 50)})`, `optional(item)`
- The rules in one contract have different names. Only `true` counts as true
- The code under test is compiled as in `MIX_ENV=dev`, so it can't be in `test/support`

For the tests, add `{:holdsup, "~> 0.1", only: :test}` to `deps` (or `path: "..."`), and this:

```elixir
# test/contracts_test.exs
defmodule ContractsTest do
  use ExUnit.Case
  import Holdsup.Testing

  check_contracts(["test"])
end
```

In an umbrella project, the test goes into each application that has contracts, and `holdsup check` works in the root and in each application.
Paths start at the folder of `mix.exs`. Run `mix test`; `--stale` and `--failed` leave out what passed before, even if the code has changed.
`check_contracts(["test"], accept: ["TESTED", "UNKNOWN"])` lets `UNKNOWN` pass as well. `holdsup` has to be on `PATH`, or in `HOLDSUP_BIN`.
