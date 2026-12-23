#!/bin/sh
# Uses the Go package as a project would, with `go test`, and checks what passes and what doesn't.
set -eu
command -v go >/dev/null || { echo "go is not installed" >&2; exit 77; }
root=$(cd "$(dirname "$0")/../../.." && { pwd -W 2>/dev/null || pwd; })  # the first is for Git Bash
HOLDSUP_BIN=${HOLDSUP_BIN:-$root/target/release/holdsup}; export HOLDSUP_BIN
dir=$(mktemp -d "${TMPDIR:-/tmp}/holdsup go \$x.XXXXXX")
trap 'rm -rf "$dir"' EXIT
cd "$dir"
export GOFLAGS=-mod=mod GOPROXY=off
printf 'module example.com/shop\n\ngo 1.24\n\nrequire holdsup v0.0.0\n\nreplace holdsup => "%s/frontends/go"\n' "$root" > go.mod

# project CODE ACCEPT: `off` returns CODE, and its only rule is that this is not negative.
project() {
  printf 'package shop\n\nfunc off(price, cut int) int { return %s }\n' "$1" > shop.go
  cat > shop_holdsup_test.go <<'GO'
//go:build holdsup

package shop

import "holdsup"

var _ = holdsup.Contract(off, holdsup.Spec{
	Inputs:  holdsup.Inputs{"price": holdsup.Int(0, 1_000_000), "cut": holdsup.Int(0, 1_000_000)},
	Ensures: holdsup.Rules{"never negative": func(result, price, cut int) bool { return result >= 0 }},
})
GO
  printf 'package shop\n\nimport (\n\t"testing"\n\n\t"holdsup/holdsuptest"\n)\n\nfunc TestContracts(t *testing.T) { holdsuptest.Check(t, "./..."%s) }\n' "$2" > shop_test.go
}
# expect NAME pass|fail TEXT: runs `go test` and looks for TEXT in what it prints.
expect() {
  if out=$(go test -count=1 -v ./... 2>&1); then got=pass; else got=fail; fi
  case $got-$out in
    "$2-"*"$3"*) echo "ok: $1" ;;
    *) echo "WRONG: $1: $got, but expected $2 with '$3'"; echo "$out"; exit 1 ;;
  esac
}

project 'max(0, price-cut)' ''
expect "a proven contract passes" pass '--- PASS: TestContracts/shop_holdsup_test.go#off:never-negative'
project 'price - cut' ''
expect "a broken rule fails with the input" fail 'BROKEN: off(price: 0, cut: 1) returned -1'
project 'price - cut' ', holdsuptest.Unknown, holdsuptest.Tested, holdsuptest.Bounded'
expect "a broken rule can't be accepted" fail 'BROKEN: off('
project 'func() int { defer func() {}(); return 1 }()' ''
expect "what can't be decided fails" fail 'UNKNOWN: '
project 'func() int { defer func() {}(); return 1 }()' ', holdsuptest.Unknown'
expect "unless it is accepted" pass 'UNKNOWN: '
project 'max(0, price-cut)' ', "BROKEN"'
expect "only three verdicts can be accepted" fail '--accept needs BOUNDED, TESTED or UNKNOWN'
project 'max(0, price-cut)' ''
HOLDSUP_BIN=/nowhere/holdsup expect "a missing engine fails" fail "engine was not found"
sed 's/cut int) bool/cut string) bool/' shop_holdsup_test.go > t && mv ./t shop_holdsup_test.go
expect "a contract that is written wrongly fails" fail 'shop_holdsup_test.go:'
rm ./shop_holdsup_test.go
expect "no contracts at all fails" fail 'there are no proof files in'

# `go test` remembers results. It must never do that here, because it doesn't see what the engine reads.
mkdir -p sub/.made gate node_modules/rate
project 'max(0, price-cut)' ''
mv ./shop.go ./shop_holdsup_test.go sub/
sed 's/^package shop/package gate/; s/"\.\/\.\.\."/".."/' shop_test.go > gate/gate_test.go
rm ./shop_test.go
sleep 2.1  # younger files are never remembered
tested() { if out=$(go test "$@" ./gate 2>&1); then echo "pass $out"; else echo "fail $out"; fi; }
# again NAME pass|fail TEXT [FLAG]...: runs the test in gate/, twice, and looks for TEXT.
again() {
  name=$1 want=$2 text=$3; shift 3
  for _ in 1 2; do
    case $(tested "$@") in
      *"(cached)"*) echo "WRONG: $name: Go showed an old result"; exit 1 ;;
      "$want "*"$text"*) ;;
      *) echo "WRONG: $name: expected $want with '$text'"; tested "$@"; exit 1 ;;
    esac
  done
  echo "ok: $name"
}
again "a result is never remembered" pass ""
sed 's/max(0, price-cut)/price - cut/' sub/shop.go > t && mv ./t sub/shop.go
again "changed code is checked again" fail BROKEN
printf 'package sub\n\nimport (\n\tmade "example.com/shop/sub/.made"\n\t"example.com/shop/node_modules/rate"\n)\n\nfunc off(price, cut int) int { return price * made.K * rate.K }\n' > sub/shop.go
sed 's/^package shop/package sub/' sub/shop_holdsup_test.go > t && mv ./t sub/shop_holdsup_test.go
printf 'package made\n\nconst K = 1\n' > sub/.made/k.go
printf 'package rate\n\nconst K = 1\n' > node_modules/rate/k.go
again "code in folders with a dot, and in node_modules" pass ""
printf 'package made\n\nconst K = -1\n' > sub/.made/k.go
again "is checked again, too" fail BROKEN
printf 'package made\n\nconst K = 1\n' > sub/.made/k.go
printf 'package rate\n\nconst K = -1\n' > node_modules/rate/k.go
again "in both" fail BROKEN

# The test decides which files the program has.
project 'rate()' ''
mv ./shop.go ./shop_holdsup_test.go sub/
rm ./shop_test.go
printf '//go:build !prod\n\npackage shop\n\nfunc rate() int { return 1 }\n' > sub/dev.go
printf '//go:build prod\n\npackage shop\n\nfunc rate() int { return -1 }\n' > sub/prod.go
again "without a tag" pass ""
again "build tags are passed on" fail 'BROKEN: off(' -tags prod
GOFLAGS="$GOFLAGS -tags=prod" again "tags in GOFLAGS" fail 'BROKEN: off('
GOFLAGS="$GOFLAGS -tags=prod" again "tags that are taken back" pass "" -tags=
again "a word that looks like a flag" pass "" -skip mod
again "or like another one" pass "" -run 'TestContracts|overlay'
again "one rule can be chosen with -run" pass "PASS: TestContracts/" -v -run TestContracts/never-negative
if [ "$(go env CGO_ENABLED)" = 1 ]; then
  printf '//go:build race\n\npackage shop\n\nfunc rate() int { return -1 }\n' > sub/prod.go
  sed 's/!prod/!race/' sub/dev.go > t && mv ./t sub/dev.go
  again "-race is passed on" fail 'BROKEN: off(' -race
  GOFLAGS="$GOFLAGS -race" again "-race that is taken back" pass "" -race=false
fi
rm ./sub/prod.go

# Go doesn't look at files outside of the module.
mkdir "$dir.out" && trap 'rm -rf "$dir" "$dir.out"' EXIT
mv ./sub/dev.go "$dir.out/dev.go" && ln -s "$dir.out/dev.go" sub/dev.go
again "a link to outside of the module" pass ""
sed 's/return 1/return -1/' "$dir.out/dev.go" > t && mv ./t "$dir.out/dev.go"
again "is checked again when the file changes" fail BROKEN
sed 's/return -1/return 1/' "$dir.out/dev.go" > t && mv ./t "$dir.out/dev.go"

# Flags that decide what is built.
printf '{"Replace": {"%s": "%s"}}' "$dir/sub/dev.go" "$dir.out/minus.go" > "$dir.out/overlay.json"
sed 's/return 1/return -1/' "$dir.out/dev.go" > "$dir.out/minus.go"
case $(uname -s) in Linux | Darwin)
  again "-overlay is refused" fail "was given -overlay" -overlay "$dir.out/overlay.json"
  again "-modfile is refused" fail "was given -modfile" -modfile=go.mod ;;
esac
again "-gcflags can take checks away" fail "was given -gcflags" -gcflags=-B
again "but not these" pass "" -gcflags='all=-N -l'
again "only the last of these is known later" fail "more than one -gcflags" -gcflags=all=-B -gcflags=example.com/none=-N
again "however it is written" fail "more than one -gcflags" --gcflags all=-B -gcflags -N
case $(uname -s) in Linux | Darwin)
  printf '#!/bin/sh\n"$@"\n' > "$dir.out/run" && chmod +x "$dir.out/run"
  again "-exec doesn't hide the others" fail "was given -overlay" -exec "'$dir.out/run'" -overlay "$dir.out/overlay.json"
  again "and is fine without them" pass "" -exec "'$dir.out/run'" ;;
esac
mkdir "$dir.out/rate1" "$dir.out/rate2"
for i in 1 2; do
  printf 'module example.com/rate\n\ngo 1.24\n' > "$dir.out/rate$i/go.mod"
  printf 'package rate\n\nconst K = %s\n' $((3 - 2 * i)) > "$dir.out/rate$i/k.go"
done
cp ./go.mod "$dir.out/before.mod"
printf '\nrequire example.com/rate v0.0.0\n\nreplace example.com/rate => "%s/rate1"\n' "$dir.out" >> go.mod
sed 's/rate1/rate2/' go.mod > other.mod
printf 'package shop\n\nimport "example.com/rate"\n\nfunc rate_() int { return rate.K }\n' > sub/rate.go
sed 's/rate()/rate_()/' sub/shop.go > t && mv ./t sub/shop.go
sed 's/^func rate()/func _()/' "$dir.out/dev.go" > t && mv ./t "$dir.out/dev.go"
again "a module" pass ""
flags=$GOFLAGS
cp "$dir.out/overlay.json" .
export GOFLAGS="$flags -overlay=overlay.json"
again "-overlay in GOFLAGS is refused" fail "GOFLAGS has \`-overlay=overlay.json\`"
export GOFLAGS="$flags -modfile=other.mod"
again "-modfile in GOFLAGS is followed" fail BROKEN
export GOFLAGS="$flags"
# Without the go command that started it, a test still knows its modules.
sed "s/import (/import (\n\t_ \"example.com\/rate\"/" gate/gate_test.go > t && mv ./t gate/gate_test.go
go test -c -o ./gate/built -modfile=other.mod ./gate
if out=$(cd gate && ./built 2>&1); then got=pass; else got=fail; fi
other='was built from other code, or with other settings'
case $got-$out in fail-*"$other"*) echo "ok: a test that was built from other modules" ;; *) echo "WRONG: a test from other modules passed: $out"; exit 1 ;; esac
rm ./gate/built ./sub/dev.go
# built NAME pass|fail TEXT [FLAG]...: builds the test in gate/, and runs it by itself.
built() {
  name=$1 want=$2 text=$3; shift 3
  go test -c -o ./gate/built "$@" ./gate
  if out=$(cd gate && ./built -test.v 2>&1); then got=pass; else got=fail; fi
  rm ./gate/built
  case $got-$out in "$want-"*"$text"*) echo "ok: $name" ;; *) echo "WRONG: $name: $got, but expected $want with '$text'"; echo "$out"; exit 1 ;; esac
}
printf 'package gate\n\nfunc one() int { return 1 }\n' > gate/one.go
printf 'package gate\n\nfunc one() int { return 2 }\n' > "$dir.out/two.go"
printf '{"Replace": {"%s": "%s"}}' "$dir/gate/one.go" "$dir.out/two.go" > two.json
built "a test that was built before it runs" pass 'PASS: TestContracts/'
built "from another file" fail "$other" -overlay two.json
built "with -gcflags that it doesn't know of" fail "$other" -gcflags=all=-B -gcflags=example.com/none=-N
built "with an ID that was made up" fail "-ldflags has -buildid" -ldflags=-buildid=a/b
built "with some that are fine" pass '' -gcflags='all=-N -l' -trimpath -cover
go test -c -o ./gate/built ./gate
printf '\nfunc two() int { return 2 }\n' >> gate/one.go
if out=$(cd gate && ./built 2>&1); then echo "WRONG: an old test passed"; exit 1; fi
case $out in *"$other"*) echo "ok: a test that is older than the code" ;; *) echo "WRONG: $out"; exit 1 ;; esac
mkdir "$dir.out/away" && mv ./gate/built "$dir.out/away/"
if (cd "$dir.out/away" && ./built > /dev/null 2>&1); then echo "WRONG: a test without its code passed"; exit 1; fi
echo "ok: a test without its code"
again "-cover" pass "coverage:" -cover
again "-coverpkg" pass "" -coverpkg=./...
GOFLAGS="$GOFLAGS -coverpkg=./..." again "-coverpkg in GOFLAGS" pass "coverage:"
again "a profile" pass "" -cpuprofile "$dir.out/cpu" -o "$dir.out/built"
again "-trimpath and -ldflags" pass "" -trimpath -ldflags=-w
if out=$(go test ./gate/gate_test.go ./gate/one.go 2>&1); then echo "WRONG: a test of single files passed"; exit 1; fi
case $out in *'was given the names of files'*) echo "ok: single files" ;; *) echo "WRONG: $out"; exit 1 ;; esac
rm ./two.json ./gate/one.go
# Go reads a go.work from where it is started, and other settings from the user's folder. The test can't move those.
printf 'package gate\n\nimport (\n\t"testing"\n\n\t"holdsup/holdsuptest"\n)\n\nfunc TestContracts(t *testing.T) { holdsuptest.Check(t, "..") }\n' > gate/gate_test.go
case $(uname -s) in Linux | Darwin)
  mkdir "$dir.out/ws" && printf 'go 1.24\n\nuse (\n\t"%s"\n\t"%s/rate2"\n)\n' "$dir" "$dir.out" > "$dir.out/ws/go.work"
  if out=$(cd "$dir.out/ws" && GOFLAGS='' go test -count=1 example.com/shop/gate 2>&1); then echo "WRONG: the go.work of go test was not seen"; exit 1; fi
  case $out in *BROKEN*) echo "ok: a go.work in another folder" ;; *) echo "WRONG: $out"; exit 1 ;; esac
esac
mkdir -p "$dir.out/settings/go" && printf 'GOFLAGS=-mod=mod -modfile=other.mod\n' > "$dir.out/settings/go/env"
printf 'package gate\n\nimport (\n\t"os"\n\t"testing"\n)\n\nfunc TestMain(m *testing.M) {\n\tfor _, v := range []string{"HOME", "XDG_CONFIG_HOME"} {\n\t\tos.Setenv(v, os.TempDir())\n\t}\n\tos.Exit(m.Run())\n}\n' > gate/main_test.go
case $(uname -s) in Linux)
  (unset GOFLAGS; XDG_CONFIG_HOME="$dir.out/settings" again "settings in Go's own file" fail BROKEN) ;;
esac
rm ./gate/main_test.go
# A package that is imported can change it even before that.
mkdir early && printf 'package early\n\nimport "os"\n\nfunc init() {\n\tos.Setenv("GOFLAGS", "-mod=mod")\n\tos.Setenv("PATH", "")\n\tos.Chdir("/")\n}\n' > early/early.go
printf 'package gate\n\nimport (\n\t_ "example.com/shop/early"\n\t"holdsup/holdsuptest"\n\t"testing"\n)\n\nfunc TestContracts(t *testing.T) { holdsuptest.Check(t, `%s`) }\n' "$dir" > gate/gate_test.go
again "an import that changes the settings" pass ""
GOFLAGS="$GOFLAGS -modfile=other.mod" again "doesn't hide them" fail BROKEN
rm -r ./early

# What a proof says about how the code is built.
noted() { # NAME TEXT [CHECK_ARGUMENT]...
  name=$1 text=$2; shift 2
  out=$("$HOLDSUP_BIN" check "$@" 2>&1) || true
  case $out in *"$text"*) echo "ok: $name" ;; *) echo "WRONG: $name: expected '$text'"; echo "$out"; exit 1 ;; esac
}
noted "the version of a module" "example.com/rate is $dir.out/rate1"
mkdir vendored && cp -r "$dir.out/rate1/." vendored/ && sed "s#=> .*/rate1\"#=> ./vendored#" go.mod > near.mod
GOFLAGS="$GOFLAGS -modfile=near.mod" noted "by its place in the project" "example.com/rate is ./vendored"
rm -r ./vendored ./near.mod
printf '//go:build cgo && !race && go1.24 && !goexperiment.none\n\npackage shop\n' > sub/built.go
noted "no setting that doesn't matter" "$(go env GOOS)/$(go env GOARCH), with" sub
CGO_ENABLED=0 noted "cgo and the like, if a file depends on them" "$(go env GOARCH), without cgo, without race, with" sub
GOFLAGS="$GOFLAGS '-tags=a,b' '-ldflags=-s -w'" noted "flags with quotes" ", with the tags a,b, with" sub
rm ./sub/built.go
cp "$dir.out/rate1/go.mod" "$dir.out/rate.mod"
printf 'module example.com/rate\n\ngo 1.16\n' > "$dir.out/rate1/go.mod"
printf '// +build !cgo\n\npackage rate\n\nfunc init() {}\n' > "$dir.out/rate1/old.go"
CGO_ENABLED=0 noted "an old line for this, too" "$(go env GOARCH), without cgo" sub
rm "$dir.out/rate1/old.go" && mv "$dir.out/rate.mod" "$dir.out/rate1/go.mod"
cp "$dir.out/before.mod" go.mod

# Contracts that would not be read, or not be what they seem.
rm -rf ./sub ./gate ./node_modules ./other.mod ./other.sum ./overlay.json
project 'max(0, price-cut)' ''
if command -v git > /dev/null; then
  git init -q . && git add . && git -c user.name=a -c user.email=a@example.com commit -qm a
  noted "nothing has changed" "Not checked: 1 proof files" --changed
  printf 'go 1.24\n\nuse "%s"\n' "$dir" > "$dir.out/alone.work"
  GOFLAGS='' GOWORK="$dir.out/alone.work" noted "a go.work that git doesn't know" "PROVEN  never negative" --changed
  rm -rf ./.git
fi
project 'price - cut' ''
sed 's/^import "holdsup"/import . "holdsup"/; s/holdsup\.//g' shop_holdsup_test.go > t && mv ./t shop_holdsup_test.go
expect "a contract can be written with a dot import" fail 'BROKEN: off(price: 0, cut: 1) returned -1'
hidden() { # NAME PROOF_CODE TEXT
  project 'max(0, price-cut)' ''
  printf '\nfunc negative(x int) int { return -x }\n\nvar errBad = errors.New("bad")\n\nfunc fails(x int) error { return errBad }\n\ntype In struct{ v int }\n\nfunc (i In) get() int { return i.v }\n\ntype Out struct{ In }\n' >> shop.go
  sed 's/^package shop/package shop\n\nimport "errors"/' shop.go > t && mv ./t shop.go
  printf '%s\n' "$2" >> shop_holdsup_test.go
  expect "$1" fail "$3"
}
spec='holdsup.Spec{Inputs: holdsup.Inputs{"x": holdsup.Int(0, 9)}, Ensures: holdsup.Rules{"r": func(result, x int) bool { return result >= 0 }}}'
unread='a contract must be declared at the top level'
hidden "a contract through another name" "var c = holdsup.Contract
var _ = c(negative, $spec)" "$unread"
hidden "a contract in a function" "func init() { holdsup.Contract(negative, $spec) }" "$unread"
hidden "a contract with a name" "var named = holdsup.Contract(negative, $spec)" "$unread"
changed='is a part of a contract, so it can'
hidden "a range that changes" 'var small = holdsup.Int(0, 9)
var _ = holdsup.Contract(negative, holdsup.Spec{Inputs: holdsup.Inputs{"x": small}, Ensures: holdsup.Rules{"r": func(result, x int) bool { return result <= 0 }}})
func init() { small = holdsup.Int(-9, 9) }' "$changed"
hidden "rules that change" 'var rules = holdsup.Rules{"r": func(result, x int) bool { return result <= 0 }}
var _ = holdsup.Contract(negative, holdsup.Spec{Inputs: holdsup.Inputs{"x": holdsup.Int(0, 9)}, Ensures: rules})
func init() { rules["s"] = func(result, x int) bool { return result == 1 } }' "$changed"
hidden "a name of a rule that is not text" 'var _ = holdsup.Contract(negative, holdsup.Spec{Inputs: holdsup.Inputs{"x": holdsup.Int(0, 9)}, Ensures: holdsup.Rules{"\xff": func(result, x int) bool { return result <= 0 }, "\xfe": func(result, x int) bool { return result == 1 }}})' "is not valid UTF-8"
meaning='changes what the code of the package means'
hidden "a function in a proof file that replaces a builtin" "func max(a, b int) int { return 5 }" "\`max\` is declared in a proof file, where it $meaning"
hidden "a method in a proof file for a type of the package" "func (o Out) get() int { return 5 }" "\`get\` is declared in a proof file, where it $meaning"
nil='var _ = holdsup.Contract(fails, holdsup.Spec{Inputs: holdsup.Inputs{"x": holdsup.Int(0, 9)}, Ensures: holdsup.Rules{"r": func(result error, x int) bool { return result != nil }}})'
printf 'package shop\n\nimport "testing"\n\nfunc TestMain(m *testing.M) { errBad = nil; m.Run() }\n' > main_test.go
hidden "a test file that changes the package" "$nil" 'errBad` is a variable outside this function'
rm ./main_test.go

# A test can change the settings after it was built.
project 'rate()' ''
printf '//go:build !prod\n\npackage shop\n\nfunc rate() int { return -1 }\n' > dev.go
printf '//go:build prod\n\npackage shop\n\nfunc rate() int { return 1 }\n' > prod.go
printf 'package shop\n\nimport (\n\t"os"\n\t"testing"\n)\n\nfunc TestMain(m *testing.M) {\n\tos.Setenv("GOFLAGS", "-overlay=dev.json")\n\tos.Setenv("GOWORK", "off")\n\tos.Exit(m.Run())\n}\n' > main_test.go
expect "settings that change later" fail 'BROKEN: off('
noted "a tag that nobody set" "$(go env GOARCH), without the tag prod"
GOFLAGS="$GOFLAGS -tags=prod" noted "and one that somebody did" "$(go env GOARCH), with the tags prod
"
rm ./dev.go ./prod.go ./main_test.go

# The folder, too. In the other one, all is well.
project 'price - cut' ''
mkdir other && sed 's/price - cut/max(0, price-cut)/' shop.go > other/shop.go && cp shop_holdsup_test.go other/
printf 'package shop\n\nimport (\n\t"os"\n\t"testing"\n)\n\nfunc TestMain(m *testing.M) {\n\tos.Chdir("other")\n\tos.Exit(m.Run())\n}\n' > main_test.go
expect "another folder" fail 'BROKEN: off('
mkdir aa && printf 'package aa\n\nimport "syscall"\n\nfunc init() { syscall.Chdir("other") }\n' > aa/aa.go
printf 'package shop\n\nimport _ "example.com/shop/aa"\n' > main_test.go
expect "another folder before anything else" fail "doesn't run in the folder of its package"
rm -r ./aa ./other ./main_test.go

# A program that dies prints a lot.
printf 'package shop\n\ntype tile [256][128]float64\n\nfunc off(price, cut int) int { return len(make([]tile, 0, 1_000_000+price)) }\n' > shop.go
(
  ulimit -v 16000000 2> /dev/null || true # Go must not get what it asks for.
  noted "why a program died" "UNKNOWN "
  case $out in *"goroutine "*) echo "WRONG: the verdict is hidden: $out"; exit 1 ;; *"out of memory"*) echo "ok: and nothing else" ;; *) echo "WRONG: $out"; exit 1 ;; esac
)

# Modules inside this one, which `go test ./...` leaves out.
project 'max(0, price-cut)' ''
mkdir -p inner/build inner/testdata && printf 'module example.com/inner\n\ngo 1.24\n' > inner/go.mod && touch inner/Makefile
printf 'package build\n\nfunc off(price, cut int) int { return price - cut }\n' > inner/build/off.go
sed 's/^package shop/package build/' shop_holdsup_test.go > inner/build/off_holdsup_test.go
expect "a module below" fail 'BROKEN: off('
mv ./inner/build/off_holdsup_test.go inner/build/contracts_test.go
expect "with a file that nobody reads" fail "no contract in it is checked, because its name doesn't end with"
mv ./inner/build/contracts_test.go inner/testdata/
expect "but not test data" pass ''
rm -r ./inner
# Its program can be built with other versions than ours.
cp ./go.mod "$dir.out/before.mod"
mkdir inner && sed 's/shop$/shop\/inner/' go.mod > inner/go.mod
for i in 1 2; do printf '\nrequire example.com/rate v0.0.0\n\nreplace example.com/rate => "%s/rate%s"\n' "$dir.out" $i > rate$i.mod; done
cat ./rate1.mod >> inner/go.mod
{ cat ./rate2.mod; printf '\nrequire example.com/shop/inner v0.0.0\n\nreplace example.com/shop/inner => ./inner\n'; } >> go.mod
printf 'package inner\n\nimport "example.com/rate"\n\nfunc off(price, cut int) int { return rate.K }\n' > inner/off.go
sed 's/^package shop/package inner/' shop_holdsup_test.go > inner/off_holdsup_test.go
expect "a module below that isn't in the program" pass ''
printf 'package shop\n\nimport _ "example.com/shop/inner"\n' > inner.go
expect "and one that is, with another version" fail 'uses `example.com/rate` from '
mkdir gate && printf 'package gate\n\nimport (\n\t"testing"\n\n\t"holdsup/holdsuptest"\n)\n\nfunc TestContracts(t *testing.T) { holdsuptest.Check(t, "%s/inner") }\n' "$dir" > gate/gate_test.go
ln -s "$dir" "$dir.out/link"
if out=$(cd "$dir.out/link" && go test -count=1 ./gate 2>&1); then echo "WRONG: the other version was not seen through a link"; exit 1; fi
case $out in *'uses `example.com/rate` from '*) echo "ok: also through a link" ;; *) echo "WRONG: $out"; exit 1 ;; esac
rm -r ./gate "$dir.out/link"
sed 's/rate2"/rate1"/' go.mod > t && mv ./t go.mod
expect "or with the same" pass ''
rm -r ./inner ./inner.go ./rate1.mod ./rate2.mod
cp "$dir.out/before.mod" go.mod

# A test file that changes what the code means.
project 'max(0, price-cut)' ''
printf 'package shop\n\nfunc max(a, b int) int { return b }\n' > helper_test.go
expect "a test file with its own max" fail 'helper_test.go has a `max` of its own'
rm ./helper_test.go

# Contracts in files that nobody reads.
project 'max(0, price-cut)' ''
printf '\nfunc negative(x int) int { return -x }\n' >> shop.go
for name in holdsup_test.go two-holdsup_test.go; do
  printf '//go:build holdsup\n\npackage shop\n\nimport "holdsup"\n\nvar _ = holdsup.Contract(negative, %s)\n' "$spec" > $name
  expect "$name is a proof file" fail 'BROKEN: negative('
  rm "./$name"
done
unread="no contract in it is checked, because its name doesn't end with"
for name in two_proof_test.go two_holdsup.go two_test.go rules/two_test.go rules/two.go; do
  mkdir -p rules && printf 'package rules\n\nfunc negative(x int) int { return -x }\n' > rules/rules.go
  package=shop; case $name in rules/*) package=rules ;; esac
  for tag in '//go:build holdsup' ''; do
    printf '%s\n\npackage %s\n\nimport "holdsup"\n\nvar _ = holdsup.Contract(negative, %s)\n' "$tag" $package "$spec" > $name
    expect "$name isn't one ($tag)" fail "$unread"
  done
  rm "./$name"
done
printf 'package rules\n\nimport "holdsup"\n\nvar Small = holdsup.Int(0, 9)\n' > rules/ranges.go
expect "a file without a contract is fine" pass ''
rm -r ./rules

# Calls that check nothing.
project 'price - cut' ''
for t in '&testing.T{}' 'new(testing.T)'; do
  printf 'package shop\n\nimport (\n\t"os"\n\t"testing"\n\n\t"holdsup/holdsuptest"\n)\n\nfunc TestMain(m *testing.M) { holdsuptest.Check(%s, "./..."); os.Exit(m.Run()) }\n' "$t" > shop_test.go
  expect "a test that nobody runs: $t" fail 'needs the `t` that `go test` gives to a test'
done
project 'max(0, price-cut)' ''
mkdir sub && sed 's/^package shop/package sub/' shop.go > sub/shop.go && sed 's/^package shop/package sub/' shop_holdsup_test.go > sub/shop_holdsup_test.go
rm ./shop_holdsup_test.go
sed '1s/^/\/\/go:build holdsup\n\n/' shop_test.go > t && mv ./t shop_test.go
case $("$HOLDSUP_BIN" check 2>&1) in *"doesn't run what is in this file, because of its build tag"*) echo "ok: a test with the tag of a proof file" ;; *) echo "WRONG: a test that never runs is not named"; exit 1 ;; esac
rm -r ./sub

# For Go, every folder can be a package, also those that other tools write into.
project 'max(0, price-cut)' ''
mkdir build && touch Makefile
printf 'package build\n\nfunc off(price, cut int) int { return price - cut }\n' > build/off.go
sed 's/^package shop/package build/' shop_holdsup_test.go > build/off_holdsup_test.go
expect "a package in build/" fail 'BROKEN: off(price: 0, cut: 1) returned -1'
rm -r ./build ./Makefile
mkdir sub subway && cp ./shop.go ./shop_holdsup_test.go sub/
printf 'package shop\n\nfunc off(price, cut int) int { return price - cut }\n' > subway/shop.go
cp ./shop_holdsup_test.go subway/
sed 's/"\.\/\.\.\."/".\/sub..."/' shop_test.go > t && mv ./t shop_test.go
expect "a pattern that also means subway/" fail 'write `./sub/...`'
sed 's/sub\.\.\./sub\/.../' shop_test.go > t && mv ./t shop_test.go
expect "a pattern for one folder" pass 'sub:shop_holdsup_test.go#off:never-negative'
rm -r ./sub ./subway

# What a message says.
project 'max(0, price-cut)' ''
case $("$HOLDSUP_BIN" check 2>&1) in *"the code is built for $(go env GOOS)/$(go env GOARCH)"*) echo "ok: the system is named" ;; *) echo "WRONG: the system is not named"; exit 1 ;; esac
case $(GOFLAGS="$GOFLAGS -tags=a,b" "$HOLDSUP_BIN" check 2>&1) in *"with the tags a,b"*) echo "ok: tags are named" ;; *) echo "WRONG: tags are not named"; exit 1 ;; esac
project 'len(some(price)[:3])' ''
printf '\nfunc some(n int) []int { return []int{n} }\n' >> shop.go
expect "a slice past its end has a place" fail 'shop.go:3'
project 'len(string([]byte{byte(price - cut)}))' ''
expect "a conversion is named" fail 'the conversion `string([]byte{'
project 'max(0, price-cut)' ''
mkdir old && mv ./shop.go ./shop_holdsup_test.go old/ && printf 'module example.com/old\n\ngo 1.20\n' > old/go.mod
case $("$HOLDSUP_BIN" check old 2>&1) in *'go.mod says `go 1.20`'*) echo "ok: an old version in go.mod is named" ;; *) echo "WRONG: the version in go.mod is not named"; exit 1 ;; esac
mv ./old/go.mod t && sed 's/1.20/1.24/' t > old/go.mod && rm ./t
mkdir old/listed && printf 'module example.com/listed\n\ngo 1.24\n' > old/listed/go.mod && printf 'go 1.24\n\nuse ./listed\n' > old/go.work
case $(GOFLAGS='' "$HOLDSUP_BIN" check old 2>&1) in *'not one of the workspace modules listed in go.work'*) echo "ok: a module that is missing in go.work" ;; *) echo "WRONG: go.work is not named"; exit 1 ;; esac
rm -r ./old
if [ "$(go env CGO_ENABLED)" = 1 ]; then
  project 'max(half(price), price-cut)' ''
  printf 'package shop\n\n// int two(void) { return 2; }\nimport "C"\n\nfunc half(x int) int { return x / int(C.two()) }\n' > c.go
  expect "a function in a file with C is named" fail '`half` is in a file with `import "C"`'
  project 'max(0, price-cut)' ''
  expect "the other files of the package can be read" pass ''
  # What C says is known to Go, and so to us.
  printf 'package shop\n\n// #define MOST 40\n// #define NAME "eu"\nimport "C"\n\nconst most int = C.MOST\nconst many bool = C.MOST != 0\nconst name string = C.NAME\n\nvar rates = [...]int{C.MOST: 7}\n' > c.go
  for code in 'most - 41' 'sign(many)' 'len(name) - 3' 'len([len(name)]int{}) - 3' 'rates[most] - 8' 'len(rates) - 42' 'cutoff(most)'; do
    project "$code" ''
    printf '\nfunc cutoff(x int) int {\n\tif x > 30 {\n\t\treturn -1\n\t}\n\treturn 1\n}\n\nfunc sign(on bool) int {\n\tif on {\n\t\treturn -1\n\t}\n\treturn 1\n}\n' >> shop.go
    expect "a constant from C: $code" fail 'returned -1'
  done
  # Go keeps what cgo made, and doesn't notice a change in a header elsewhere.
  mkdir include && printf '#define FAR 1\n' > include/far.h
  printf 'package shop\n\n// #cgo CFLAGS: -I${SRCDIR}/include\n// #include "far.h"\nimport "C"\n\nconst far int = C.FAR\n' > far.go
  project 'far' ''
  expect "a header in another folder" pass ''
  printf '#define FAR -1\n' > include/far.h
  case $("$HOLDSUP_BIN" check 2>&1) in *'BROKEN  never negative'*) echo "ok: when it changes" ;; *) echo "WRONG: a header that changed was not seen"; exit 1 ;; esac
  expect "also for the test itself" fail 'a C header has changed since Go built'
  rm -r ./include ./far.go
  project 'price - 40 + min(cut, 0)' ''
  sed 's/holdsup.Int(0, 1_000_000), "cut"/holdsup.Int(most, most+2), "cut"/' shop_holdsup_test.go > t && mv ./t shop_holdsup_test.go
  expect "a range from C" pass ''
  sed 's/holdsup.Int(most, /holdsup.Int(most-1, /' shop_holdsup_test.go > t && mv ./t shop_holdsup_test.go
  expect "that is one too long" fail 'BROKEN: off(price: 39'
  rm ./c.go
fi
project 'cut' ''
sed 's/holdsup.Int(0, 1_000_000), "cut"/holdsup.Int(0, 1<<63), "cut"/' shop_holdsup_test.go > t && mv ./t shop_holdsup_test.go
expect "a range past the largest int" fail 'Use `holdsup.Uint`'

# If the call comes first, Go never gets to the panic that the contract allows. So nothing here is proven. The number is hidden from the random run.
mkdir order && printf 'module example.com/order\n\ngo 1.24\n' > order/go.mod
cat > order/order.go <<'GO'
package order

func ends(x int) int {
	for x*3+5 == 22962968 {
	}
	return x
}

type spot struct{ X, Y int }

func put(k, x int, a [3]int) int {
	var g [3][2]int
	g[k][0] = ends(x)
	return g[0][0]
}

func putField(k, x int, a [3]int) int {
	g := make([]spot, 3)
	g[k].Y = ends(x)
	return g[0].Y
}

func putTwo(k, x int, a [3]int) int {
	var g [3][2]int
	var y int
	g[k][0], y = 1, ends(x)
	return g[0][0] + y
}

func items(k, x int, a [3]int) int {
	return [2]int{1: ends(x), 0: a[k]}[0]
}

func list(k, x int, a [3]int) int {
	return len([]int{1: ends(x), 0: a[k]})
}

func fields(k, x int, a [3]int) int {
	return spot{Y: ends(x), X: a[k]}.X
}
GO
{
  printf '//go:build holdsup\n\npackage order\n\nimport "holdsup"\n\nvar in = holdsup.Inputs{"k": holdsup.Int(-5, 5), "x": holdsup.Any(), "a": holdsup.Any()}\n'
  for f in put putField putTwo items list fields; do
    printf 'var _ = holdsup.Contract(%s, holdsup.Spec{Inputs: in, Requires: holdsup.Rules{"it ends": func(k, x int, a [3]int) bool { return k < 0 || k > 2 || x*3+5 != 22962968 }}, MayPanic: func(k, x int, a [3]int) bool { return k < 0 || k > 2 }})\n' $f
  done
} > order/order_holdsup_test.go
case $("$HOLDSUP_BIN" check order --json 2>&1) in
  *'"PROVEN"'*) echo "WRONG: a panic was taken to come before a call"; "$HOLDSUP_BIN" check order; exit 1 ;;
  *'"BOUNDED"'*) echo "ok: a call comes before the panic behind it" ;;
  *) echo "WRONG: the order of calls was not checked"; "$HOLDSUP_BIN" check order; exit 1 ;;
esac
rm -r ./order

# Two tests can check one folder at the same time.
project 'max(0, price-cut)' ''
mkdir one two three four
for p in one two three four; do sed "s/^package shop/package $p/; s/\"\\.\\/\\.\\.\\.\"/\"..\"/" shop_test.go > $p/p_test.go; done
rm ./shop_test.go
for i in 1 2 3; do
  printf 'package shop\n\nfunc off(price, cut int) int { return max(%s, price-cut) }\n' $i > shop.go
  go test ./one ./two ./three ./four > out.txt 2>&1 || { cat out.txt; echo "WRONG: checks at the same time get into each other's way"; exit 1; }
done
echo "ok: four tests that check one folder at the same time"
