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
expect "each rule is named" pass "good/shop_proof.dart#discounted/never-negative" PROOFS=good
expect "tested is not proven" fail "TESTED: " PROOFS=good ACCEPT=
expect "what can't be decided fails" fail "UNKNOWN: " PROOFS=unknown
expect "unless it is accepted" pass "+2: All tests passed" PROOFS=unknown ACCEPT=UNKNOWN
expect "accepting UNKNOWN doesn't accept a broken rule" fail "BROKEN: " PROOFS=broken ACCEPT=UNKNOWN
expect "two rules with the same id" fail "+1 -1: Some tests failed" PROOFS=good HOLDSUP_BIN="$dir/twice$exe"
expect "a proof of the package's own code" pass "+3: All tests passed" PROOFS=test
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
