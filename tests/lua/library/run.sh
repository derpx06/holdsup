#!/bin/sh
# Builds the rock, installs it, and uses it in a project with busted, and without it in every Lua that is here.
set -eu
lang=lua
here=$(cd "$(dirname "$0")" && pwd)
. "$here/../../library.sh"
if [ -n "$exe" ]; then
  # LuaRocks makes a script for cmd.exe. This shell can start it by its whole name, but `command -v` leaves out what isn't marked as a program.
  for t in busted.bat luarocks.exe; do where "$t" > /dev/null 2>&1 || { echo "SKIPPED: \`$t\` is not installed" >&2; exit 77; }; done
  busted() { busted.bat "$@"; }
  # Git's shell sets MSYSTEM, and gives it to a program even after `unset`. LuaRocks then takes this for MSYS2, and copies with
  # a `cp` that can't read its paths: its rocks come out without a rockspec. This setting has it copy by itself, as in cmd.exe.
  echo 'fs_use_modules = true' > "$dir/luarocks.lua"
  luarocks() { LUAROCKS_CONFIG=$dir/luarocks.lua luarocks.exe --lua-dir="$(cygpath -m "$(dirname "$(dirname "$(command -v lua)")")")" "$@"; }
fi
need lua luarocks busted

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
