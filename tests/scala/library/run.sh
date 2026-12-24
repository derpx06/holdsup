#!/bin/sh
# Builds the package, publishes it to a repository of its own, and uses it in a project with munit and sbt. sbt, Scala and munit are
# downloaded once.
set -eu
lang=scala
here=$(cd "$(dirname "$0")" && pwd)
. "$here/../../library.sh"
. "$here/../../kotlin/library/alone.sh"
need java scalac sbt

run_sbt() { sbt --batch --no-colors -Dsbt.ivy.home="$dir/ivy" -Dsbt.server.autostart=false -J-Xmx768m "$@" </dev/null; }
cp -r "$here/project/." "$dir/project"
cp -r "$root/frontends/scala" "$dir/source"
# A library that the code in `needs` uses.
mkdir "$dir/project/lib" "$dir/project/needs" "$dir/old"
printf 'package prices\n\ndef lowest = 0\n' > "$dir/prices.scala"
sed 's/= 0/= -1/' "$dir/prices.scala" > "$dir/old/prices.scala"
scalac -d "$dir/project/lib/prices.jar" "$dir/prices.scala"
scalac -d "$dir/old/prices.jar" "$dir/old/prices.scala"
sed 's/math.max(0,/math.max(prices.lowest,/' "$here/project/good/Shop.scala" > "$dir/project/needs/Shop.scala"
cp "$here/project/good/Shop.proof.scala" "$dir/project/needs/"
mkdir "$dir/source/project"
cp "$here/project/project/build.properties" "$dir/source/project/"
(cd "$dir/source" && run_sbt publishLocal) > "$dir/log" 2>&1 || { cat "$dir/log"; exit 1; }

tests() {
  alone build.sbt project lib src
  rm -rf "$dir/work/target/test-reports"
  if run_sbt test; then code=0; else code=1; fi
  # munit's output names only the tests that fail.
  grep -ho '<testcase [^>]*' target/test-reports/*.xml || true
  return $code
}
cases "Passed 3" "BROKEN: discounted(price: 0, off: 1) returned -1" "bad/Shop.proof.scala:1:"
expect "each rule is named" pass "good/Shop.proof.scala#discounted/never-negative" PROOFS=good
expect "tested is not proven" fail "TESTED: " PROOFS=good ACCEPT=
expect "what can't be decided fails" fail "UNKNOWN: " PROOFS=unknown
expect "unless it is accepted" pass "Passed 2" PROOFS=unknown ACCEPT=UNKNOWN
expect "accepting UNKNOWN doesn't accept a broken rule" fail "BROKEN: " PROOFS=broken ACCEPT=UNKNOWN
expect "two rules with the same id" fail "Total 2, Failed 1, Errors 0, Passed 1" PROOFS=good HOLDSUP_BIN="$dir/twice$exe"
for p in a b; do
  mkdir -p "$dir/project/both/$p"
  for f in Shop.scala Shop.proof.scala; do { echo "package $p"; cat "$here/project/good/$f"; } > "$dir/project/both/$p/$f"; done
done
expect "two packages have files with the same name" pass "both/b/Shop.proof.scala#discounted/never-negative" PROOFS=both

cp "$dir/project/broken/Shop.scala" "$dir/project/good/Shop.scala"
expect "changed code is checked again" fail "BROKEN: " PROOFS=good
main=src/main/scala/shop/Shop.scala
expect "the usual layout passes" pass "Passed 3" PROOFS=src/test/scala
sed 's/math.max(0, price - off)/price - off/' "$here/project/$main" > "$dir/project/$main"
expect "changed code in the usual layout is checked again" fail "BROKEN: " PROOFS=src/test/scala

expect "code that needs a library passes" pass "needs/Shop.proof.scala#discounted/never-negative" PROOFS=needs
expect "without its library, code can't be compiled" fail "Not found: prices" PROOFS=needs HOLDSUP_CLASSPATH=
expect "another version of the library is checked again" fail "BROKEN: " PROOFS=needs HOLDSUP_CLASSPATH="$dir/old/prices.jar"
scalac -d "$dir/old/own.jar" "$here/project/good/Shop.scala"
expect "an old jar file of the code itself doesn't hide the code" fail "BROKEN: " PROOFS=broken HOLDSUP_CLASSPATH="$dir/old/own.jar"
