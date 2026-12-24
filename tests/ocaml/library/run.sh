#!/bin/sh
# Builds the package, installs it, and uses it in a project with dune and alcotest, which has to be installed.
set -eu
lang=ocaml
here=$(cd "$(dirname "$0")" && pwd)
. "$here/../../library.sh"
. "$here/../../kotlin/library/alone.sh"
need ocamlopt dune ocamlfind
ocamlfind query alcotest > /dev/null 2>&1 || { echo "SKIPPED: the OCaml library alcotest is not installed" >&2; exit 77; }
# Dune has a cache for the whole machine, too, which this test would only fill.
export DUNE_CACHE=disabled

cp -r "$here/project/." "$dir/project"
cp -r "$root/frontends/ocaml" "$dir/source"
export OCAMLPATH="$dir/installed/lib${OCAMLPATH:+$sep$OCAMLPATH}"
if [ -n "$exe" ]; then
  # Git's own `cygpath`, which comes first, doesn't know where the libraries of OCaml's C compiler are.
  gcc=$(dirname "$(command -v x86_64-w64-mingw32-gcc)")
  dune() { PATH=$gcc:$PATH command dune "$@"; }
  ocamlfind() { PATH=$gcc:$PATH command ocamlfind "$@"; }
fi
tests() { alone dune-project src test && dune test --display short; }
(
  cd "$dir/source"
  dune build -p holdsup @install
  dune install -p holdsup --prefix "$dir/installed" --libdir "$dir/installed/lib"
  export PROOFS=good
  alone dune-project src test
  dune build
) > "$dir/log" 2>&1 || { cat "$dir/log"; exit 1; }

# Alcotest cuts long names, and writes more about a failure to a file.
cases "3 tests run" "BROKEN: discounted(price: 0, off: 1) returned -1" "bad/shop_proof.ml"
expect "each rule is named" pass "good/shop_proof.ml#discounted" PROOFS=good
expect "a remembered pass is not shown again" pass "3 tests run" PROOFS=good
expect "tested is not proven" fail "TESTED: " PROOFS=good ACCEPT=
expect "what can't be decided fails" fail "UNKNOWN: " PROOFS=unknown
expect "unless it is accepted" pass "2 tests run" PROOFS=unknown ACCEPT=UNKNOWN
expect "accepting UNKNOWN doesn't accept a broken rule" fail "BROKEN: " PROOFS=broken ACCEPT="TESTED UNKNOWN"
expect "two rules with the same id" fail "2 tests run" PROOFS=good HOLDSUP_BIN="$dir/twice$exe"
expect "code of the project's library passes" pass "3 tests run" PROOFS=contracts
sed 's/max 0 (price - off)/price - off/' "$here/project/src/price.ml" > "$dir/project/src/price.ml"
expect "changed code is checked again" fail "BROKEN: " PROOFS=contracts

# Two checks of one project at the same time make their programs in the same folder.
mkdir "$dir/both"
cp "$here/project/good/shop.ml" "$dir/both/"
cp "$here/project/good/shop_proof.ml" "$dir/both/good_proof.ml"
sed 's/result >= 0/result >= 1/' "$here/project/good/shop_proof.ml" > "$dir/both/broken_proof.ml"
for i in 1 2 3 4 5; do
  for f in good broken; do
    (cd "$dir/both"; code=0; "$HOLDSUP_BIN" check "${f}_proof.ml" > "$dir/$f.out" 2>&1 || code=$?; echo "exit $code" >> "$dir/$f.out") &
  done
  wait
  grep -q "^3 tested" "$dir/good.out" && grep -q "^exit 2" "$dir/good.out" && grep -q "^1 broken, 2 tested" "$dir/broken.out" && grep -q "^exit 1" "$dir/broken.out" ||
    { echo "WRONG: $lang: two checks at the same time"; cat "$dir/good.out" "$dir/broken.out"; exit 1; }
done
echo "ok: $lang: two checks at the same time"

# Code that needs a package. alcotest brings some of other people along.
mkdir "$dir/prices" "$dir/project/needs"
printf '(lang dune 3.0)\n(package (name prices))\n' > "$dir/prices/dune-project"
echo '(library (public_name prices))' > "$dir/prices/dune"
sed 's/max 0/max (Prices.lowest ())/' "$here/project/good/shop.ml" > "$dir/project/needs/shop.ml"
cp "$here/project/good/shop_proof.ml" "$dir/project/needs/"
prices() {
  echo "let lowest () = $1" > "$dir/prices/prices.ml"
  (cd "$dir/prices" && dune build -p prices @install && dune install -p prices --prefix "$dir/installed" --libdir "$dir/installed/lib") > "$dir/log" 2>&1 || { cat "$dir/log"; exit 1; }
}
prices 0
expect "code that needs a package fails without it" fail "Unbound module" PROOFS=needs
expect "code that needs a package passes" pass "3 tests run" PROOFS=needs HOLDSUP_PACKAGES=prices
expect "several packages, and holdsup itself" pass "3 tests run" PROOFS=needs HOLDSUP_PACKAGES="holdsup prices, alcotest"
expect "a package that is not installed" fail "nosuch" PROOFS=needs HOLDSUP_PACKAGES=prices,nosuch
expect "something else than a name of a package" fail "can't be the name of a package" PROOFS=needs HOLDSUP_PACKAGES="prices -pp"
expect "or a path" fail "can't be the name of a package" PROOFS=needs HOLDSUP_PACKAGES="../prices"
prices "(-1)"
expect "changed code of a package is checked again" fail "BROKEN: " PROOFS=needs HOLDSUP_PACKAGES=prices
