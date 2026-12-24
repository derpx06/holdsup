#!/bin/sh
# Uses the package from its folder in a project with package:test, which is downloaded.
set -eu
lang=dart
here=$(cd "$(dirname "$0")" && pwd)
. "$here/../../library.sh"
need dart

cp -r "$here/project/." "$dir/project"
cp -r "$root/frontends/dart" "$dir/source"
(cd "$dir/source" && dart pub get && dart analyze --fatal-infos lib/testing.dart && cd "$dir/project" && dart pub get) > "$dir/log" 2>&1 || { cat "$dir/log"; exit 1; }

# On GitHub, it would print something else.
tests() { dart test --no-color --reporter expanded; }
cases "+3: All tests passed" "BROKEN: discounted(price: 0, off: 1) returned -1" "bad/shop_proof.dart:1:1"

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
cat > "$dir/project/engine.dart" <<'END'
import 'dart:io';
import 'package:holdsup/src/engine.dart';

void main() {
  for (final line in Platform.environment['WINDOWS']!.split('\n')) {
    final [set, path] = line.split('|');
    try {
      print('engine: ${windowsEngine(set, path)}');
    } on ArgumentError catch (e) {
      print('engine: ${e.message}');
    }
  }
}
END
(tests() { windows dart run engine.dart; }; expect "on Windows, only holdsup.exe would be started" pass "" PROOFS=good)
expect "each rule is named" pass "good/shop_proof.dart#discounted/never-negative" PROOFS=good
expect "tested is not proven" fail "TESTED: " PROOFS=good ACCEPT=
expect "what can't be decided fails" fail "UNKNOWN: " PROOFS=unknown
expect "unless it is accepted" pass "+2: All tests passed" PROOFS=unknown ACCEPT=UNKNOWN
expect "accepting UNKNOWN doesn't accept a broken rule" fail "BROKEN: " PROOFS=broken ACCEPT=UNKNOWN
expect "one broken rule of two with the same id fails" fail "a#b/x-0: one" PROOFS=good HOLDSUP_BIN="$dir/twice$exe"
fake same '{"schema": 1, "errors": [], "results": [{"id": "a#b/x", "ok": true, "message": "fine"}, {"id": "a#b/x", "ok": true, "message": "fine"}]}'
expect "two rules with the same id are two tests" pass "+2: All tests passed" PROOFS=good HOLDSUP_BIN="$dir/same$exe"
expect "a proof of the package's own code" pass "+3: All tests passed" PROOFS=test

# Tests that never look at what the rules say.
printf '#!/bin/sh\necho too deep >&2\nkill -ABRT $$\n' > "$dir/dies"
chmod +x "$dir/dies"
cp "$dir/project/test/contracts_test.dart" "$dir/"
plain() {
  printf "import 'dart:io';\nimport 'package:holdsup/testing.dart';\nimport 'package:test/test.dart';\nvoid main() {\n%s\n}\n" "$2" > "$dir/project/test/contracts_test.dart"
  expect "$1: every rule passes" pass "All tests passed" PROOFS=good
  expect "$1: a broken rule fails" fail "BROKEN: discounted(price: 0, off: 1) returned -1" PROOFS=broken
  [ -n "$exe" ] || expect "$1: an engine that crashes fails" fail "holdsup stopped without a result: too deep" PROOFS=good HOLDSUP_BIN="$dir/dies"
}
rules="checkContracts([Platform.environment['PROOFS']!])"
other="test('other', () {});"
plain "the result is ignored" "test('contracts', () => $rules);"
plain "a test that is true for any rules" "test('contracts', () { expect($rules, isNotEmpty); });"
plain "an iterable that nobody runs" "test('contracts', () { $rules.map((rule) => rule.verify()); });"
plain "outside of a test" "$rules; $other"
plain "in setUpAll" "setUpAll(() => $rules); $other"
plain "in tearDownAll" "tearDownAll(() => $rules); $other"
printf "import 'dart:io';\nimport 'package:holdsup/testing.dart';\nimport 'package:test/test.dart';\nvoid main() => test('contracts', () async { Future(() => %s).ignore(); await Future(() {}); });\n" "$rules" > "$dir/project/test/contracts_test.dart"
expect "a task whose exception nobody reads says what is broken" pass "BROKEN: discounted(price: 0, off: 1) returned -1" PROOFS=broken
cp "$dir/contracts_test.dart" "$dir/project/test/"

for f in good lib; do cp "$dir/project/broken/shop.dart" "$dir/project/$f/shop.dart"; done
expect "changed code is checked again" fail "BROKEN: " PROOFS=good
expect "changed code of the package is checked again" fail "BROKEN: " PROOFS=test

# Code that needs other packages: one from a folder next to the project, and one that is downloaded.
mkdir -p "$dir/prices/lib" "$dir/project/packaged"
printf 'name: prices\nenvironment:\n  sdk: ^3.0.0\n' > "$dir/prices/pubspec.yaml"
echo 'int lowest = 0;' > "$dir/prices/lib/prices.dart"
printf 'dependencies:\n  collection: ^1.17.0\n  prices:\n    path: ../prices\n' >> "$dir/project/pubspec.yaml"
cat > "$dir/project/packaged/shop.dart" <<'END'
import 'package:collection/collection.dart';
import 'package:prices/prices.dart';

int discounted(int price, int off) => [lowest, price - off].max;
END
cp "$here/project/good/shop_proof.dart" "$dir/project/packaged/"
(cd "$dir/project" && dart pub get) > "$dir/log" 2>&1 || { cat "$dir/log"; exit 1; }
expect "code that needs packages passes" pass "+3: All tests passed" PROOFS=packaged
echo 'int lowest = -1;' > "$dir/prices/lib/prices.dart"
expect "changed code of a package is checked again" fail "BROKEN: " PROOFS=packaged
