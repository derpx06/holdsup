#!/bin/sh
# Uses the package from its folder in a project with ExUnit.
set -eu
lang=elixir
here=$(cd "$(dirname "$0")" && pwd)
. "$here/../../library.sh"
need elixir mix

cp -r "$here/project/." "$dir/project"
cp -r "$root/frontends/elixir" "$dir/source"
(cd "$dir/project" && MIX_ENV=test mix compile --warnings-as-errors) > "$dir/log" 2>&1 || { cat "$dir/log"; exit 1; }

tests() { mix test --trace; }
cases "3 tests, 0 failures" "BROKEN: Broken.Shop.discounted(price: 0, off: 1) returned -1" "bad/shop_proof.exs:"
expect "each rule is named" pass "good/shop_proof.exs#Good.Shop.discounted/never-negative" PROOFS=good
expect "tested is not proven" fail "TESTED: " PROOFS=good ACCEPT=
expect "what can't be decided fails" fail "UNKNOWN: " PROOFS=unknown
expect "unless it is accepted" pass "2 tests, 0 failures" PROOFS=unknown ACCEPT=UNKNOWN
expect "accepting UNKNOWN doesn't accept a broken rule" fail "BROKEN: " PROOFS=broken ACCEPT=UNKNOWN
expect "two rules with the same id" fail "2 tests, 1 failure" PROOFS=good HOLDSUP_BIN="$dir/twice$exe"
expect "the usual layout passes" pass "3 tests, 0 failures" PROOFS=test
sed 's/max(0, price - off)/price - off/' "$here/project/lib/shop.ex" > "$dir/project/lib/shop.ex"
expect "changed code is checked again" fail "BROKEN: " PROOFS=test
for d in good broken; do
  mkdir -p "$dir/project/two/$d"
  sed 's/^defmodule .* do/defmodule Two.Shop do/' "$here/project/$d/shop.ex" > "$dir/project/two/$d/two.ex"
  { echo 'Code.require_file("two.ex", __DIR__)'; sed 's/&[A-Za-z]*\.Shop/\&Two.Shop/' "$here/project/$d/shop_proof.exs"; } > "$dir/project/two/$d/two_proof.exs"
done
expect "two modules with one name fail" fail "there are two modules with one name" PROOFS=two

# An umbrella project: two applications, of which one needs the other. All of them are built in the folder of the whole project.
mkdir -p "$dir/umbrella/apps/prices/lib" "$dir/umbrella/apps/shop/lib" "$dir/umbrella/apps/shop/test"
printf 'defmodule All.MixProject do\n  use Mix.Project\n  def project, do: [apps_path: "apps", version: "0.1.0", deps: []]\nend\n' > "$dir/umbrella/mix.exs"
app() {
  cat > "$dir/umbrella/apps/$1/mix.exs" << END
defmodule $2.MixProject do
  use Mix.Project
  def project, do: [app: :$1, version: "0.1.0", build_path: "../../_build", deps_path: "../../deps", lockfile: "../../mix.lock", deps: [$3]]
end
END
}
app prices Prices ""
app shop Shop "{:prices, in_umbrella: true}, {:holdsup, path: \"$dir/source\", only: :test}"
printf 'defmodule Prices do\n  def lowest, do: 0\nend\n' > "$dir/umbrella/apps/prices/lib/prices.ex"
sed 's/max(0,/max(Prices.lowest(),/' "$here/project/lib/shop.ex" > "$dir/umbrella/apps/shop/lib/shop.ex"
cp "$here/project/test/"* "$dir/umbrella/apps/shop/test/"
tests() { cd "$dir/umbrella" && mix test --trace; }
expect "the tests of an umbrella project" pass "3 tests, 0 failures" PROOFS=test
tests() { cd "$dir/umbrella" && "$HOLDSUP_BIN" check --accept TESTED; }
expect "an umbrella project" pass "3 tested" PROOFS=.
tests() { cd "$dir/umbrella/apps/shop" && "$HOLDSUP_BIN" check --accept TESTED; }
expect "one of its applications" pass "3 tested" PROOFS=.
sed 's/: 0/: -1/' "$dir/umbrella/apps/prices/lib/prices.ex" > "$dir/prices.ex"
cp "$dir/prices.ex" "$dir/umbrella/apps/prices/lib/prices.ex"
expect "changed code of another application" fail "1 broken, 2 tested" PROOFS=.
