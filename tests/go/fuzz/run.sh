#!/bin/sh
# Compares holdsup's model of random Go programs with what Go does: run.sh [SEED] [FUNCTIONS] [INPUTS]
set -e
here=$(cd "$(dirname "$0")" && pwd)
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
old=
printf 'module example.com/generated\n\ngo 1.27\n' > "$dir/go.mod"
if ! (cd "$dir" && go list -m) > "$dir/said" 2>&1; then
  old='^\\\.Or|^Case.*Point'
  echo "there is no Go 1.27 here, so methods with type parameters and keys for fields of embedded structs are left out:"
  cat "$dir/said"
fi
shares=$(go run -C "$here" . "${1:-1}" "${2:-1100}" "$dir" ${old:+older})
cd "$dir"
go version
# An edit of the generator once removed half of its statements, and nobody noticed. So each kind has to be there.
sed -n '/^func f0/,$p' fuzz.go > made
while [ "${2:-1100}" -ge 300 ] && read -r kind; do
  [ -n "$old" ] && echo "$kind" | grep -Eq "$old" && continue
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
/ (-0\.5|2|8|0x1p-1000)\)* [-+] 
/ (3|0x1\.0000000000001p3) [-+] 
\((1|-0\.5) / [^ ]* [-+] 
(<<|>>)=? \(1 << \(
<< \(1<<63\)
\(1 << .* >> 62
0x1p75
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
strconv\.Itoa\(
strconv\.Format(Int|Uint)\(.*, 16\)
strconv\.FormatBool\(
fmt\.Sprintf\(.*%[-+]?[0-9]*d
fmt\.Sprintf\(.*%0[0-9]+[dx]
fmt\.Sprintf\(.*%-?[0-9]+s
fmt\.Sprintf\(.*%[0-9]*t
fmt\.Sprintf\(.*%c
fmt\.Sprintf\(.*%%
fmt\.Sprint\(
strings\.Has(Prefix|Suffix)\(
strings\.Trim(Prefix|Suffix)\(
strings\.Trim(Left|Right)?\(
strings\.TrimSpace\(
strings\.To(Upper|Lower)\(
strings\.(Contains|Index|IndexByte)\(
strings\.Repeat\(
strings\.ReplaceAll\(
strings\.Join\(\[
strings\.Join\(v
\.WriteString\(
\.Write(Byte|Rune)\(
fmt\.Fprint(f)?\(&
\.Reset\(\)
^switch s \{
^s \+= 
\[k:
\[:1\]
[a-z0-9] < [a-z(]
^for i, r := range
string\(append\(\[]byte
string\(\[]rune\(
string\(\[]byte\(
string\(rune\(
rune\(m%0x120000\)
(min|max)\([^,]*(d|s|c|"[^"]*")\)*, 
labels\[
codes\[
changes\[
checks\[
^if x\.is\(
Name\(.*\.Twice\(
perByte\(
orSelf\(nil
surround\(
^v[0-9]+ = (surround|strange|func)
^for i := range len\(
slices\.IndexFunc\(
^v[0-9]+f := \[]func\(\) int
, d string, 
^d = (odd|real)\(d\)$
^d = edge\(d\)$
^d = few\(d\)$
^for i, r := range (d|(odd|edge)\(d\)) \{
0x7fe\+k
0x10fffd\+k
"(922337203685477580|1844674407370955161)" \+ nearly
utf8\.RuneCountInString\(
utf8\.ValidString\(
utf8\.DecodeRuneInString\(
utf8\.DecodeLastRuneInString\(
utf8\.Rune(Start|Len)\(
strings\.(Contains|Index)Any\(
strings\.(Contains|Index)Rune\(
strings\.(Contains|Index)\([^"]*, [a-z(]
strings\.Count\(
strings\.LastIndex\(
strings\.Cut\(
strings\.EqualFold\(
strings\.Fields\(
strings\.Split\(
strconv\.Atoi\(
\(nearly\(d\)
strconv\.Parse.*\(atLimit\(n\)
strings\.Count\(few\(d\), "a(a|ba)"\)
utf8\.ValidString\(odd\(d\[:min
strconv\.ParseInt\(.*, 10, (0|8|64)\)
strconv\.ParseUint\(.*, 10, (16|64)\)
len\(\[]rune\(
unicode\.Is(Digit|Letter|Upper|Lower)\(
unicode\.IsSpace\(
unicode\..*\(rune\(edges\[
unicode\.To(Upper|Lower)\(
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
# Only where Go may round once, such as with GOAMD64=v3. The generator writes a few products without a conversion then.
joined=$(grep -c 'join this product or quotient' why) || true
[ "$joined" -eq 0 ] || [ $((joined * 3)) -le "${2:-1100}" ] || { echo "$joined functions with products can't be read" >&2; exit 1; }
grep -v 'join this product or quotient' why > rest || true
mv ./rest ./why
# Go 1.24 to 1.26 only.
skipped=$(grep -c '"go1\.2[4-6][^ ]* can skip this array' why) || true
[ $((skipped * 20)) -le "${2:-1100}" ] || { echo "$skipped functions with arrays can't be read" >&2; exit 1; }
grep -v '"go1\.2[4-6][^ ]* can skip this array' why > rest || true
mv ./rest ./why
if grep -v 'is changed in this function and also shared\|replacing a slice and then writing into the old one\|could be called before or after that\|used as a value can'\''t read\|Go leaves open whether a panic' why | cut -c1-300 | grep . >&2; then exit 1; fi
# In a few functions, a panic can come before a call that may not end. One that is skipped can also be called by another.
open=$(grep 'Go leaves open whether a panic' why | grep -c '\$call"') || true
[ "$open" -le $((1 + ${2:-1100} / 25)) ] && [ "$refused" -le $((shares + open + again + joined + skipped * 2)) ] || { echo "$refused functions can't be read, but only $shares give a slice that changes a second name, and $open leave the order of a panic open" >&2; exit 1; }
