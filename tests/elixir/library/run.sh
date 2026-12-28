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

# With every rule fine: proof files that were left out, and what the engine says about those that it didn't check.
fake left '{"schema": 1, "errors": [], "left_out": 2, "results": [{"id": "a#b/x", "ok": true, "message": "fine"}]}'
expect "proof files that were left out fail" fail "holdsup left out 2 proof files" PROOFS=good HOLDSUP_BIN="$dir/left$exe"
if [ -z "$exe" ]; then
  mkdir "$dir/outside" "$dir/project/links"
  cp "$dir/project/good/"* "$dir/project/links/"
  for f in "$dir/project/good/"*roof*; do cp "$f" "$dir/outside/"; done
  ln -s "$dir/outside" "$dir/project/links/linked"
  expect "a proof file that is not checked is named" pass "is not checked, because that is a link out of the project" PROOFS=links
fi

. "$here/../../kotlin/library/windows.sh"
cat > "$dir/engine.exs" <<'END'
for line <- String.split(System.fetch_env!("WINDOWS"), "\n") do
  [set, path] = String.split(line, "|")
  engine = try do Holdsup.Testing.windows_engine(set, path) rescue e in RuntimeError -> e.message end
  IO.puts("engine: #{engine}")
end
END
(tests() { windows env MIX_ENV=test mix run "$dir/engine.exs"; }; expect "on Windows, only holdsup.exe would be started" pass "" PROOFS=good)
expect "each rule is named" pass "good/shop_proof.exs#Good.Shop.discounted/never-negative" PROOFS=good
expect "tested is not proven" fail "TESTED: " PROOFS=good ACCEPT=
expect "what can't be decided fails" fail "UNKNOWN: " PROOFS=unknown
expect "unless it is accepted" pass "2 tests, 0 failures" PROOFS=unknown ACCEPT=UNKNOWN
expect "accepting UNKNOWN doesn't accept a broken rule" fail "BROKEN: " PROOFS=broken ACCEPT=UNKNOWN
expect "two rules with the same id" fail "2 tests, 1 failure" PROOFS=good HOLDSUP_BIN="$dir/twice$exe"
expect "the usual layout passes" pass "3 tests, 0 failures" PROOFS=test

# `check_contracts` defines tests. Where ExUnit wouldn't run them, it has to fail.
printf '#!/bin/sh\necho too deep >&2\nkill -ABRT $$\n' > "$dir/dies"
chmod +x "$dir/dies"
[ -n "$exe" ] || expect "an engine that crashes fails" fail "holdsup stopped without a result" PROOFS=good HOLDSUP_BIN="$dir/dies"
printf 'defmodule OtherTest do\n  use ExUnit.Case\n  test "other", do: assert true\nend\n' > "$dir/project/test/other_test.exs"
mv "$dir/project/test/contracts_test.exs" "$dir/"
call='check_contracts([System.fetch_env!("PROOFS")])'
plain() {
  printf '%s\n' "defmodule PlainTest do" "$2" "import Holdsup.Testing" "$3" "end" > "$dir/project/test/plain_test.exs"
  expect "$1: a broken rule fails" fail "$4" PROOFS=broken
}
case_="use ExUnit.Case"
plain "in a describe block" "$case_" "describe \"contracts\" do $call end" "BROKEN: "
plain "inside a test" "$case_" "test \"contracts\" do $call end" "cannot invoke def/2 inside function/macro"
plain "inside setup_all" "$case_" "setup_all do $call; :ok end; test \"other\", do: assert true" "cannot invoke def/2 inside function/macro"
plain "inside a function" "$case_" "def contracts, do: $call; test \"other\", do: assert true" "cannot invoke def/2 inside function/macro"
plain "in a module that is no test" "" "$call" "undefined function test/2"
plain "in a module that only imports ExUnit" "import ExUnit.Case" "$call" "cannot define test"
rm "$dir/project/test/plain_test.exs" "$dir/project/test/other_test.exs"
mv "$dir/contracts_test.exs" "$dir/project/test/"

sed 's/max(0, price - off)/price - off/' "$here/project/lib/shop.ex" > "$dir/project/lib/shop.ex"
expect "changed code is checked again" fail "BROKEN: " PROOFS=test
for d in good broken; do
  mkdir -p "$dir/project/two/$d"
  sed 's/^defmodule .* do/defmodule Two.Shop do/' "$here/project/$d/shop.ex" > "$dir/project/two/$d/two.ex"
  { echo 'Code.require_file("two.ex", __DIR__)'; sed 's/&[A-Za-z]*\.Shop/\&Two.Shop/' "$here/project/$d/shop_proof.exs"; } > "$dir/project/two/$d/two_proof.exs"
done
# Each proof file has a process of its own, so the good folder can't stand in for the broken one.
expect "two folders with a module of one name are each judged by their own" fail "BROKEN: Two.Shop.discounted(price: 0, off: 1) returned -1" PROOFS=two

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
