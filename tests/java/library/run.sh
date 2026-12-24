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
MAVEN_OPTS=${MAVEN_OPTS:--Xmx512m}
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
