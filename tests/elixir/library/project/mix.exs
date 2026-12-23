defmodule Shop.MixProject do
  use Mix.Project

  def project do
    [
      app: :shop,
      version: "0.1.0",
      elixir: "~> 1.18",
      elixirc_paths: ["lib", "good", "broken"],
      deps: [{:holdsup, path: "../source", only: :test}]
    ]
  end
end
