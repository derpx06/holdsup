#!/bin/sh
# Builds the package, publishes it to a repository of its own, and uses it in a project with munit and sbt. sbt, Scala and munit are
# downloaded once.
set -eu
lang=scala
here=$(cd "$(dirname "$0")" && pwd)
. "$here/../../library.sh"
. "$here/../../kotlin/library/alone.sh"
need java scalac sbt

# On Windows, sbt can't always make its pipe. `forcestart` lets it go on without one.
run_sbt() { sbt --batch --no-colors -Dsbt.ivy.home="$dir/ivy" -Dsbt.server.autostart=false -Dsbt.server.forcestart=true -J-Xmx768m "$@" </dev/null; }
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
cat > "$dir/project/src/test/scala/EngineTest.scala" <<'END'
package holdsup

class EngineTest extends munit.FunSuite:
  test("engines") {
    for line <- sys.env("WINDOWS").linesIterator do
      val at = line.indexOf('|')
      println("engine: " + (try windowsEngine(line.take(at), line.drop(at + 1), m => throw AssertionError(m)) catch case e: AssertionError => e.getMessage))
  }
END
engines() { alone build.sbt project lib src && run_sbt "testOnly holdsup.EngineTest"; }
(tests() { windows engines; }; expect "on Windows, only holdsup.exe would be started" pass "" PROOFS=good)
rm "$dir/project/src/test/scala/EngineTest.scala"
expect "each rule is named" pass "good/Shop.proof.scala#discounted/never-negative" PROOFS=good
expect "tested is not proven" fail "TESTED: " PROOFS=good ACCEPT=
expect "what can't be decided fails" fail "UNKNOWN: " PROOFS=unknown
expect "unless it is accepted" pass "Passed 2" PROOFS=unknown ACCEPT=UNKNOWN
expect "accepting UNKNOWN doesn't accept a broken rule" fail "BROKEN: " PROOFS=broken ACCEPT=UNKNOWN
expect "one broken rule of two with the same id fails" fail "a#b/x-0: one" PROOFS=good HOLDSUP_BIN="$dir/twice$exe"
fake same '{"schema": 1, "errors": [], "results": [{"id": "a#b/x", "ok": true, "message": "fine"}, {"id": "a#b/x", "ok": true, "message": "fine"}]}'
expect "two rules with the same id are two tests" pass "Passed 2" PROOFS=good HOLDSUP_BIN="$dir/same$exe"

# Tests that never look at what the rules say.
printf '#!/bin/sh\necho too deep >&2\nkill -ABRT $$\n' > "$dir/dies"
chmod +x "$dir/dies"
cp "$dir/project/src/test/scala/ContractsTest.scala" "$dir/"
plain() {
  printf 'class ContractsTest extends munit.FunSuite:\n%s\n' "$2" > "$dir/project/src/test/scala/ContractsTest.scala"
  expect "$1: every rule passes" pass "Failed 0" PROOFS=good
  expect "$1: a broken rule fails" fail "BROKEN: discounted(price: 0, off: 1) returned -1" PROOFS=broken
  [ -n "$exe" ] || expect "$1: an engine that crashes fails" fail "holdsup stopped without a result: too deep" PROOFS=good HOLDSUP_BIN="$dir/dies"
}
rules='holdsup.checkContracts(Seq(sys.env("PROOFS")))'
other='  test("other")(())'
plain "the result is ignored" "  test(\"contracts\")($rules)"
plain "a test that is true for any rules" "  test(\"contracts\")(assert($rules.nonEmpty))"
plain "a view that nobody runs" "  test(\"contracts\")($rules.view.map(_.verify()))"
plain "outside of a test" "  $rules
$other"
plain "in beforeAll" "  override def beforeAll() = $rules
$other"
plain "in afterAll" "  override def afterAll() = $rules
$other"
cat > "$dir/project/src/test/scala/ContractsTest.scala" <<END
import java.util.concurrent.*
class ContractsTest extends munit.FunSuite:
  test("contracts") {
    val tasks = Executors.newSingleThreadExecutor()
    tasks.submit((() => { $rules; () }): Runnable)
    tasks.shutdown()
    tasks.awaitTermination(5, TimeUnit.MINUTES)
  }
END
expect "a task whose exception nobody reads says what is broken" pass "BROKEN: discounted(price: 0, off: 1) returned -1" PROOFS=broken
cp "$dir/ContractsTest.scala" "$dir/project/src/test/scala/"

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
cp -r "$here/project/good" "$dir/two${sep}folders"
(tests() { cd "$dir/two${sep}folders" && "$HOLDSUP_BIN" check --accept TESTED; }; expect "a folder that Java would split is an error" fail "Java can't run a program in a folder with \`$sep\` in its name" PROOFS=.)
