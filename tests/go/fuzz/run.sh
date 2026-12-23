#!/bin/sh
# Compares holdsup's model of random Go programs with what Go does: run.sh [SEED] [FUNCTIONS] [INPUTS]
set -e
here=$(cd "$(dirname "$0")" && pwd)
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
shares=$(go run -C "$here" . "${1:-1}" "${2:-1100}" "$dir")
cd "$dir"
# An edit of the generator once removed half of its statements, and nobody noticed. So each kind has to be there.
sed -n '/^func f0/,$p' fuzz.go > made
while [ "${2:-1100}" -ge 300 ] && read -r kind; do
  grep -Eq -- "$kind" made || { echo "no function has \`$kind\` any more, so this would test less than it says" >&2; exit 1; }
done <<'KINDS'
^if
} else \{
for .* range
^for [^{]*;
switch \{
switch [a-z(]
^case
^default:
break$
continue$
^return
^panic\(
^var
:=
[-+*/%&|^]=
<<|>>
\+\+|--
append\(
copy\(
make\(
len\(
(min|max)\(
math\.
bits\.
Point\{
Box\{
\[3]int
\[]uint8
errors\.New
[!=]= nil
&&
\|\|
^func f[0-9]+\[
rows = append\(rows, v[0-9]+\[
^v[0-9]+ = v[0-9]+\[
^if v[0-9]+ :=
\} else if
^for .*, .* := 0
^switch v[0-9]+ :=
^return$
clamp\[
conv\[
mask\[
next\(
\.Swap\(
\.Or\[
\.Has\(
Case\{Tag: .*Point:
Grid\{1:
:= func\(
[^=] func\(.*\{$
worth\[
(ups|scales|spots)\[
(ranks|near)\[
spots\[[^]]*\]\.Sum\(
(total|add)\(two\(
(sum|total)\(v[0-9]+\[min\(
len\(pick\(
Point\.Sum\(
:= func\(\)
[^=] func\(\) [a-zA-Z0-9]* \{$
, v[0-9]+ := .*\[
:= map\[
slices\.(Max|Min)
slices\.(Index|Contains|IsSorted)
cmp\.(Compare|Less)
cmp\.Or
append\((doubled|either|start)\(
append\(append\(
^xs = slices\.Clone\(xs\)$
^(v[0-9]+|xs) = doubled\((v[0-9]+|xs)\)
^(v[0-9]+|xs), (v[0-9]+|xs) = \2, \1$
KINDS
rm made
# Every run is a new project, so its cache goes away with it.
GOCACHE=$(go env GOCACHE) && export GOCACHE
export XDG_CACHE_HOME="$dir/.cache"
said=$("${HOLDSUP_BIN:-$here/../../../target/release/holdsup}" compare --inputs "${3:-100}") || { echo "$said"; exit 1; }
echo "$said"
refused=$(echo "$said" | sed -n "s/.*(\([0-9]*\) can't be read).*/\1/p")
# Why, from the frontend itself. A mistake that holdsup found in its own translation must not pass as one of many refusals.
library=${HOLDSUP_HOME:-$here/../../..}/frontends/go
go run -C "$library" ./cmd/holdsup-go "$library" frontend "$dir" "$dir/fuzz_holdsup_test.go" | grep -o '"function":"[^"]*","line":[0-9]*,"reason":"[^"]*"' > why
[ "$refused" -eq 0 ] || [ -s why ] || { echo "the reasons for $refused refusals are missing" >&2; exit 1; }
# The functions of slices.go give slices a second name all the time, so many of them are refused. But not nearly all.
again=$(grep -c '#u[0-9]*@' why) || true
[ $((again * 5)) -le $((${2:-1100} / 3 * 4)) ] || { echo "$again functions that use a slice again can't be read" >&2; exit 1; }
if grep '#u[0-9]*@' why | grep -v 'is changed in this function\|for a slice that this function made itself\|and something else could still read that\|this writes into the caller'\''s slice\|for one that this function made itself\|into a slice that this function made itself\|looping over a slice that the loop itself\|replacing a slice and then writing into the old one' | cut -c1-300 | grep . >&2; then exit 1; fi
grep -v '#u[0-9]*@' why > rest || true
mv ./rest ./why
if grep -v 'is changed in this function and also shared\|replacing a slice and then writing into the old one\|Go leaves open whether a panic' why | cut -c1-300 | grep . >&2; then exit 1; fi
# In a few functions, a panic can come before a call that may not end.
open=$(grep 'Go leaves open whether a panic' why | grep -c '\$call"') || true
[ "$open" -le $((1 + ${2:-1100} / 25)) ] && [ "$refused" -le $((shares + open + again)) ] || { echo "$refused functions can't be read, but only $shares give a slice that changes a second name, and $open leave the order of a panic open" >&2; exit 1; }
