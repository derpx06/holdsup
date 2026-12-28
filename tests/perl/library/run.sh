#!/bin/sh
# Builds the distribution, installs it, and uses it in a project with `prove`.
set -eu
lang=perl
here=$(cd "$(dirname "$0")" && pwd)
. "$here/../../library.sh"
make=$(perl -MConfig -e 'print $Config{make}')
need perl "$make" prove

(
  cp -r "$root/frontends/perl" "$dir/source"
  cd "$dir/source"
  perl Makefile.PL
  "$make" dist
  tar -xzf Holdsup-0.1.0.tar.gz -C "$dir"
  cd "$dir/Holdsup-0.1.0"
  perl Makefile.PL INSTALL_BASE="$dir/installed"
  "$make" install
) > "$dir/log" 2>&1 || { cat "$dir/log"; exit 1; }
PERL5LIB=$dir/installed/lib/perl5
export PERL5LIB
cp -r "$here/project/." "$dir/project"

tests() { prove -v; }
cases "shop.proof.pl\\#Shop::discounted/never-above-the-price" "BROKEN: Shop::discounted(price: 0, off: 1) returned -1" "not today"
expect "a rule that passes shows its message" pass "# TESTED: " PROOFS=good
mkdir "$dir/project/both"
cp -r "$dir/project/good" "$dir/project/both/a"
cp -r "$dir/project/broken" "$dir/project/both/b"
# Each proof file has a process of its own, so the good folder can't stand in for the broken one.
expect "two folders have a module with the same name, and each is judged by its own" fail "BROKEN: Shop::discounted" PROOFS=both
expect "tested is not proven" fail "TESTED: " PROOFS=good ACCEPT=
fake env ""
expect "the engine uses the same Perl" fail "HOLDSUP_PERL=$(perl -e 'print $^X')" PROOFS=good HOLDSUP_BIN="$dir/env$exe"

tests() { prove --state=save; }
expect "prove keeps its state" pass "All tests successful" PROOFS=good
cp "$dir/project/broken/Shop.pm" "$dir/project/good/Shop.pm"
tests() { prove --state=all,save; }
expect "changed code is checked again" fail "BROKEN: " PROOFS=good
