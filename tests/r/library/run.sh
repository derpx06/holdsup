#!/bin/sh
# Builds the package, installs it, and uses it in a package with testthat, which has to be installed.
set -eu
lang=r
here=$(cd "$(dirname "$0")" && pwd)
. "$here/../../library.sh"
need R Rscript
Rscript -e 'library(testthat)' > /dev/null 2>&1 || { echo "SKIPPED: the R package testthat is not installed" >&2; exit 77; }

cp -r "$here/project/." "$dir/project"
mkdir "$dir/rlib"
export R_LIBS="$dir/rlib"
(cd "$dir" && R CMD build "$root/frontends/r" && R CMD INSTALL holdsup_*.tar.gz) > "$dir/log" 2>&1 || { cat "$dir/log"; exit 1; }

tests() { Rscript -e 'testthat::test_local(reporter = "summary")' && Rscript -e 'testthat::test_local(reporter = "check")'; }
cases "PASS 3 ]" "BROKEN: discounted(price: 0, off: 1) returned -1" "nonsense"
expect "tested is not proven" fail "TESTED: " PROOFS=good ACCEPT=
expect "what can't be decided fails" fail "UNKNOWN: " PROOFS=unknown
expect "unless it is accepted" pass "PASS 2 ]" PROOFS=unknown ACCEPT=UNKNOWN
expect "accepting UNKNOWN doesn't accept a broken rule" fail "BROKEN: " PROOFS=broken ACCEPT=UNKNOWN
expect "a proof of the package's own code" pass "PASS 3 ]" PROOFS=contracts
cp "$dir/project/broken/shop.R" "$dir/project/R/shop.R"
expect "changed code is checked again" fail "BROKEN: " PROOFS=contracts
cp "$here/project/R/shop.R" "$dir/project/R/shop.R"

tests() { Rscript -e 'testthat::test_local(reporter = "location")'; }
expect "each rule is a test" pass "Start test: good/shop_proof.R#discounted/never-negative" PROOFS=good
tests() { Rscript -e 'testthat::test_local(reporter = "check")'; }
expect "two rules with the same id" fail "FAIL 1 | WARN 0 | SKIP 0 | PASS 1 ]" PROOFS=good HOLDSUP_BIN="$dir/twice"

# Code that needs a package from the library that R has for each user.
mkdir -p "$dir/home" "$dir/prices/R" "$dir/needs"
export HOME="$dir/home"
printf 'Package: prices\nTitle: Prices\nVersion: 0.1.0\nDescription: Prices.\nLicense: Apache License 2.0\n' > "$dir/prices/DESCRIPTION"
echo 'export(lowest)' > "$dir/prices/NAMESPACE"
echo 'lowest <- function() 0' > "$dir/prices/R/prices.R"
library=$(Rscript -e 'cat(path.expand(strsplit(Sys.getenv("R_LIBS_USER"), .Platform$path.sep)[[1]][1]))')
case $library in "$HOME"/*) ;; *) echo "R's library for this user is not in its home: $library"; exit 1 ;; esac
mkdir -p "$library"
R CMD INSTALL --library="$library" "$dir/prices" > "$dir/log" 2>&1 || { cat "$dir/log"; exit 1; }
printf 'library(prices)\ndiscounted <- function(price, off) max(lowest(), price - off)\n' > "$dir/needs/shop.R"
cp "$here/project/good/shop_proof.R" "$dir/needs/"
tests() { cd "$dir/needs" && "$HOLDSUP_BIN" check --accept TESTED; }
expect "code that needs a package passes" pass "3 tested" PROOFS=needs

# The same from a folder that only R_LIBS_USER names.
mv "$library" "$dir/mine"
expect "which is nowhere else" fail "there is no package called" PROOFS=needs
expect "a package from R_LIBS_USER" pass "3 tested" PROOFS=needs R_LIBS_USER="$dir/mine"

# A tool can choose the library in .Rprofile, which holdsup itself doesn't run. The tests do, and tell it.
mkdir "$dir/project/needs"
cp "$dir/needs/"*.R "$dir/project/needs/"
printf '.libPaths(c("%s", .libPaths()))\n' "$dir/mine" > "$dir/project/.Rprofile"
tests() { Rscript -e 'testthat::test_local(reporter = "check")'; }
expect "a package from the library that .Rprofile chooses" pass "PASS 3 ]" PROOFS=needs
tests() { "$HOLDSUP_BIN" check --accept TESTED needs; }
expect "the command alone doesn't see it" fail "there is no package called" PROOFS=needs
tests() { Rscript -e 'Sys.setenv(R_LIBS = paste(.libPaths(), collapse = .Platform$path.sep)); quit(status = system2(Sys.getenv("HOLDSUP_BIN"), "check --accept TESTED needs"))'; }
expect "but it can be told" pass "3 tested" PROOFS=needs

Rscript -e 'library(renv)' > /dev/null 2>&1 || { echo "SKIPPED: $lang: a project with renv. The R package renv is not installed" >&2; exit 0; }
# renv: a library of the project's own, which .Rprofile switches on.
rm "$dir/project/.Rprofile"
export RENV_CONFIG_UPDATES_CHECK=FALSE RENV_CONFIG_REPOS_OVERRIDE="file://$dir/nothing"
# renv makes a folder that can't be written.
trap 'chmod -R u+w "$dir"; rm -rf "$dir"' EXIT
(
  cd "$dir/project"
  Rscript -e 'writeLines(.libPaths(), "../before")'
  Rscript -e 'renv::init(bare = TRUE, restart = FALSE)'
  Rscript -e 'writeLines(.libPaths()[1], "../place")'
  # Nothing is downloaded: testthat and holdsup come from where they are.
  while read -r library; do
    for package in "$library"/*; do
      [ -e "$(cat "$dir/place")/$(basename "$package")" ] || ln -s "$package" "$(cat "$dir/place")/"
    done
  done < "$dir/before"
  R CMD INSTALL --library="$(cat "$dir/place")" "$dir/prices"
) > "$dir/log" 2>&1 || { cat "$dir/log"; exit 1; }
case $(cat "$dir/place") in *renv*) ;; *) echo "WRONG: $lang: renv is not in use"; exit 1 ;; esac
tests() { Rscript -e 'testthat::test_local(reporter = "check")'; }
expect "a package from the library of renv" pass "PASS 3 ]" PROOFS=needs
tests() { "$HOLDSUP_BIN" check --accept TESTED needs; }
expect "the command alone doesn't see renv" fail "there is no package called" PROOFS=needs
tests() { Rscript -e 'Sys.setenv(R_LIBS = paste(.libPaths(), collapse = .Platform$path.sep)); quit(status = system2(Sys.getenv("HOLDSUP_BIN"), "check --accept TESTED needs"))'; }
expect "but it can be told where renv is" pass "3 tested" PROOFS=needs
