#!/bin/sh
# Uses the package from its folder in a package with hspec and `cabal test`. hspec is downloaded once.
set -eu
lang=haskell
here=$(cd "$(dirname "$0")" && pwd)
. "$here/../../library.sh"
need ghc cabal

cp -r "$here/project/." "$dir/project"
cp -r "$root/frontends/haskell" "$dir/source"
# Older versions neither have this option nor this warning.
ignore=$(cabal check --help | grep -q -- --ignore && echo --ignore=missing-upper-bounds || true)
run_cabal() { cabal "$@" -j1 --test-show-details=direct; }
(cd "$dir/source" && cabal check $ignore && cd "$dir/project" && { cabal build --offline -j1 --enable-tests all || { cabal update && cabal build -j1 --enable-tests all; }; }) > "$dir/log" 2>&1 || { cat "$dir/log"; exit 1; }

tests() { run_cabal test --offline shop:contracts; }
cases "3 examples, 0 failures" "BROKEN: discounted(price: 0, off: 1) returned -1" "bad/ShopProof.hs"
expect "each rule is named" pass "good/ShopProof.hs#discounted/never-negative" PROOFS=good
expect "tested is not proven" fail "TESTED: " PROOFS=good ACCEPT=
expect "what can't be decided fails" fail "UNKNOWN: " PROOFS=unknown
expect "unless it is accepted" pass "2 examples, 0 failures" PROOFS=unknown ACCEPT=UNKNOWN
expect "accepting UNKNOWN doesn't accept a broken rule" fail "BROKEN: " PROOFS=broken ACCEPT=UNKNOWN
expect "two rules with the same id" fail "2 examples, 1 failure" PROOFS=good HOLDSUP_BIN="$dir/twice$exe"
expect "the usual layout passes" pass "3 examples, 0 failures" PROOFS=test
cp "$dir/project/broken/Shop.hs" "$dir/project/good/Shop.hs"
sed 's/max 0 (price - off)/price - off/' "$here/project/src/Prices.hs" > "$dir/project/src/Prices.hs"
expect "changed code is checked again" fail "BROKEN: " PROOFS=good
expect "changed code of the package is checked again" fail "BROKEN: " PROOFS=test

lang="haskell (without hspec)"
tests() { run_cabal test --offline shop:plain; }
expect "a broken rule fails" fail "BROKEN: " PROOFS=broken
cp "$here/project/good/Shop.hs" "$dir/project/good/Shop.hs"
expect "every rule passes" pass "1 of 1 test suites" PROOFS=good
cp "$here/project/good/Shop.hs" "$dir/project/Shop.hs"
expect "two files for one module fail" fail "there are two files for one module" PROOFS=broken
