defmodule Holdsup.MixProject do
  use Mix.Project

  def project do
    [
      app: :holdsup,
      version: "0.1.0",
      elixir: "~> 1.18",
      description: "Say what your code must do, and see the input that breaks it.",
      package: [licenses: ["Apache-2.0"], files: ["lib", "mix.exs"], links: %{}]
    ]
  end
end
