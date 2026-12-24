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
mkdir "$dir/engine"
cp "$root/frontends/ocaml/holdsup.ml" "$dir/engine/"
cat > "$dir/engine/engine.ml" <<'END'
let () =
  let ask line =
    match String.split_on_char '|' line with
    | [ set; path ] -> print_endline ("engine: " ^ try Holdsup.windows_engine set path with Failure message -> message)
    | _ -> assert false
  in
  List.iter ask (String.split_on_char '\n' (Sys.getenv "WINDOWS"))
END
(tests() { cd "$dir/engine" && ocamlfind ocamlopt -w -a -package unix,str -linkpkg holdsup.ml engine.ml -o engine && windows ./engine; }; expect "on Windows, only holdsup.exe would be started" pass "" PROOFS=good)
mkdir "$dir/project/elsewhere"
cp "$dir/project/good/"* "$dir/project/elsewhere/"
echo 'let () = Holdsup.(contract "f" (fun c -> call c Show.int (fun () -> 1) |> ensures "one" (fun r -> r = 1)))' > "$dir/project/elsewhere/more.ml"
expect "a contract in another file is an error" fail "contracts belong in files called *_proof.ml" PROOFS=elsewhere
expect "each rule is named" pass "good/shop_proof.ml#discounted" PROOFS=good
expect "a remembered pass is not shown again" pass "3 tests run" PROOFS=good
# Not an empty text: on Windows, that is no variable for the program, which then accepts what it does by default.
expect "tested is not proven" fail "TESTED: " PROOFS=good ACCEPT=" "
expect "what can't be decided fails" fail "UNKNOWN: " PROOFS=unknown
expect "unless it is accepted" pass "2 tests run" PROOFS=unknown ACCEPT=UNKNOWN
expect "accepting UNKNOWN doesn't accept a broken rule" fail "BROKEN: " PROOFS=broken ACCEPT="TESTED UNKNOWN"
expect "one broken rule of two with the same id fails" fail "a#b/x-0: one" PROOFS=good HOLDSUP_BIN="$dir/twice$exe"
fake same '{"schema": 1, "errors": [], "results": [{"id": "a#b/x", "ok": true, "message": "fine"}, {"id": "a#b/x", "ok": true, "message": "fine"}]}'
expect "two rules with the same id are two tests" pass "2 tests run" PROOFS=good HOLDSUP_BIN="$dir/same$exe"
expect "code of the project's library passes" pass "3 tests run" PROOFS=contracts

# Programs that never look at what the rules say.
printf '#!/bin/sh\necho too deep >&2\nkill -ABRT $$\n' > "$dir/dies"
chmod +x "$dir/dies"
mkdir "$dir/plain"
echo '(test (name plain) (deps (universe)) (libraries holdsup alcotest))' > "$dir/plain/dune"
rules='Holdsup.check_contracts [ Sys.getenv "PROOFS" ]'
tests() { alone dune-project src && cp -r "$dir/plain" test && dune test --display short; }
plain() {
  echo "$2" > "$dir/plain/plain.ml"
  expect "$1: every rule passes" pass "" PROOFS=good
  expect "$1: a broken rule fails" fail "BROKEN: discounted(price: 0, off: 1) returned -1" PROOFS=broken
  [ -n "$exe" ] || expect "$1: an engine that crashes fails" fail "holdsup stopped without a result: too deep" PROOFS=good HOLDSUP_BIN="$dir/dies"
}
plain "the result is ignored" "let _ = $rules"
plain "a test ignores the result" "let () = Alcotest.run \"contracts\" [ (\"rules\", [ Alcotest.test_case \"contracts\" \`Quick (fun () -> ignore ($rules)) ]) ]"
plain "a test that is true for any rules" "let () = assert ($rules <> [])"
plain "only the last rule is looked at" "let () = snd (List.hd (List.rev ($rules))) ()"
echo "let () = try ignore ($rules) with _ -> ()" > "$dir/plain/plain.ml"
expect "an exception that nobody reads says what is broken" pass "BROKEN: discounted(price: 0, off: 1) returned -1" PROOFS=broken
tests() { alone dune-project src test && dune test --display short; }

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
