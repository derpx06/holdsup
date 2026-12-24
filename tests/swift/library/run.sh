#!/bin/sh
# Uses the package from its folder in a package with Swift Testing.
set -eu
lang=swift
here=$(cd "$(dirname "$0")" && pwd)
. "$here/../../library.sh"
. "$here/../../kotlin/library/alone.sh"
need swift swiftc

cp -r "$here/project/." "$dir/project"
cp -r "$root/frontends/swift" "$dir/source"
tests() {
  alone Package.swift Sources Tests Contracts || return 1
  swift test -j 2 --disable-sandbox > "$dir/said" 2>&1 && code=0 || code=$?
  cat "$dir/said"
  # Apple's version names each case, but doesn't say how many there were.
  [ $code != 0 ] || grep -q "test cases" "$dir/said" || echo "with $(grep -c "Passing 1 argument rule → " "$dir/said") test cases passed"
  return $code
}
(export PROOFS=good && alone Package.swift Sources Tests Contracts && swift build -j 2 --build-tests) > "$dir/log" 2>&1 || { cat "$dir/log"; exit 1; }

cases "with 3 test cases passed" "BROKEN: discounted(price: 0, off: 1) returned -1" "bad/Shop.proof.swift"
expect "each rule is named" pass "good/Shop.proof.swift#discounted/never-negative" PROOFS=good
expect "tested is not proven" fail "TESTED: " PROOFS=good ACCEPT=
expect "what can't be decided fails" fail "UNKNOWN: " PROOFS=unknown
expect "unless it is accepted" pass "with 2 test cases passed" PROOFS=unknown ACCEPT=UNKNOWN
expect "accepting UNKNOWN doesn't accept a broken rule" fail "BROKEN: " PROOFS=broken ACCEPT=UNKNOWN
expect "two rules with the same id" fail "with 2 test cases failed" PROOFS=good HOLDSUP_BIN="$dir/twice$exe"
expect "the usual layout passes" pass "with 3 test cases passed" PROOFS=Contracts
sed 's/max(0, price - off)/price - off/' "$here/project/Sources/Shop/InShop.swift" > "$dir/project/Sources/Shop/InShop.swift"
expect "changed code is checked again" fail "BROKEN: " PROOFS=Contracts

# In a container, a user can be one that the system doesn't know, whose home folder can't be written.
cp -r "$here/project/good" "$dir/homeless"
tests() { cd "$dir/homeless" && HOME="$dir/nowhere" "$HOLDSUP_BIN" check --accept TESTED; }
expect "no home folder" pass "3 tested" PROOFS=.
# Windows knows the folder without a variable.
{ [ -n "$exe" ] || [ -d "$dir/homeless/.holdsup/home" ]; } && [ ! -e "$dir/nowhere" ] || { echo "WRONG: $lang: it was not without a home folder"; exit 1; }
