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
expect "tested is not proven" fail "TESTED: " PROOFS=good ACCEPT=
[ -d "$dir/project/.phpunit.cache" ]
cp "$dir/project/broken/shop.php" "$dir/project/good/shop.php"
expect "changed code is checked again" fail "BROKEN: " PROOFS=good
