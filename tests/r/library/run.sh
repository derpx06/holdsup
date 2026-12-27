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

# Every number is read exactly, also where `as.numeric` is far off, as on Macs with Apple's processors.
cat > "$dir/numbers.R" <<'END'
source(commandArgs(TRUE))
as.numeric <- function(x) base::as.numeric(x) * (if (nchar(x[1]) > 15) 1 + 2^-43 else 1)
bits <- c(
  "5e-324" = "0000000000000001",
  "2.225073858507201e-308" = "000fffffffffffff",
  "2.2250738585072014e-308" = "0010000000000000",
  "2.225073858507202e-308" = "0010000000000001",
  "1.7976931348623157e308" = "7fefffffffffffff",
  "9.245114467762992e-300" = "01d8c3fb0a3e2b19",
  "6.237430262440398e-300" = "01d0b56a1f0c9e33",
  "6.551386080920267e-268" = "0875a1b2c3d4e5f6",
  "0.1" = "3fb999999999999a",
  "1.0000000000000002" = "3ff0000000000001",
  "1.8014398509481988e16" = "4350000000000001",
  "-6.551386080920269e-268" = "8875a1b2c3d4e5f7",
  "9007199254740993" = "4340000000000000",
  "9007199254740995" = "4340000000000002"
)
for (text in names(bits)) {
  got <- paste(format(writeBin(read_double(text), raw(), endian = "big")), collapse = "")
  if (got != bits[[text]]) stop("WRONG: r: ", text, " was read as ", got)
}
END
Rscript "$dir/numbers.R" "$root/frontends/r/R/holdsup.R"

tests() { Rscript -e 'testthat::test_local(reporter = "summary")' && Rscript -e 'testthat::test_local(reporter = "check")'; }
cases "PASS 3 ]" "BROKEN: discounted(price: 0, off: 1) returned -1" "nonsense"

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
cat > "$dir/project/engine.R" <<'END'
for (line in strsplit(Sys.getenv("WINDOWS"), "\n")[[1]]) {
  parts <- regmatches(line, regexpr("|", line, fixed = TRUE), invert = TRUE)[[1]]
  cat("engine:", tryCatch(holdsup:::windows_engine(parts[1], parts[2]), error = conditionMessage), "\n", sep = " ")
}
END
(tests() { windows sh -c "Rscript engine.R | sed 's/ *$//'"; }; expect "on Windows, only holdsup.exe would be started" pass "" PROOFS=good)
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
expect "one broken rule of two with the same id fails" fail "a#b/x-0: one" PROOFS=good HOLDSUP_BIN="$dir/twice$exe"
fake same '{"schema": 1, "errors": [], "results": [{"id": "a#b/x", "ok": true, "message": "fine"}, {"id": "a#b/x", "ok": true, "message": "fine"}]}'
expect "two rules with the same id are two tests" pass "PASS 2 ]" PROOFS=good HOLDSUP_BIN="$dir/same$exe"

# Tests that never look at what the rules say.
printf '#!/bin/sh\necho too deep >&2\nkill -ABRT $$\n' > "$dir/dies"
chmod +x "$dir/dies"
{
  printf '{"schema": 1, "errors": [], "results": ['
  for i in 1 2 3 4 5 6 7 8 9; do printf '{"id": "a#b/%s", "ok": false, "message": "%0200d"},\n' $i 0; done
  printf '{"id": "a#b/last", "ok": false, "message": "the last one"}]}'
} > "$dir/long"
fake long "$(cat "$dir/long")"
call='holdsup::check_contracts(Sys.getenv("PROOFS"))'
mv "$dir/project/tests/testthat/test-contracts.R" "$dir/"
tests() { Rscript -e 'testthat::test_local(reporter = "check")'; }
plain() {
  echo "$2" > "$dir/project/tests/testthat/$3"
  expect "$1: every rule passes" pass "FAIL 0 " PROOFS=good
  expect "$1: a broken rule fails" fail "BROKEN: discounted(price: 0, off: 1) returned -1" PROOFS=broken
  [ -n "$exe" ] || expect "$1: an engine that crashes fails" fail "holdsup stopped without a result: too deep" PROOFS=good HOLDSUP_BIN="$dir/dies"
  rm "$dir/project/tests/testthat/$3"
}
echo 'test_that("other", { expect_true(TRUE) })' > "$dir/project/tests/testthat/test-other.R"
plain "the result is ignored" "test_that('contracts', { $call })" test-plain.R
plain "a test that is true for any rules" "test_that('contracts', { expect_true(length($call) > 0) })" test-plain.R
plain "a file without a test" "rules <- $call" test-plain.R
plain "before all tests" "$call" setup.R
plain "after all tests" "withr::defer($call, teardown_env())" setup.R
mv "$dir/test-contracts.R" "$dir/project/tests/testthat/"
expect "all of a long text is shown" fail "a#b/last: the last one" PROOFS=good HOLDSUP_BIN="$dir/long$exe"
rm "$dir/project/tests/testthat/test-other.R"

# Code that needs a package from the library that R has for each user.
mkdir -p "$dir/home" "$dir/prices/R" "$dir/needs"
# The machine can have chosen another place for it, where the tests get their packages from.
users=${R_LIBS_USER-}
unset R_LIBS_USER
# On Windows, it's in the other one.
# The real path, because R answers with that. On a Mac, the temporary folder is behind a link.
HOME=$(cd "$dir/home" && { pwd -W 2>/dev/null || pwd -P; }); export HOME LOCALAPPDATA="$HOME"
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
[ -z "$users" ] || export R_LIBS_USER="$users"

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
trap 'chmod -R u+w "$dir" || true; rm -rf "$dir" || true' EXIT
(
  cd "$dir/project"
  Rscript -e 'writeLines(.libPaths(), "../before")'
  Rscript -e 'renv::init(bare = TRUE, restart = FALSE)'
  Rscript -e 'writeLines(.libPaths()[1], "../place")'
  # Without Windows' line ends, which the shell would take for a part of the names.
  for f in before place; do tr -d '\r' < "$dir/$f" > "$dir/t"; mv "$dir/t" "$dir/$f"; done
  # Nothing is downloaded: testthat and holdsup come from where they are.
  while read -r library; do
    for package in "$library"/*; do
      [ -e "$(cat "$dir/place")/$(basename "$package")" ] || ln -s "$package" "$(cat "$dir/place")/"
    done
  done < "$dir/before"
  R CMD INSTALL --library="$(cat "$dir/place")" "$dir/prices"
) > "$dir/log" 2>&1 || { cat "$dir/log"; exit 1; }
case $(cat "$dir/place") in *renv*) ;; *) echo "WRONG: $lang: renv is not in use"; exit 1 ;; esac
[ -f "$(cat "$dir/place")/testthat/DESCRIPTION" ] || { cat "$dir/log"; echo "WRONG: $lang: testthat was not put into the library of renv"; exit 1; }
tests() { Rscript -e 'testthat::test_local(reporter = "check")'; }
expect "a package from the library of renv" pass "PASS 3 ]" PROOFS=needs
tests() { "$HOLDSUP_BIN" check --accept TESTED needs; }
expect "the command alone doesn't see renv" fail "there is no package called" PROOFS=needs
tests() { Rscript -e 'Sys.setenv(R_LIBS = paste(.libPaths(), collapse = .Platform$path.sep)); quit(status = system2(Sys.getenv("HOLDSUP_BIN"), "check --accept TESTED needs"))'; }
expect "but it can be told where renv is" pass "3 tested" PROOFS=needs
