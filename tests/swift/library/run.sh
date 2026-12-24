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
cp "$dir/project/Tests/ShopTests/ContractsTest.swift" "$dir/"
cat > "$dir/project/Tests/ShopTests/ContractsTest.swift" <<'END'
import Foundation
@testable import HoldsupTesting
import Testing

@Test func engines() {
    for line in ProcessInfo.processInfo.environment["WINDOWS"]!.split(separator: "\n") {
        let parts = line.split(separator: "|", omittingEmptySubsequences: false).map(String.init)
        do { print("engine: \(try windowsEngine(parts[0], parts[1]))") } catch { print("engine: \(error)") }
    }
}
END
engines() { alone Package.swift Sources Tests Contracts && swift test -j 2 --disable-sandbox; }
(tests() { windows engines; }; expect "on Windows, only holdsup.exe would be started" pass "" PROOFS=good)
cp "$dir/ContractsTest.swift" "$dir/project/Tests/ShopTests/"
expect "each rule is named" pass "good/Shop.proof.swift#discounted/never-negative" PROOFS=good
expect "tested is not proven" fail "TESTED: " PROOFS=good ACCEPT=
expect "what can't be decided fails" fail "UNKNOWN: " PROOFS=unknown
expect "unless it is accepted" pass "with 2 test cases passed" PROOFS=unknown ACCEPT=UNKNOWN
expect "accepting UNKNOWN doesn't accept a broken rule" fail "BROKEN: " PROOFS=broken ACCEPT=UNKNOWN
expect "one broken rule of two with the same id fails" fail "a#b/x-0: one" PROOFS=good HOLDSUP_BIN="$dir/twice$exe"
fake same '{"schema": 1, "errors": [], "results": [{"id": "a#b/x", "ok": true, "message": "fine"}, {"id": "a#b/x", "ok": true, "message": "fine"}]}'
expect "two rules with the same id are two tests" pass "with 2 test cases passed" PROOFS=good HOLDSUP_BIN="$dir/same$exe"
expect "the usual layout passes" pass "with 3 test cases passed" PROOFS=Contracts

# Tests that never look at what the rules say.
printf '#!/bin/sh\necho too deep >&2\nkill -ABRT $$\n' > "$dir/dies"
chmod +x "$dir/dies"
cp "$dir/project/Tests/ShopTests/ContractsTest.swift" "$dir/"
rules='checkContracts([ProcessInfo.processInfo.environment["PROOFS"]!])'
plain() {
  printf 'import Foundation\nimport HoldsupTesting\nimport Testing\nimport XCTest\n%s\n' "$2" > "$dir/project/Tests/ShopTests/ContractsTest.swift"
  expect "$1: every rule passes" pass "passed" PROOFS=good
  expect "$1: a broken rule fails" fail "BROKEN: discounted(price: 0, off: 1) returned -1" PROOFS=broken
  [ -n "$exe" ] || expect "$1: an engine that crashes fails" fail "holdsup stopped without a result: too deep" PROOFS=good HOLDSUP_BIN="$dir/dies"
}
plain "the result is ignored" "@Test func contracts() throws { try $rules }"
plain "a test that is true for any rules" "@Test func contracts() throws { #expect(try !$rules.isEmpty) }"
plain "a test for each rule that doesn't look at it" "@Test(arguments: try $rules) func contract(rule: Rule) {}"
plain "XCTest" "final class ContractsTest: XCTestCase { func testContracts() throws { try $rules } }"
plain "in setUp of XCTest" "final class ContractsTest: XCTestCase { override func setUpWithError() throws { try $rules }; func testOther() {} }"
printf 'import Foundation\nimport HoldsupTesting\nimport Testing\n@Test func contracts() async { let check = Task { try %s }; _ = await check.result }\n' "$rules" > "$dir/project/Tests/ShopTests/ContractsTest.swift"
expect "a task whose exception nobody reads says what is broken" pass "BROKEN: discounted(price: 0, off: 1) returned -1" PROOFS=broken
cp "$dir/ContractsTest.swift" "$dir/project/Tests/ShopTests/"

sed 's/max(0, price - off)/price - off/' "$here/project/Sources/Shop/InShop.swift" > "$dir/project/Sources/Shop/InShop.swift"
expect "changed code is checked again" fail "BROKEN: " PROOFS=Contracts

# In a container, a user can be one that the system doesn't know, whose home folder can't be written.
cp -r "$here/project/good" "$dir/homeless"
tests() { cd "$dir/homeless" && HOME="$dir/nowhere" "$HOLDSUP_BIN" check --accept TESTED; }
expect "no home folder" pass "3 tested" PROOFS=.
# Windows knows the folder without a variable.
{ [ -n "$exe" ] || [ -d "$dir/homeless/.holdsup/home" ]; } && [ ! -e "$dir/nowhere" ] || { echo "WRONG: $lang: it was not without a home folder"; exit 1; }
