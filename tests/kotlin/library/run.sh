#!/bin/sh
# Builds the package, publishes it to a Maven repository of its own, and uses it in a project with JUnit 5 and Gradle. The Kotlin plugin
# and JUnit are downloaded once.
set -eu
lang=kotlin
here=$(cd "$(dirname "$0")" && pwd)
. "$here/../../library.sh"
. "$here/alone.sh"
need java kotlinc gradle

REPO=$dir/repo
GRADLE_USER_HOME=${GRADLE_USER_HOME:-$HOME/.gradle}
# Only for what Gradle prints: build.gradle.kts sets another encoding for the tests.
GRADLE_OPTS="${GRADLE_OPTS:-} -Dfile.encoding=UTF-8"
export REPO GRADLE_USER_HOME GRADLE_OPTS
run_gradle() {
  gradle --no-daemon --max-workers=2 --console=plain -Dorg.gradle.jvmargs="-Xmx768m -XX:MaxMetaspaceSize=512m" -Pkotlin.compiler.execution.strategy=in-process "$@"
}
fetch() { run_gradle --offline "$@" || run_gradle "$@"; }

cp -r "$here/project/." "$dir/project"
cp -r "$root/frontends/kotlin" "$dir/source"
# A library that the code in `needs` uses.
mkdir "$dir/project/libs" "$dir/project/needs" "$dir/old"
printf 'package prices\n\nfun lowest() = 0\n' > "$dir/prices.kt"
sed 's/= 0/= -1/' "$dir/prices.kt" > "$dir/old/prices.kt"
kotlinc -d "$dir/project/libs/prices.jar" "$dir/prices.kt"
kotlinc -d "$dir/old/prices.jar" "$dir/old/prices.kt"
{ echo 'import prices.lowest'; sed 's/maxOf(0,/maxOf(lowest(),/' "$here/project/good/Shop.kt"; } > "$dir/project/needs/Shop.kt"
cp "$here/project/good/Shop.proof.kt" "$dir/project/needs/"
(
  cd "$dir/source"
  fetch publishToMavenLocal -Dmaven.repo.local="$REPO"
  cd "$dir/project"
  export PROOFS=src
  alone build.gradle.kts settings.gradle.kts libs src
  fetch test
) > "$dir/log" 2>&1 || { cat "$dir/log"; exit 1; }

tests() { alone build.gradle.kts settings.gradle.kts libs src && run_gradle --offline test; }
cases "good/Shop.proof.kt#discounted/never-negative" "BROKEN: discounted(price: 0, off: 1) returned -1" "bad/Shop.proof.kt:1:"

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
kt=$dir/project/src/test/kotlin
cat > "$kt/EngineTest.kt" <<'END'
import org.junit.jupiter.api.Test

class EngineTest {
    // It is internal to the library.
    private val ask = Class.forName("holdsup.ContractsKt").methods.single { it.name.startsWith("windowsEngine") }

    @Test
    fun engines() = System.getenv("WINDOWS").lines().forEach {
        val (set, path) = it.split("|")
        val fail = { message: String -> throw AssertionError(message) }
        println("engine: " + try { ask(null, set, path, fail) } catch (e: java.lang.reflect.InvocationTargetException) { e.cause!!.message })
    }
}
END
engines() { alone build.gradle.kts settings.gradle.kts libs src && run_gradle --offline test --tests EngineTest; }
(tests() { windows engines; }; expect "on Windows, only holdsup.exe would be started" pass "" PROOFS=good)
rm "$kt/EngineTest.kt"
expect "tested is not proven" fail "TESTED: " PROOFS=good ACCEPT=
expect "what can't be decided fails" fail "UNKNOWN: " PROOFS=unknown
expect "unless it is accepted" pass "unknown/Shop.proof.kt#discounted/never-negative" PROOFS=unknown ACCEPT=UNKNOWN
expect "accepting UNKNOWN doesn't accept a broken rule" fail "BROKEN: " PROOFS=broken ACCEPT=UNKNOWN
expect "one broken rule of two with the same id fails" fail "a#b/x-0: one" PROOFS=good HOLDSUP_BIN="$dir/twice$exe"

# Tests that never look at a result. JUnit leaves out a test that returns something.
printf '#!/bin/sh\necho too deep >&2\nkill -ABRT $$\n' > "$dir/dies"
chmod +x "$dir/dies"
kt=$dir/project/src/test/kotlin
cp "$kt/ContractsTest.kt" "$dir/"
plain() {
  printf 'import holdsup.checkContracts\nimport org.junit.jupiter.api.*\nclass ContractsTest {\n%s\n}\n' "$2" > "$kt/ContractsTest.kt"
  expect "$1: every rule passes" pass "passed: good/Shop.proof.kt#discounted/never-negative" PROOFS=good
  expect "$1: a broken rule fails" fail "BROKEN: discounted(price: 0, off: 1) returned -1" PROOFS=broken
  [ -n "$exe" ] || expect "$1: an engine that crashes fails" fail "holdsup stopped without a result: too deep" PROOFS=good HOLDSUP_BIN="$dir/dies"
}
rules='checkContracts(System.getenv("PROOFS"))'
plain "a function with a body" "@Test fun contracts() { $rules }"
plain "a function without one" "@Test fun contracts() = $rules"
plain "assertDoesNotThrow" "@Test fun contracts() = assertDoesNotThrow { $rules }"
plain "in @BeforeAll" "companion object { @JvmStatic @BeforeAll fun all() = $rules }; @Test fun other() {}"
plain "in @AfterAll" "companion object { @JvmStatic @AfterAll fun all() = $rules }; @Test fun other() {}"
printf 'import holdsup.checkContracts\nimport java.util.concurrent.*\nclass ContractsTest {\n@org.junit.jupiter.api.Test fun contracts() { Executors.newSingleThreadExecutor().run { submit { %s }; shutdown(); awaitTermination(5, TimeUnit.MINUTES) } }\n}\n' "$rules" > "$kt/ContractsTest.kt"
expect "a task whose exception nobody reads says what is broken" pass "BROKEN: discounted(price: 0, off: 1) returned -1" PROOFS=broken
cp "$dir/ContractsTest.kt" "$kt/"

for p in a b; do
  mkdir -p "$dir/project/both/$p"
  for f in Shop.kt Shop.proof.kt; do { echo "package $p"; cat "$here/project/good/$f"; } > "$dir/project/both/$p/$f"; done
done
expect "two packages have files with the same name" pass "both/b/Shop.proof.kt#discounted/never-negative" PROOFS=both

cp "$dir/project/broken/Shop.kt" "$dir/project/good/Shop.kt"
expect "changed code is checked again" fail "BROKEN: " PROOFS=good
# Without the setting that the documentation of `checkContracts` asks for.
main=src/main/kotlin/shop/Shop.kt
expect "the usual layout passes" pass "passed: src/test/kotlin/" PROOFS=src/test/kotlin REMEMBER=1
expect "Gradle remembers it" pass "> Task :test UP-TO-DATE" PROOFS=src/test/kotlin REMEMBER=1
sed 's/maxOf(0, price - off)/price - off/' "$here/project/$main" > "$dir/project/$main"
expect "changed code in the usual layout is checked again, even so" fail "BROKEN: " PROOFS=src/test/kotlin REMEMBER=1

expect "code that needs a library passes" pass "needs/Shop.proof.kt#discounted/never-negative" PROOFS=needs
expect "without its library, code can't be compiled" fail "unresolved reference 'lowest'" PROOFS=needs HOLDSUP_CLASSPATH=
expect "another version of the library is checked again" fail "BROKEN: " PROOFS=needs HOLDSUP_CLASSPATH="$dir/old/prices.jar"
kotlinc -d "$dir/old/own.jar" "$here/project/good/Shop.kt"
expect "an old jar file of the code itself doesn't hide the code" fail "BROKEN: " PROOFS=broken HOLDSUP_CLASSPATH="$dir/old/own.jar"
cp -r "$here/project/good" "$dir/two${sep}folders"
(tests() { cd "$dir/two${sep}folders" && "$HOLDSUP_BIN" check --accept TESTED; }; expect "a folder that Java would split is an error" fail "Java can't run a program in a folder with \`$sep\` in its name" PROOFS=.)

command -v mvn > /dev/null || { echo "SKIPPED: $lang: a project with Maven. \`mvn\` is not installed" >&2; exit 0; }
mkdir -p "$dir/maven/src/main" "$dir/maven/src/test" "$REPO/shop/prices/1"
cp "$dir/project/libs/prices.jar" "$REPO/shop/prices/1/prices-1.jar"
echo '<project><modelVersion>4.0.0</modelVersion><groupId>shop</groupId><artifactId>prices</artifactId><version>1</version></project>' > "$REPO/shop/prices/1/prices-1.pom"
cp "$here/maven.xml" "$dir/maven/pom.xml"
cp -r "$here/project/src/main/kotlin" "$dir/maven/src/main/"
cp -r "$here/project/src/test/kotlin" "$dir/maven/src/test/"
sed 's/maxOf(0,/maxOf(prices.lowest(),/' "$here/project/$main" > "$dir/maven/$main"
# Its plugin leaves a daemon behind, which keeps the jar files open.
tests() { cd "$dir/maven" && mvn -B -Dkotlin.compiler.daemon=false -Dstyle.color=never -Dmaven.repo.local="$dir/m2" test; }
expect "Maven: code that needs a library passes" pass "Tests run: 2, Failures: 0" PROOFS=src/test/kotlin
sed 's/maxOf(prices.lowest(), price - off)/price - off/' "$dir/maven/$main" > "$dir/Shop.kt"
cp "$dir/Shop.kt" "$dir/maven/$main"
expect "Maven: changed code is checked again" fail "BROKEN: " PROOFS=src/test/kotlin
