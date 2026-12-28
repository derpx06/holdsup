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
# Haskell's package server sometimes has lists of packages that don't fit together for a while.
update() { cabal update || { sleep 60; cabal update; } || { sleep 120; cabal update; }; }
# The download too: cabal names only the last mirror it tried, and the last one can be one that refuses everything.
build() { cabal build -j1 --enable-tests all || { sleep 60; cabal build -j1 --enable-tests all; } || { sleep 120; cabal build -j1 --enable-tests all; }; }
run_cabal() { cabal "$@" -j1 --test-show-details=direct; }
(cd "$dir/source" && cabal check $ignore && cd "$dir/project" && { cabal build --offline -j1 --enable-tests all || { update && build; }; }) > "$dir/log" 2>&1 || { cat "$dir/log"; exit 1; }

tests() { run_cabal test --offline shop:contracts; }
# On Windows, that would be two folders for GHC.
[ -z "$exe" ] || odd="odd \$(touch pwned) '& -x"
cases "3 examples, 0 failures" "BROKEN: discounted(price: 0, off: 1) returned -1" "bad/ShopProof.hs"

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
split=$([ -n "$exe" ] && echo 'two;folders' || echo 'two:folders')
cp -r "$dir/project/good" "$dir/project/$split"
expect "a folder that GHC would split is an error" fail "GHC can't look for modules in a folder with" PROOFS="$split"

. "$here/../../kotlin/library/windows.sh"
# Without a backslash: Git's shell on Windows passes on two for one.
bar='(/= toEnum 124)'
ask="let { engine line = windowsEngine (takeWhile $bar line) (drop 1 (dropWhile $bar line)) >>= putStrLn . (\"engine: \" ++) . either id id } in System.Environment.getEnv \"WINDOWS\" >>= mapM_ engine . lines"
(tests() { windows ghc -package process -package directory -i"$dir/source" "$dir/source/Holdsup/Testing.hs" -e "$ask"; }; expect "on Windows, only holdsup.exe would be started" pass "" PROOFS=good)
expect "each rule is named" pass "good/ShopProof.hs#discounted/never-negative" PROOFS=good
# Not empty: on Windows, Haskell doesn't tell such a variable from one that isn't there.
expect "tested is not proven" fail "TESTED: " PROOFS=good ACCEPT=" "
expect "what can't be decided fails" fail "UNKNOWN: " PROOFS=unknown
expect "unless it is accepted" pass "2 examples, 0 failures" PROOFS=unknown ACCEPT=UNKNOWN
expect "accepting UNKNOWN doesn't accept a broken rule" fail "BROKEN: " PROOFS=broken ACCEPT=UNKNOWN
expect "one broken rule of two with the same id fails" fail "a#b/x-0: one" PROOFS=good HOLDSUP_BIN="$dir/twice$exe"
fake same '{"schema": 1, "errors": [], "results": [{"id": "a#b/x", "ok": true, "message": "fine"}, {"id": "a#b/x", "ok": true, "message": "fine"}]}'
expect "two rules with the same id are two tests" pass "2 examples, 0 failures" PROOFS=good HOLDSUP_BIN="$dir/same$exe"
expect "the usual layout passes" pass "3 examples, 0 failures" PROOFS=test
cp "$dir/project/broken/Shop.hs" "$dir/project/good/Shop.hs"
sed 's/max 0 (price - off)/price - off/' "$here/project/src/Prices.hs" > "$dir/project/src/Prices.hs"
expect "changed code is checked again" fail "BROKEN: " PROOFS=good
expect "changed code of the package is checked again" fail "BROKEN: " PROOFS=test


# Programs that never look at what the rules say.
printf '#!/bin/sh\necho too deep >&2\nkill -ABRT $$\n' > "$dir/dies"
chmod +x "$dir/dies"
cp "$here/project/good/Shop.hs" "$dir/project/good/Shop.hs"
tests() { run_cabal test --offline shop:plain; }
plain() {
  { printf 'module Main where\nimport Holdsup.Testing\nimport System.Environment (getEnv)\nmain :: IO ()\n'; printf '%s\n' "$2"; } > "$dir/project/test/Plain.hs"
  expect "$1: every rule passes" pass "1 of 1 test suites" PROOFS=good
  expect "$1: a broken rule fails" fail "BROKEN: discounted(price: 0, off: 1) returned -1" PROOFS=broken
  [ -n "$exe" ] || expect "$1: an engine that crashes fails" fail "holdsup stopped without a result: too deep" PROOFS=good HOLDSUP_BIN="$dir/dies"
}
rules='getEnv "PROOFS" >>= \proofs -> checkContracts [proofs]'
plain "the result is ignored" "main = ($rules) >> pure ()"
plain "the rules are never verified" "main = ($rules) >>= \\rules -> let checks = map verify rules in length checks \`seq\` pure ()"
plain "only the last rule is looked at" "main = ($rules) >>= verify . last"
printf 'module Main where\nimport Control.Exception\nimport Holdsup.Testing\nimport System.Environment (getEnv)\nmain :: IO ()\nmain = () <$ (try (%s) :: IO (Either IOException [Rule]))\n' "$rules" > "$dir/project/test/Plain.hs"
expect "an exception that nobody reads says what is broken" pass "BROKEN: discounted(price: 0, off: 1) returned -1" PROOFS=broken
cp "$here/project/test/Plain.hs" "$dir/project/test/Plain.hs"
cp "$dir/project/broken/Shop.hs" "$dir/project/good/Shop.hs"

lang="haskell (without hspec)"
tests() { run_cabal test --offline shop:plain; }
expect "a broken rule fails" fail "BROKEN: " PROOFS=broken
cp "$here/project/good/Shop.hs" "$dir/project/good/Shop.hs"
expect "every rule passes" pass "1 of 1 test suites" PROOFS=good
cp "$here/project/good/Shop.hs" "$dir/project/Shop.hs"
expect "two files for one module fail" fail "there are two files for one module" PROOFS=broken
