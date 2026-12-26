# Shared by several tests/*/library/run.sh. A script sets `lang` and `here`, its own folder, and sources this file. Then it makes
# a project in "$dir" that uses the built and installed package, defines `tests`, which runs the usual test command there, and
# calls `cases`. The project's test reads PROOFS, the path to check, and ACCEPT, one verdict.
#
# The project has these folders with proof files:
#   good     every rule passes     broken   a discount can be larger than the price
#   bad      can't be loaded       empty    has no proof file
# Git Bash has names for folders that other programs on Windows don't know. With -W it says the real ones.
root=$(cd "$here/../../.." && { pwd -W 2>/dev/null || pwd; })

# Tools that are not installed on this machine can be here.
PATH=$(cd "$root" && pwd)/.tools/scratch/libs1/bin:$PATH
need() {
  for t; do command -v "$t" >/dev/null || { echo "SKIPPED: \`$t\` is not installed" >&2; exit 77; }; done
}
# `sep` stands between the paths in a variable for another program. For the shell's own PATH it's always `:`.
case $(uname -s) in
  # Real links, and not copies: the engine finds its files next to where it really is.
  MINGW* | MSYS*) exe=.exe sep=';'; export MSYS=winsymlinks:nativestrict ;;
  *) exe= sep=: ;;
esac
engine=${HOLDSUP_BIN:-$root/target/release/holdsup$exe}
need "$engine"

TMPDIR=${TMPDIR:-$root/.tools/scratch/libs1/tmp}
export TMPDIR
mkdir -p "$TMPDIR"
dir=$(mktemp -d "$TMPDIR/$lang.XXXXXX")
# On Windows, no file can be removed that a program still has open. That says nothing about what was tested.
trap 'rm -rf "$dir" || true' EXIT
mkdir "$dir/bin" "$dir/project" "$dir/project/empty"
ln -s "$engine" "$dir/bin/holdsup$exe"
onpath=$(cd "$dir/bin" && pwd)
export HOLDSUP_BIN="$engine"

# A path without any installed holdsup.
bare=
IFS=:
for d in $PATH; do [ -x "$d/holdsup" ] || [ -x "$d/holdsup.exe" ] || bare=$bare${bare:+:}$d; done
unset IFS

# expect NAME pass|fail TEXT [VARIABLE=VALUE]...: runs the tests and looks for TEXT in what they print.
expect() {
  name=$1 want=$2 text=$3
  shift 3
  if out=$(cd "$dir/project" && export "$@" && tests 2>&1); then got=pass; else got=fail; fi
  case $got-$out in
    "$want-"*"$text"*) echo "ok: $lang: $name" ;;
    *) echo "WRONG: $lang: $name: $got, but expected $want with '$text'"; echo "$out"; exit 1 ;;
  esac
}

# fake NAME JSON: a program that says this instead of the engine, and which variables it got.
fake() {
  printf '%s\n' "$2" > "$dir/$1.json"
  if [ -n "$exe" ]; then
    # Windows can't start a shell script as a program.
    if [ ! -f "$dir/fake.exe" ]; then
      echo 'fn main() { eprintln!("it went wrong"); std::env::vars().filter(|v| v.0.starts_with("HOLDSUP_")).for_each(|(k, v)| eprintln!("{k}={v}")); let me = std::env::current_exe().unwrap(); print!("{}", std::fs::read_to_string(me.with_extension("json")).unwrap()); }' > "$dir/fake.rs"
      rustc -o "$dir/fake.exe" "$dir/fake.rs"
    fi
    cp "$dir/fake.exe" "$dir/$1.exe"
    return
  fi
  printf '#!/bin/sh\necho "it went wrong" >&2\nenv | grep ^HOLDSUP_ >&2\ncat "%s/%s.json"\n' "$dir" "$1" > "$dir/$1"
  chmod +x "$dir/$1"
}

# cases PASSED FAILED BAD: texts for a run where everything passed, for the broken rule, and for the proof file that can't be loaded.
cases() {
  # Windows allows no double quote in a name.
  if [ -n "$exe" ]; then odd=${odd-"odd \$(touch pwned) ;'& -x"}; else odd=${odd-"odd \$(touch pwned) ;'\"& -x"}; fi
  mkdir "$dir/project/$odd" "$dir/project/$odd/good" "$dir/project/$odd/broken" "$dir/project/-dash"
  cp "$dir/project/good/"* "$dir/project/$odd/good/"
  cp "$dir/project/broken/"* "$dir/project/$odd/broken/"
  cp "$dir/project/broken/"* "$dir/project/-dash/"

  expect "every rule passes, as a test of its own" pass "$1" PROOFS=good
  expect "a broken rule fails with the engine's message" fail "$2" PROOFS=broken
  expect "the message is complete" fail "confirmed by running your code" PROOFS=broken
  expect "the engine is found on PATH" pass "$1" PROOFS=good HOLDSUP_BIN= PATH="$onpath:$bare"
  expect "a missing engine fails" fail "holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is." PROOFS=good HOLDSUP_BIN= PATH="$bare"
  expect "a wrong HOLDSUP_BIN fails, even with an engine on PATH" fail "engine was not found" PROOFS=good HOLDSUP_BIN=/nowhere/holdsup PATH="$onpath:$bare"
  expect "a proof file that can't be loaded fails" fail "$3" PROOFS=bad
  expect "no proof files fails" fail "there are no proof files in" PROOFS=empty
  expect "BROKEN can't be accepted" fail "--accept needs BOUNDED, TESTED or UNKNOWN" PROOFS=broken ACCEPT=BROKEN
  expect "PROVEN can't be accepted" fail "--accept needs BOUNDED, TESTED or UNKNOWN" PROOFS=good ACCEPT=PROVEN
  expect "a path with spaces and shell characters passes" pass "$1" PROOFS="$odd/good"
  expect "a path with spaces and shell characters fails" fail "$2" PROOFS="$odd/broken"
  expect "a path that starts with a dash" fail "$2" PROOFS=-dash
  [ -z "$(find "$dir" -name pwned)" ] || { echo "WRONG: $lang: a path was run by a shell"; exit 1; }

  fake silent ""
  expect "no output fails" fail "it went wrong" PROOFS=good HOLDSUP_BIN="$dir/silent$exe"
  fake cut '{"schema": 1, "errors": [], "results": [{"id": "a#b/c", "ok": true, "message": "fi'
  expect "output that is cut off fails" fail "it went wrong" PROOFS=good HOLDSUP_BIN="$dir/cut$exe"
  fake newer '{"schema": 2, "errors": [], "results": [{"id": "a#b/c", "ok": true, "message": "fine"}]}'
  expect "another schema fails" fail "prints results that this" PROOFS=good HOLDSUP_BIN="$dir/newer$exe"
  fake errors '{"schema": 1, "errors": [{"file": "a", "line": 3, "message": "bad"}], "results": [{"id": "a#b/c", "ok": true, "message": "fine"}]}'
  expect "an error fails, whatever else passed" fail "a:3: bad" PROOFS=good HOLDSUP_BIN="$dir/errors$exe"
  fake nothing '{"schema": 1, "errors": [], "results": []}'
  expect "no results fails" fail "found no contracts" PROOFS=good HOLDSUP_BIN="$dir/nothing$exe"
  # Two rules of a contract can have the same id. The message has what a program could trip over.
  fake twice '{"schema": 1, "errors": [], "results": [
    {"id": "a#b/x-0", "ok": false, "verdict": "PROVEN", "message": "one\nand \"two\" \\ %s é"},
    {"id": "a#b/x-0", "ok": true, "verdict": "BROKEN", "message": "fine"}
  ]}'
  expect "only \`ok\` counts, and the message is not changed" fail 'and "two" \ %s é' PROOFS=good HOLDSUP_BIN="$dir/twice$exe"
}
