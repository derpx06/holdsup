#!/bin/sh
# Copies the two headers into a project, and runs its contracts with CTest. `run.sh cpp` does the same for C++.
set -eu
lang=${1:-c}
here=$(cd "$(dirname "$0")/../../$lang/library" && pwd)
. "$here/../../library.sh"
# CBMC can be there on other systems as well. What holdsup says about C then is in crates/backends/tests/verdicts.rs.
[ "$(uname -s)" = Linux ] || { echo "SKIPPED: holdsup checks C and C++ only on Linux" >&2; exit 77; }
need cmake ctest gcc clang
[ -x "$root/.tools/cbmc/usr/bin/cbmc" ] || need cbmc

cp -r "$here/project/." "$dir/project"
mkdir -p "$dir/project/third_party/holdsup"
cp "$root/frontends/c/holdsup.h" "$root/frontends/c/holdsup_test.h" "$dir/project/third_party/holdsup/"
(cd "$dir/project" && cmake -S . -B build && cmake --build build) > "$dir/log" 2>&1 || { cat "$dir/log"; exit 1; }

# Without a double quote, unlike the other languages: the engine answers UNKNOWN for C code in a folder with one in its name.
odd="odd \$(touch pwned) ;'& -x"
tests() { ctest --test-dir build -V; }
cases "100% tests passed" "BROKEN: discounted(price: 0, off: 1) returned -1" "bad/shop.proof.c"
expect "a rule that passes shows its message" pass "# PROVEN, assuming " PROOFS=good
expect "what can't be decided fails" fail "UNKNOWN: " PROOFS=unknown
expect "unless it is accepted" pass "UNKNOWN: " PROOFS=unknown ACCEPT=UNKNOWN
expect "accepting UNKNOWN doesn't accept a broken rule" fail "BROKEN: " PROOFS=broken ACCEPT=UNKNOWN
for f in "$dir/project/broken/"shop.c*; do cp "$f" "$dir/project/good/"; done
expect "changed code is checked again, without a new build" fail "BROKEN: " PROOFS=good
