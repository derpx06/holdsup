#!/bin/sh
# Builds the jar (which needs no JUnit), installs it in a Maven repository of its own, and uses it in a project with JUnit 5, with
# Maven and with Gradle. JUnit and the plugins are downloaded once.
set -eu
lang=java
here=$(cd "$(dirname "$0")" && pwd)
. "$here/../../library.sh"
need java javac mvn gradle
[ -x "$root/.tools/cbmc/usr/bin/jbmc" ] || need jbmc

REPO=${HOLDSUP_TEST_REPO:-$root/.tools/scratch/libs1/m2}
GRADLE_USER_HOME=${GRADLE_USER_HOME:-$root/.tools/scratch/libs1/gradle}
# Only what Maven itself prints. The tests keep the encoding of the system, which on Windows isn't UTF-8.
MAVEN_OPTS="${MAVEN_OPTS:--Xmx512m} -Dstdout.encoding=UTF-8 -Dsun.stdout.encoding=UTF-8"
export REPO GRADLE_USER_HOME MAVEN_OPTS
# What is already in the usual repository is only read.
maven() { mvn -B -ntp -Dmaven.repo.local="$REPO" -Dmaven.repo.local.tail="$HOME/.m2/repository" "$@"; }
run_gradle() { gradle --no-daemon --max-workers=2 --console=plain -Dorg.gradle.jvmargs=-Xmx512m "$@"; }
# Tries without the network first.
fetch() { "$1" --offline "$2" || "$1" "$2"; }

cp -r "$here/project/." "$dir/project"
cp -r "$root/frontends/java" "$dir/source"
(
  cd "$dir/source"
  fetch maven install
  cd "$dir/project"
  export PROOFS=good
  fetch maven test
  fetch run_gradle test
) > "$dir/log" 2>&1 || { cat "$dir/log"; exit 1; }

tests() { maven --offline test; }
# Java's own list of folders has a `;` between them on Windows, and there is no way to write one that belongs to a name.
[ -z "$exe" ] || odd="odd \$(touch pwned) '& -x"
cases "Tests run: 3, Failures: 0, Errors: 0, Skipped: 0" "BROKEN: discounted(price: 0, off: 1) returned -1" "bad/ShopProof.java:1: it does not compile"
expect "what can't be decided fails" fail "UNKNOWN: " PROOFS=unknown
expect "unless it is accepted" pass "Failures: 0" PROOFS=unknown ACCEPT=UNKNOWN
expect "accepting UNKNOWN doesn't accept a broken rule" fail "BROKEN: " PROOFS=broken ACCEPT=UNKNOWN
expect "the usual layout passes" pass "Tests run: 3, Failures: 0" PROOFS=src/test/java
expect "several folders pass" pass "Tests run: 6, Failures: 0" PROOFS="good|src/test/java"
expect "a folder and a file in it count once" pass "Tests run: 3, Failures: 0" PROOFS="good|good/ShopProof.java"
expect "one broken folder among good ones fails" fail "BROKEN: " PROOFS="good|broken|src/test/java"
expect "one empty folder among good ones fails" fail "there are no proof files in" PROOFS="good|empty"
expect "a folder that isn't there fails" fail "there is no \`gone\`" PROOFS="good|gone"
expect "a file that is no proof fails" fail "is not a proof file" PROOFS="good|good/Shop.java"
expect "accepting UNKNOWN for all doesn't hide the broken one" fail "BROKEN: " PROOFS="unknown|broken" ACCEPT=UNKNOWN
# `bad` and `broken` are in the project as well.
tests() { (unset PROOFS; maven --offline test); }
expect "no path means the whole project" fail "bad/ShopProof.java:1: it does not compile"
tests() { maven --offline test; }

# The simplest test there is, which doesn't look at the result.
cat > "$dir/project/src/test/java/shop/PlainTest.java" <<'END'
package shop;
class PlainTest { @org.junit.jupiter.api.Test void contracts() { holdsup.Contracts.check(System.getenv("PROOFS")); } }
END
tests() { maven --offline test -Dtest=PlainTest; }
expect "a plain test passes" pass "Tests run: 1, Failures: 0" PROOFS=good
expect "a plain test fails without looking at the result" fail "BROKEN: discounted(price: 0, off: 1) returned -1" PROOFS=broken
printf '#!/bin/sh\necho too deep >&2\nkill -ABRT $$\n' > "$dir/dies"
chmod +x "$dir/dies"
[ -n "$exe" ] || expect "an engine that crashes fails" fail "holdsup stopped without a result: too deep" PROOFS=good HOLDSUP_BIN="$dir/dies"
# The proof has to be about the Java and the classes of the tests, not about what is on PATH.
printf '#!/bin/sh\ncase "$HOLDSUP_CLASSPATH" in /*/test-classes:/*/classes:*) [ -x "$JAVA_HOME/bin/java" ] && echo "all there" >&2 ;; esac\n' > "$dir/looks"
chmod +x "$dir/looks"
[ -n "$exe" ] || expect "the engine gets the Java and the class path of the tests" fail "holdsup stopped without a result: all there" PROOFS=good HOLDSUP_BIN="$dir/looks"
for script in holdsup.cmd "holdsup.BAT. ."; do
  cp "$dir/looks" "$dir/$script"
  expect "a script for Windows is not started ($script)" fail "HOLDSUP_BIN has to be holdsup.exe itself, not a script" PROOFS=good HOLDSUP_BIN="$dir/$script"
done
mkdir "$dir/shadow"
sed 's/Math.max(0, price - off)/price - off/' "$here/project/src/main/java/shop/Shop.java" > "$dir/shadow/Shop.java"
javac --release 17 -d "$dir/shadow" "$dir/shadow/Shop.java"
tests() { maven --offline test -Dtest=PlainTest -Dmaven.test.additionalClasspath="$dir/shadow"; }
expect "another class with the same name in the class path of the tests fails" fail "the two are not the same" PROOFS=src/test/java
# A jar can have other classes for each version of Java. The tests can run on another one than the build.
for jvm in /usr/lib/jvm/java-17* ${JAVA_HOME_17_X64:-}; do
  [ -x "$jvm/bin/javac" ] || continue
  [ "$(java -XshowSettings:properties -version 2>&1 | sed -n 's/ *java.specification.version = //p')" -gt 17 ] || break
  mkdir -p "$dir/rates/old" "$dir/rates/new" "$dir/project/rated"
  echo 'package rates; public class Rates { public static int fee(int price) { return price - 100; } }' > "$dir/rates/Rates.java"
  javac --release 17 -d "$dir/rates/old" "$dir/rates/Rates.java"
  sed 's/price - 100/Math.max(0, price - 100)/' "$dir/rates/Rates.java" > "$dir/rates/new/Rates.java"
  javac --release 18 -d "$dir/rates/new" "$dir/rates/new/Rates.java"
  rm "$dir/rates/new/Rates.java"
  jar --create --file "$dir/project/rated/rates.jar" -C "$dir/rates/old" . --release 18 -C "$dir/rates/new" .
  cat > "$dir/project/rated/FeeProof.java" <<'END'
// holdsup: -cp rates.jar
import static holdsup.Holdsup.*;

import holdsup.*;

class FeeProof {
  @Contract static void fee(@Range(min = 0, max = 1000) int price) { int r = returned(rates.Rates.fee(price)); ensures("never negative", r >= 0); }
}
END
  tests() { maven --offline test -Dtest=PlainTest; }
  expect "on the newer Java it holds" pass "Tests run: 1, Failures: 0" PROOFS=rated
  tests() { maven --offline test -Dtest=PlainTest -Djvm="$jvm/bin/java"; }
  expect "on the older Java of the tests it doesn't" fail "BROKEN: " PROOFS=rated
  break
done
tests() { maven --offline test -Dtest=PlainTest; }
mkdir "$dir/project/other"
sed 's/ShopProof/TaxContracts/' "$here/project/broken/ShopProof.java" > "$dir/project/other/TaxContracts.java"
cp "$here/project/good/Shop.java" "$here/project/good/ShopProof.java" "$dir/project/other"
expect "a contract in a file with another name fails" fail "TaxContracts.java" PROOFS=other
tests() { maven --offline test; }

# Both now remember a run that passed. Then only the code changes, inside the source sets and outside.
break_code() {
  sed 's/Math.max(0, price - off)/price - off/' "$here/project/$1" > "$dir/project/$1"
}
restore() { cp "$here/project/$1" "$dir/project/$1"; }
main=src/main/java/shop/Shop.java
break_code $main
expect "changed code is checked again" fail "BROKEN: " PROOFS=src/test/java
break_code good/Shop.java
expect "changed code outside the source sets is checked again" fail "BROKEN: " PROOFS=good
restore $main
restore good/Shop.java

lang="java (Gradle)"
tests() { run_gradle --offline test; }
expect "every rule passes, as a test of its own" pass "good/ShopProof.java#discounted/never-negative PASSED" PROOFS=good
break_code good/Shop.java
expect "changed code outside the source sets is checked again" fail "BROKEN: discounted(price: 0, off: 1) returned -1" PROOFS=good
expect "a wrong HOLDSUP_BIN fails" fail "engine was not found" PROOFS=good HOLDSUP_BIN=/nowhere/holdsup
expect "no proof files fails" fail "there are no proof files in" PROOFS=empty
restore good/Shop.java
expect "with a build cache it passes" pass "never-negative PASSED" PROOFS=good GRADLE_OPTS=-Dorg.gradle.caching=true
break_code good/Shop.java
expect "a build cache doesn't bring the old pass back" fail "BROKEN: " PROOFS=good GRADLE_OPTS=-Dorg.gradle.caching=true
# Without the setting that the documentation of `Contracts` asks for.
expect "the usual layout passes" pass "never-negative PASSED" PROOFS=src/test/java REMEMBER=1
expect "Gradle remembers it" pass "> Task :test UP-TO-DATE" PROOFS=src/test/java REMEMBER=1
break_code $main
expect "changed code in the usual layout is checked again, even so" fail "BROKEN: " PROOFS=src/test/java REMEMBER=1
