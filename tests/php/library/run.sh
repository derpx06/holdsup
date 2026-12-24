#!/bin/sh
# Builds the package's archive, installs that with Composer, and uses it in a project with PHPUnit.
set -eu
lang=php
here=$(cd "$(dirname "$0")" && pwd)
. "$here/../../library.sh"
need php composer unzip

cp -r "$here/project/." "$dir/project"
(
  composer archive --no-interaction --working-dir="$root/frontends/php" --format=zip --dir="$dir" --file=holdsup
  unzip -q "$dir/holdsup.zip" -d "$dir/package"
  cd "$dir/project"
  # PHPUnit comes from Composer's cache if it was downloaded before.
  COMPOSER_DISABLE_NETWORK=1 composer install --no-interaction --no-progress || composer install --no-interaction --no-progress
) > "$dir/log" 2>&1 || { cat "$dir/log"; exit 1; }
[ ! -L "$dir/project/vendor/holdsup/holdsup" ]

tests() { vendor/bin/phpunit --testdox; }
cases "OK (4 tests, 4 assertions)" "BROKEN: discounted(price: 0, off: 1) returned -1" "not today"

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
cat > "$dir/project/engine.php" <<'END'
<?php
require 'vendor/autoload.php';
foreach (explode("\n", getenv('WINDOWS')) as $line) {
    try {
        $engine = \Holdsup\windowsEngine(...explode('|', $line));
    } catch (\RuntimeException $e) {
        $engine = $e->getMessage();
    }
    echo "engine: $engine\n";
}
END
tests() { windows php engine.php; }
expect "on Windows, only holdsup.exe would be started" pass "" PROOFS=good
tests() { vendor/bin/phpunit --testdox; }
expect "tested is not proven" fail "TESTED: " PROOFS=good ACCEPT=
[ -d "$dir/project/.phpunit.cache" ]
cp "$dir/project/broken/shop.php" "$dir/project/good/shop.php"
expect "changed code is checked again" fail "BROKEN: " PROOFS=good
cp "$here/project/good/shop.php" "$dir/project/good/shop.php"

# Tests that never look at what the rules say.
cat > "$dir/project/tests/PlainTest.php" <<'END'
<?php

use PHPUnit\Framework\TestCase;

final class PlainTest extends TestCase
{
    public function testIgnored(): void { \Holdsup\checkContracts(getenv('PROOFS')); self::assertTrue(true); }
    public function testNotEmpty(): void { self::assertNotEmpty(\Holdsup\checkContracts(getenv('PROOFS'))); }
}
END
for hook in setUpBeforeClass tearDownAfterClass; do
  printf '<?php\n\nfinal class %s extends PHPUnit\\Framework\\TestCase\n{\n    public static function %s(): void { \\Holdsup\\checkContracts(getenv("PROOFS")); }\n    public function testOther(): void { self::assertTrue(true); }\n}\n' \
    "${hook}Test" $hook > "$dir/project/tests/${hook}Test.php"
done
printf '#!/bin/sh\necho too deep >&2\nkill -ABRT $$\n' > "$dir/dies"
chmod +x "$dir/dies"
for test in testIgnored testNotEmpty setUpBeforeClass tearDownAfterClass; do
  tests() { vendor/bin/phpunit --filter "$test"; }
  expect "$test: every rule passes" pass "OK (1 test, 1 assertion)" PROOFS=good
  expect "$test: a broken rule fails with the engine's message" fail "BROKEN: discounted(price: 0, off: 1) returned -1" PROOFS=broken
  [ -n "$exe" ] || expect "$test: an engine that crashes fails" fail "holdsup stopped without a result: too deep" PROOFS=good HOLDSUP_BIN="$dir/dies"
done
