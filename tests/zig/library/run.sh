#!/bin/sh
# Uses the package from its folder in a project with `zig build test`.
set -eu
lang=zig
here=$(cd "$(dirname "$0")" && pwd)
. "$here/../../library.sh"
need zig
export ZIG_GLOBAL_CACHE_DIR="$dir/cache"

cp -r "$here/project/." "$dir/project"
cp -r "$root/frontends/zig" "$dir/source"
tests() { zig build test --summary all --color off; }
(cd "$dir/project" && PROOFS=good tests) > "$dir/log" 2>&1 || { cat "$dir/log"; exit 1; }

# There is one test for all rules, so the text is about the one that fails.
cases "1/1 tests passed" "BROKEN: discounted(price: 0, off: 1) returned -1" "bad/shop.proof.zig"
expect "the rule is named" fail "broken/shop.proof.zig#discounted/never-negative" PROOFS=broken
expect "tested is not proven" fail "TESTED: " PROOFS=good ACCEPT=
expect "what can't be decided fails" fail "UNKNOWN: " PROOFS=unknown
expect "unless it is accepted" pass "1/1 tests passed" PROOFS=unknown ACCEPT=UNKNOWN
expect "accepting UNKNOWN doesn't accept a broken rule" fail "BROKEN: " PROOFS=broken ACCEPT=UNKNOWN
fake failed '{"schema": 1, "errors": [], "results": [{"id": "a#b/x", "ok": false, "message": "the first"}, {"id": "a#b/x", "ok": false, "message": "the second"}]}'
expect "of two rules with the same id, the first is shown" fail "the first" PROOFS=good HOLDSUP_BIN="$dir/failed$exe"
expect "and the second" fail "the second" PROOFS=good HOLDSUP_BIN="$dir/failed$exe"
expect "the usual layout passes" pass "1/1 tests passed" PROOFS=src
for f in good src; do sed 's/@max(0, price - off)/price - off/' "$here/project/$f/shop.zig" > "$dir/project/$f/shop.zig"; done
expect "changed code is checked again" fail "BROKEN: " PROOFS=good
expect "changed code of the project is checked again" fail "BROKEN: " PROOFS=src

# Code can come from any folder, also from one that other tools use for what they make, or from outside the project.
mkdir "$dir/elsewhere" "$dir/project/deps"
ln -s "$dir/elsewhere" "$dir/project/linked"
for f in deps linked; do
  mkdir "$dir/project/of-$f"
  sed "s|@import(\"shop.zig\")|@import(\"../$f/shop.zig\")|" "$here/project/good/shop.proof.zig" > "$dir/project/of-$f/shop.proof.zig"
  cp "$here/project/good/shop.zig" "$dir/project/$f/shop.zig"
  expect "code in a folder called $f" pass "1/1 tests passed" PROOFS="of-$f"
  cp "$here/project/broken/shop.zig" "$dir/project/$f/shop.zig"
  expect "code that changed in a folder called $f" fail "BROKEN: " PROOFS="of-$f"
done

# Two checks of one project at the same time make their programs in the same folder.
cp "$here/project/good/shop.zig" "$dir/project/good/shop.zig"
for i in 1 2 3 4 5; do
  for f in good broken; do
    (cd "$dir/project"; code=0; "$HOLDSUP_BIN" check "$f" > "$dir/$f.out" 2>&1 || code=$?; echo "exit $code" >> "$dir/$f.out") &
  done
  wait
  grep -q "^3 tested" "$dir/good.out" && grep -q "^exit 2" "$dir/good.out" && grep -q "^1 broken, 2 tested" "$dir/broken.out" && grep -q "^exit 1" "$dir/broken.out" ||
    { echo "WRONG: $lang: two checks at the same time"; cat "$dir/good.out" "$dir/broken.out"; exit 1; }
done
echo "ok: $lang: two checks at the same time"

# In a container, a user can be one that the system doesn't know, whose home folder can't be written.
cp -r "$here/project/good" "$dir/homeless"
tests() { cd "$dir/homeless" && env -u ZIG_GLOBAL_CACHE_DIR HOME="$dir/nowhere" "$HOLDSUP_BIN" check --accept TESTED; }
expect "no home folder" pass "3 tested" PROOFS=.
# Windows knows the folder without a variable.
{ [ -n "$exe" ] || [ -d "$dir/homeless/.holdsup/home" ]; } && [ ! -e "$dir/nowhere" ] || { echo "WRONG: $lang: it was not without a home folder"; exit 1; }
