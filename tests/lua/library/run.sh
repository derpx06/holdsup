#!/bin/sh
# Builds the rock, installs it, and uses it in a project with busted, and without it in every Lua that is here.
set -eu
lang=lua
here=$(cd "$(dirname "$0")" && pwd)
. "$here/../../library.sh"
# On Windows, LuaRocks makes a script for cmd.exe, and a shell only finds that with its ending.
[ -z "$exe" ] || busted() { busted.bat "$@"; }
need lua luarocks "busted${exe:+.bat}"

(
  cp -r "$root/frontends/lua" "$dir/source"
  cd "$dir/source"
  luarocks make --tree "$dir/build" --pack-binary-rock holdsup-0.1.0-1.rockspec
  luarocks install --tree "$dir/rocks" holdsup-0.1.0-1.all.rock
) > "$dir/log" 2>&1 || { cat "$dir/log"; exit 1; }
installed=$(dirname "$(find "$dir/rocks/share/lua" -name holdsup.lua)")
export LUA_PATH="$installed/?.lua;;"

fresh() {
  rm -rf "$dir/project"
  mkdir "$dir/project" "$dir/project/empty"
  cp -r "$here/project/." "$dir/project"
}
all() {
  cases "$1" "BROKEN: discounted(" "not today"
  mkdir "$dir/project/both"
  cp -r "$dir/project/good" "$dir/project/both/a"
  cp -r "$dir/project/broken" "$dir/project/both/b"
  expect "two folders have a module with the same name" fail "BROKEN: " PROOFS=both
  expect "tested is not proven" fail "TESTED: " PROOFS=good ACCEPT=
  cp "$dir/project/broken/shop.lua" "$dir/project/good/shop.lua"
  expect "changed code is checked again" fail "BROKEN: " PROOFS=good
}

fresh
tests() { busted; }
all "3 successes / 0 failures / 0 errors"
for l in lua5.1 lua5.2 lua5.3 lua5.4 lua5.5 luajit; do
  command -v $l >/dev/null || { echo "not checked: $l is not installed"; continue; }
  fresh
  lang="lua ($l)"
  tests() { $l spec/contracts_spec.lua; }
  all ""
done
