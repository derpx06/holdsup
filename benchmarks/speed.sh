#!/bin/sh
# How long `holdsup check` takes on the TypeScript, Python and Go examples: without its cache, and then with it.
set -eu
cd "$(dirname "$0")/.."
holdsup=$PWD/target/release/holdsup
XDG_CACHE_HOME=$(mktemp -d) && export XDG_CACHE_HOME
echo "$(uname -sm), $(sed -n 's/^model name.*: //p' /proc/cpuinfo 2>/dev/null | head -1), $(nproc) threads"
time_of() {
  for _ in 1 2 3 4 5; do
    start=$(date +%s%N)
    "$holdsup" check "$@" >/dev/null 2>&1 || true
    echo $((($(date +%s%N) - start) / 1000000))
  done | sort -n | sed -n '1p;3p;5p' | tr '\n' ' '
}
for lang in typescript python go; do
  cd "examples/$lang"
  "$holdsup" check >/dev/null 2>&1 || true
  echo "$lang: no cache $(time_of --no-cache)ms, cache $(time_of)ms (fastest, middle and slowest of 5)"
  cd ../..
done
