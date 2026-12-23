defmodule ContractsTest do
  use ExUnit.Case
  import Holdsup.Testing

  options = if accept = System.get_env("ACCEPT"), do: [accept: String.split(accept)], else: []
  check_contracts([System.fetch_env!("PROOFS")], options)
end
