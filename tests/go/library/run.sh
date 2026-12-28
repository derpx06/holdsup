#!/bin/sh
# Uses the Go package as a project would, with `go test`, and checks what passes and what doesn't.
set -eu
command -v go >/dev/null || { echo "go is not installed" >&2; exit 77; }
root=$(cd "$(dirname "$0")/../../.." && { pwd -W 2>/dev/null || pwd; })  # the first is for Git Bash
HOLDSUP_BIN=${HOLDSUP_BIN:-$root/target/release/holdsup}; export HOLDSUP_BIN
dir=$(mktemp -d "${TMPDIR:-/tmp}/holdsup go \$x.XXXXXX")
dir=$(cd "$dir" && { pwd -W 2>/dev/null || pwd; })
# On Windows, a folder can't be removed that a program is in.
trap 'cd / && rm -rf "$dir" || true' EXIT
export MSYS=winsymlinks:nativestrict  # On Windows, `ln -s` copies without this.
cd "$dir"
export GOFLAGS=-mod=mod GOPROXY=off
printf 'module example.com/shop\n\ngo 1.24\n\nrequire github.com/derpx06/holdsup/frontends/go v0.1.0\n\nreplace github.com/derpx06/holdsup/frontends/go => "%s/frontends/go"\n' "$root" > go.mod

# project CODE ACCEPT: `off` returns CODE, and its only rule is that this is not negative.
project() {
  printf 'package shop\n\nfunc off(price, cut int) int { return %s }\n' "$1" > shop.go
  cat > shop_holdsup_test.go <<'GO'
//go:build holdsup

package shop

import "github.com/derpx06/holdsup/frontends/go"

var _ = holdsup.Contract(off, holdsup.Spec{
	Inputs:  holdsup.Inputs{"price": holdsup.Int(0, 1_000_000), "cut": holdsup.Int(0, 1_000_000)},
	Ensures: holdsup.Rules{"never negative": func(result, price, cut int) bool { return result >= 0 }},
})
GO
  printf 'package shop\n\nimport (\n\t"testing"\n\n\t"github.com/derpx06/holdsup/frontends/go/holdsuptest"\n)\n\nfunc TestContracts(t *testing.T) { holdsuptest.Check(t, "./..."%s) }\n' "$2" > shop_test.go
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
(export HOLDSUP_BIN=/nowhere/holdsup; expect "a missing engine fails" fail "engine was not found") || exit 1
(export HOLDSUP_BIN=/nowhere/holdsup.Cmd; expect "a script fails, because cmd.exe can take a folder for a command" fail "has to be holdsup.exe itself") || exit 1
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
(export GOFLAGS="$GOFLAGS -tags=prod"; again "tags in GOFLAGS" fail 'BROKEN: off(') || exit 1
(export GOFLAGS="$GOFLAGS -tags=prod"; again "tags that are taken back" pass "" -tags=) || exit 1
again "a word that looks like a flag" pass "" -skip mod
again "or like another one" pass "" -run 'TestContracts|overlay'
again "one rule can be chosen with -run" pass "PASS: TestContracts/" -v -run TestContracts/never-negative
if [ "$(go env CGO_ENABLED)" = 1 ]; then
  printf '//go:build race\n\npackage shop\n\nfunc rate() int { return -1 }\n' > sub/prod.go
  sed 's/!prod/!race/' sub/dev.go > t && mv ./t sub/dev.go
  again "-race is passed on" fail 'BROKEN: off(' -race
  (export GOFLAGS="$GOFLAGS -race"; again "-race that is taken back" pass "" -race=false) || exit 1
fi
rm ./sub/prod.go

# Go doesn't look at files outside of the module.
mkdir "$dir.out" && trap 'cd / && rm -rf "$dir" "$dir.out" || true' EXIT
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
# Windows doesn't say how `go test` was called. There, the ID of the test is what tells.
other='was built from other code, or with other settings'
case $(uname -s) in Linux | Darwin) several='more than one -gcflags' ;; *) several=$other ;; esac
again "only the last of these is known later" fail "$several" -gcflags=all=-B -gcflags=example.com/none=-N
again "however it is written" fail "$several" --gcflags all=-B -gcflags -N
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
case $(uname -s) in Linux | Darwin)
  again "-coverpkg" pass "" -coverpkg=./...
  again "-trimpath and -ldflags" pass "" -trimpath -ldflags=-w ;;
esac
(export GOFLAGS="$GOFLAGS -coverpkg=./..."; again "-coverpkg in GOFLAGS" pass "coverage:") || exit 1
again "a profile" pass "" -cpuprofile "$dir.out/cpu" -o "$dir.out/built$(go env GOEXE)"
if out=$(go test ./gate/gate_test.go ./gate/one.go 2>&1); then echo "WRONG: a test of single files passed"; exit 1; fi
case $out in *'was given the names of files'*) echo "ok: single files" ;; *) echo "WRONG: $out"; exit 1 ;; esac
rm ./two.json ./gate/one.go
# Go reads a go.work from where it is started, and other settings from the user's folder. The test can't move those.
printf 'package gate\n\nimport (\n\t"testing"\n\n\t"github.com/derpx06/holdsup/frontends/go/holdsuptest"\n)\n\nfunc TestContracts(t *testing.T) { holdsuptest.Check(t, "..") }\n' > gate/gate_test.go
case $(uname -s) in Linux | Darwin)
  mkdir "$dir.out/ws" && printf 'go 1.24\n\nuse (\n\t"%s"\n\t"%s/rate2"\n)\n' "$dir" "$dir.out" > "$dir.out/ws/go.work"
  if out=$(cd "$dir.out/ws" && GOFLAGS='' go test -count=1 example.com/shop/gate 2>&1); then echo "WRONG: the go.work of go test was not seen"; exit 1; fi
  case $out in *BROKEN*) echo "ok: a go.work in another folder" ;; *) echo "WRONG: $out"; exit 1 ;; esac
esac
# Go compares the names of folders, but one can have several.
mkdir "$dir.out/named" && if ln -s "$dir.out" "$dir.out/named/way" 2>/dev/null && [ -L "$dir.out/named/way" ]; then
  mkdir "$dir.out/both" && cp -R . "$dir.out/both/shop" && cp -R "$dir.out/rate1" "$dir.out/both/rate"
  printf 'go 1.24\n\nuse (\n\t./shop\n\t./rate\n)\n' > "$dir.out/both/go.work"
  linked() { # NAME pass|fail TEXT FOLDER [VARIABLE=VALUE]...
    name=$1 want=$2 text=$3 at=$4; shift 4
    if out=$(cd "$at" && env GOFLAGS= "$@" go test -count=1 -v example.com/shop/gate 2>&1); then got=pass; else got=fail; fi
    case $got-$out in "$want-"*"$text"*) echo "ok: $name" ;; *) echo "WRONG: $name: $got, but expected $want with '$text'"; echo "$out"; exit 1 ;; esac
  }
  way=$dir.out/named/way/both
  linked "a go.work" pass 'PASS: TestContracts/..:sub:shop_holdsup_test.go#off:never-negative' "$dir.out/both/shop"
  linked "through a link" pass 'PASS: TestContracts/..:sub:shop_holdsup_test.go#off:never-negative' "$way/shop"
  linked "with GOWORK" pass 'PASS: TestContracts/..:sub:shop_holdsup_test.go#off:never-negative' "$way/shop" GOWORK="$way/go.work"
  linked "from a folder above" pass 'PASS: TestContracts/' "$way"
  sed 's/K = 1/K = -1/' "$dir.out/both/rate/k.go" > t && mv ./t "$dir.out/both/rate/k.go"
  linked "a broken rule through a link" fail 'BROKEN: off(' "$way/shop"
  linked "and with GOWORK" fail 'BROKEN: off(' "$way/shop" GOWORK="$way/go.work"
  printf 'go 1.24\n\nuse (\n\t"%s/shop"\n\t"%s/rate"\n)\n' "$way" "$way" > "$dir.out/named/go.work"
  linked "a go.work that names a link" fail 'BROKEN: off(' "$dir.out/named"
  rm -rf "$dir.out/both"
fi
mkdir -p "$dir.out/settings/go" && printf 'GOFLAGS=-mod=mod -modfile=other.mod\n' > "$dir.out/settings/go/env"
printf 'package gate\n\nimport (\n\t"os"\n\t"testing"\n)\n\nfunc TestMain(m *testing.M) {\n\tfor _, v := range []string{"HOME", "XDG_CONFIG_HOME"} {\n\t\tos.Setenv(v, os.TempDir())\n\t}\n\tos.Exit(m.Run())\n}\n' > gate/main_test.go
case $(uname -s) in Linux)
  (unset GOFLAGS; XDG_CONFIG_HOME="$dir.out/settings" again "settings in Go's own file" fail BROKEN) ;;
esac
rm ./gate/main_test.go
# A package that is imported can change it even before that.
mkdir early && printf 'package early\n\nimport "os"\n\nfunc init() {\n\tos.Setenv("GOFLAGS", "-mod=mod")\n\tos.Setenv("PATH", "")\n\tos.Chdir("/")\n}\n' > early/early.go
printf 'package gate\n\nimport (\n\t_ "example.com/shop/early"\n\t"github.com/derpx06/holdsup/frontends/go/holdsuptest"\n\t"testing"\n)\n\nfunc TestContracts(t *testing.T) { holdsuptest.Check(t, `%s`) }\n' "$dir" > gate/gate_test.go
again "an import that changes the settings" pass ""
(export GOFLAGS="$GOFLAGS -modfile=other.mod"; again "doesn't hide them" fail BROKEN) || exit 1
rm -r ./early

# What a proof says about how the code is built.
noted() { # NAME TEXT [CHECK_ARGUMENT]...
  name=$1 text=$2; shift 2
  out=$("$HOLDSUP_BIN" check "$@" 2>&1) || true
  case $out in *"$text"*) echo "ok: $name" ;; *) echo "WRONG: $name: expected '$text'"; echo "$out"; exit 1 ;; esac
}
noted "the version of a module" "example.com/rate is $dir.out/rate1"
mkdir vendored && cp -r "$dir.out/rate1/." vendored/ && sed "s#=> .*/rate1\"#=> ./vendored#" go.mod > near.mod
(export GOFLAGS="$GOFLAGS -modfile=near.mod"; noted "by its place in the project" "example.com/rate is ./vendored") || exit 1
rm -r ./vendored ./near.mod
printf '//go:build cgo && !race && go1.24 && !goexperiment.none\n\npackage shop\n' > sub/built.go
noted "no setting that doesn't matter" "$(go env GOOS)/$(go env GOARCH), with" sub
(export CGO_ENABLED=0; noted "cgo and the like, if a file depends on them" "$(go env GOARCH), without cgo, without race, with" sub) || exit 1
(export GOFLAGS="$GOFLAGS '-tags=a,b' '-ldflags=-s -w'"; noted "flags with quotes" ", with the tags a,b, with" sub) || exit 1
rm ./sub/built.go
cp "$dir.out/rate1/go.mod" "$dir.out/rate.mod"
printf 'module example.com/rate\n\ngo 1.16\n' > "$dir.out/rate1/go.mod"
printf '// +build !cgo\n\npackage rate\n\nfunc init() {}\n' > "$dir.out/rate1/old.go"
(export CGO_ENABLED=0; noted "an old line for this, too" "$(go env GOARCH), without cgo" sub) || exit 1
rm "$dir.out/rate1/old.go" && mv "$dir.out/rate.mod" "$dir.out/rate1/go.mod"
cp "$dir.out/before.mod" go.mod

# Contracts that would not be read, or not be what they seem.
rm -rf ./sub ./gate ./node_modules ./other.mod ./other.sum ./overlay.json
project 'max(0, price-cut)' ''
if command -v git > /dev/null; then
  git init -q . && git add . && git -c user.name=a -c user.email=a@example.com commit -qm a
  noted "nothing has changed" "Not checked: 1 proof files" --changed
  # From there, because Go on Windows doesn't find a module by a whole path with `/`, not even for its own commands.
  printf 'go 1.24\n\nuse "../%s"\n' "${dir##*/}" > "$dir.out/alone.work"
  (export GOFLAGS='' GOWORK="$dir.out/alone.work"; noted "a go.work that git doesn't know" "PROVEN  never negative" --changed) || exit 1
  rm -rf ./.git
fi
project 'price - cut' ''
sed 's|^import "github.com/derpx06/holdsup/frontends/go"|import . "github.com/derpx06/holdsup/frontends/go"|; s/holdsup\.//g' shop_holdsup_test.go > t && mv ./t shop_holdsup_test.go
expect "a contract can be written with a dot import" fail 'BROKEN: off(price: 0, cut: 1) returned -1'
hidden() { # NAME PROOF_CODE TEXT
  project 'max(0, price-cut)' ''
  printf '\nfunc negative(x int) int { return -x }\n\nvar errBad = errors.New("bad")\n\nfunc fails(x int) error { return errBad }\n\ntype In struct{ v int }\n\nfunc (i In) get() int { return i.v }\n\ntype Out struct{ In }\n\nfunc same(s string) string { return s }\n' >> shop.go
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
text() { hidden "$1" "var _ = holdsup.Contract(same, holdsup.Spec{Inputs: holdsup.Inputs{\"s\": $2}, Ensures: holdsup.Rules{\"r\": func(result, s string) bool { return $3 }}})" "$4"; }
text "a limit for texts above ASCII" "holdsup.Texts{Max: 5, Last: 'é'}" true 'can only be ASCII'
text "a limit for texts below zero" "holdsup.Texts{Max: 5, First: -1}" true 'can only be ASCII'
text "a last character of zero" "holdsup.Texts{Max: 5, Last: 0}" true 'is the same as no `Last` at all'
text "texts without a length" "holdsup.Texts{First: ' '}" true 'a string needs a largest length in bytes'
text "a first character after the last one" "holdsup.Texts{Max: 5, First: 'z', Last: 'a'}" true '`First` comes after `Last`'
text "every string at all" "holdsup.Any()" true 'a string needs a largest length in bytes'
text "limits for texts without names" "holdsup.Texts{5, 0, 0, 0}" true 'write the name of each limit'
text "no text is long enough" "holdsup.Texts{Max: 2, Min: 3}" true 'no value'
text "a broken character" "holdsup.Texts{Max: 1}" 's != "\xff"' 'BROKEN: same(s: "\xff") returned "\xff"'
text "a letter that shows nothing" "holdsup.Texts{Max: 4}" 's != "\"\u200b"' 'BROKEN: same(s: "\"\u200b") returned "\"\u200b"'
hidden "a range of texts that changes" 'var small = holdsup.Texts{Max: 1}
var _ = holdsup.Contract(same, holdsup.Spec{Inputs: holdsup.Inputs{"s": small}, Ensures: holdsup.Rules{"r": func(result, s string) bool { return true }}})
func init() { small.Max = 9 }' "$changed"
meaning='changes what the code of the package means'
hidden "a function in a proof file that replaces a builtin" "func max(a, b int) int { return 5 }" "\`max\` is declared in a proof file, where it $meaning"
hidden "a method in a proof file for a type of the package" "func (o Out) get() int { return 5 }" "\`get\` is declared in a proof file, where it $meaning"
nil='var _ = holdsup.Contract(fails, holdsup.Spec{Inputs: holdsup.Inputs{"x": holdsup.Int(0, 9)}, Ensures: holdsup.Rules{"r": func(result error, x int) bool { return result != nil }}})'
printf 'package shop\n\nimport "testing"\n\nfunc TestMain(m *testing.M) { errBad = nil; m.Run() }\n' > main_test.go
hidden "a test file that changes the package" "$nil" 'errBad` is a variable outside this function'
rm ./main_test.go

mkdir left && printf 'package left\n\nfunc off( {\n' > left/off.go
sed 's/^package shop/package left/; s/build holdsup/build holdsup \&\& ignore/' shop_holdsup_test.go > left/off_holdsup_test.go
noted "a file that is left out in a package with a mistake" "Go doesn't build this file as a part of its package" left
rm -r ./left

# A test can change the settings after it was built.
project 'rate()' ''
printf '//go:build !prod\n\npackage shop\n\nfunc rate() int { return -1 }\n' > dev.go
printf '//go:build prod\n\npackage shop\n\nfunc rate() int { return 1 }\n' > prod.go
printf 'package shop\n\nimport (\n\t"os"\n\t"testing"\n)\n\nfunc TestMain(m *testing.M) {\n\tos.Setenv("GOFLAGS", "-overlay=dev.json")\n\tos.Setenv("GOWORK", "off")\n\tos.Exit(m.Run())\n}\n' > main_test.go
expect "settings that change later" fail 'BROKEN: off('
noted "a tag that nobody set" "$(go env GOARCH), without the tag prod"
(export GOFLAGS="$GOFLAGS -tags=prod"; noted "and one that somebody did" "$(go env GOARCH), with the tags prod
") || exit 1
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
  case $out in *"goroutine "*) echo "WRONG: the verdict is hidden: $out"; exit 1 ;; *"out of memory"*) echo "ok: and nothing else" ;;
  # Macs and Windows have no such limit here. The program can then take longer than holdsup waits, or only say that the slice may not fit.
  *"did not finish in time"* | *"may not fit in memory"*) case $(uname) in Darwin | MINGW* | MSYS*) echo "ok: and nothing else" ;; *) echo "WRONG: $out"; exit 1 ;; esac ;;
  *) echo "WRONG: $out"; exit 1 ;; esac
)

# Nor is it a mistake of the function if it needs more than holdsup allows. This one only asks for the memory, and doesn't touch it.
printf 'package shop\n\nimport "time"\n\nfunc off(price, cut int) int {\n\txs := make([]byte, 1<<30+price+1)\n\ttime.Sleep(200 * time.Millisecond)\n\treturn int(xs[0])\n}\n' > shop.go
noted "too much memory with --try" "UNKNOWN never fails" --no-cache --inputs 3 --try
case $out in *"out of memory"*) echo "ok: and why" ;; *) echo "WRONG: $out"; exit 1 ;; esac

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
mkdir gate && printf 'package gate\n\nimport (\n\t"testing"\n\n\t"github.com/derpx06/holdsup/frontends/go/holdsuptest"\n)\n\nfunc TestContracts(t *testing.T) { holdsuptest.Check(t, "%s/inner") }\n' "$dir" > gate/gate_test.go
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
  printf '//go:build holdsup\n\npackage shop\n\nimport "github.com/derpx06/holdsup/frontends/go"\n\nvar _ = holdsup.Contract(negative, %s)\n' "$spec" > $name
  expect "$name is a proof file" fail 'BROKEN: negative('
  rm "./$name"
done
unread="no contract in it is checked, because its name doesn't end with"
for name in two_proof_test.go two_holdsup.go two_test.go rules/two_test.go rules/two.go; do
  mkdir -p rules && printf 'package rules\n\nfunc negative(x int) int { return -x }\n' > rules/rules.go
  package=shop; case $name in rules/*) package=rules ;; esac
  for tag in '//go:build holdsup' ''; do
    printf '%s\n\npackage %s\n\nimport "github.com/derpx06/holdsup/frontends/go"\n\nvar _ = holdsup.Contract(negative, %s)\n' "$tag" $package "$spec" > $name
    expect "$name isn't one ($tag)" fail "$unread"
  done
  rm "./$name"
done
printf 'package rules\n\nimport "github.com/derpx06/holdsup/frontends/go"\n\nvar Small = holdsup.Int(0, 9)\n' > rules/ranges.go
expect "a file without a contract is fine" pass ''
rm -r ./rules

# Calls that check nothing.
project 'price - cut' ''
for t in '&testing.T{}' 'new(testing.T)'; do
  printf 'package shop\n\nimport (\n\t"os"\n\t"testing"\n\n\t"github.com/derpx06/holdsup/frontends/go/holdsuptest"\n)\n\nfunc TestMain(m *testing.M) { holdsuptest.Check(%s, "./..."); os.Exit(m.Run()) }\n' "$t" > shop_test.go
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
printf 'package shop\n\nimport "fmt"\n\nfunc off(price, cut int) string { return fmt.Sprintf("%%d.%%02d", price/100, price%%100) }\n' > shop.go
sed 's/result, price, cut int) bool { return result >= 0/result string, price, cut int) bool { return result != "1.05"/' shop_holdsup_test.go > t && mv ./t shop_holdsup_test.go
expect "a text is shown as one" fail 'returned "1.05"'
project 'len(some(price)[:3])' ''
printf '\nfunc some(n int) []int { return []int{n} }\n' >> shop.go
expect "a slice past its end has a place" fail 'shop.go:3'
project '[1]int([]int{price - cut})[0]' ''
expect "a conversion is named" fail 'the conversion `[1]int([]int{'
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
  printf '//go:build holdsup\n\npackage order\n\nimport "github.com/derpx06/holdsup/frontends/go"\n\nvar in = holdsup.Inputs{"k": holdsup.Int(-5, 5), "x": holdsup.Any(), "a": holdsup.Any()}\n'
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

# Everything that chooses files or flags is named.
rm -rf ./tagged && mkdir tagged
printf 'package tagged\n\nfunc one(n int) int { return 1 }\n' > tagged/a.go
printf '//go:build holdsup\n\npackage tagged\n\nimport "github.com/derpx06/holdsup/frontends/go"\n\nvar _ = holdsup.Contract(one, holdsup.Spec{Inputs: holdsup.Inputs{"n": holdsup.Any()}, Ensures: holdsup.Rules{"one": func(r, n int) bool { return r == 1 }}})\n' > tagged/a_holdsup_test.go
printf '//go:build !acme.prod && go1.20 && !goexperiment.none && !amd64.v4\n\npackage tagged\n' > tagged/dot.go
noted "a tag with a dot" "without the tag acme.prod, " tagged
rm ./tagged/dot.go
for f in a.s a.h a.c a.swig; do
  printf '//go:build prod\n\n' > tagged/$f
  noted "a tag in a file such as $f" "without the tag prod" tagged
  rm "./tagged/$f"
done
printf '//go:build only_tests\n\npackage tagged\n' > tagged/b_test.go
noted "but not one in a test" "$(go env GOOS)/$(go env GOARCH)
" tagged
rm ./tagged/b_test.go
if [ "$(go env CGO_ENABLED)" = 1 ]; then
  printf 'package tagged\n\n/*\n#cgo CFLAGS: -DLIMIT=1\n#cgo !linux,prod CFLAGS: -ULIMIT -DLIMIT=2\n\t#cgo (dev && !linux) LDFLAGS: -lm\n#include <stdio.h>\n*/\nimport "C"\n\nconst limit = C.LIMIT\n' > tagged/c.go
  noted "tags for the flags of C" "with cgo, without the tags dev, prod" tagged
  rm ./tagged/c.go
fi
rm -r ./tagged

# Go lets a function go this deep. The proof file is one from before the last ones.
project 'price' ''
printf 'package shop\n\nfunc down(n int) int {\n\tif n <= 0 {\n\t\treturn 0\n\t}\n\treturn down(n-1) + 1\n}\n\nfunc off(price, cut int) int { return down(5_000_000) }\n' > shop.go
noted "a deep recursion" "2 tested" --try --inputs 2 .
project 'max(0, price-cut)' ''

# Windows can't replace a program that runs.
(cd "$root/frontends/go" && GOFLAGS= go test -count=1 ./cmd/holdsup-go ./internal/script)
echo "ok: replacing files that are in use"

# A project can ask for a newer Go than the installed one. Then that one has to read it.
sed 's/^go 1.24$/go 1.99/' go.mod > t && mv ./t go.mod
(export GOTOOLCHAIN=local; noted "a Go that isn't there" "go.mod requires go >= 1.99 (running go 1.") || exit 1
sed 's/^go 1.99$/go 1.24/' go.mod > t && mv ./t go.mod
# Before 1.27, Go didn't notice a bad index in an array of a generic type if only its length counts.
mkdir sized
printf 'package sized\n\nfunc count[A ~[3]int](i int) int { return len(make([]A, 2)[i]) }\n' > sized/a.go
printf '//go:build holdsup\n\npackage sized\n\nimport "github.com/derpx06/holdsup/frontends/go"\n\nvar _ = holdsup.Contract(count[[3]int], holdsup.Spec{Inputs: holdsup.Inputs{"i": holdsup.Int(0, 3)}, MayPanic: func(i int) bool { return i > 1 }, Ensures: holdsup.Rules{"in range": func(r, i int) bool { return i < 2 }}})\n' > sized/a_holdsup_test.go
case $(go env GOVERSION) in
  go1.2[0-6]*) noted "an array that is skipped" "can skip this array" sized ;;
  *) noted "an array that isn't skipped" "2 proven" sized ;;
esac
rm -r ./sized

# Go puts such a Go into its folder for modules, where it doesn't let anybody replace a file. Here, it is the installed one.
mkdir -p "$dir.out/modules" "$dir.out/plain/sub" && cp -R "$root/frontends/go" "$dir.out/modules/holdsup"
if ln -s "$(go env GOROOT)" "$dir.out/modules/go" 2>/dev/null && [ -L "$dir.out/modules/go" ]; then
  (
    GOROOT=$dir.out/modules/go GOMODCACHE=$dir.out/modules; export GOROOT GOMODCACHE
    trap 'chmod u+w "$dir.out/modules"' EXIT
    chmod a-w "$dir.out/modules"
    expect "a project with a Go from the folder for modules" pass '--- PASS: TestContracts/shop_holdsup_test.go#off:never-negative'
    project 'price-cut' ''
    expect "and a broken rule" fail 'returned -1'
    project 'max(0, price-cut)' ''
    sed "s,$root/frontends/go,$dir.out/modules/holdsup," go.mod > t && cp go.mod "$dir.out/kept" && cat ./t > go.mod
    expect "holdsup itself is there" pass '--- PASS: TestContracts/shop_holdsup_test.go#off:never-negative'
    cat "$dir.out/kept" > go.mod && rm ./t
    cd "$dir.out/plain"
    export GOFLAGS=
    sed 's|import "github.com/derpx06/holdsup/frontends/go"|import (\n\tother "github.com/derpx06/holdsup/frontends/go"\n\t"github.com/derpx06/holdsup/frontends/go"\n)\n\nvar all = other.Any()|; s/holdsup.Int(0, 1_000_000)}/all}/' "$dir/shop_holdsup_test.go" > shop_holdsup_test.go
    sed 's/package shop/package main/' shop_holdsup_test.go > sub/main_holdsup_test.go
    printf 'package shop\n\nfunc off(price, cut int) int {\n\tif price < 0 || cut < 0 || price < cut {\n\t\treturn 0\n\t}\n\treturn price - cut\n}\n' > shop.go
    sed 's/package shop/package main/' shop.go > sub/main.go && printf '\nfunc main() {}\n' >> sub/main.go
    for v in 1.18 1.24; do
      printf 'module example.com/plain\n\ngo %s\n' $v > go.mod
      noted "a module that says go $v" "4 proven" --no-cache
    done
    out=$("$HOLDSUP_BIN" compare) || { echo "WRONG: compare: $out"; exit 1; }
    case $out in "2 contracts"*" 0 differences") echo "ok: compare" ;; *) echo "WRONG: compare: $out"; exit 1 ;; esac
    printf 'module example.com/dep\n\ngo 1.24\n' > "$dir.out/modules.mod" && mkdir ../dep && mv "$dir.out/modules.mod" ../dep/go.mod
    printf 'package dep\n\nconst None = 0\n' > ../dep/d.go
    sed 's/return 0/return dep.None/; s,^package shop,package shop\n\nimport "example.com/dep",' shop.go > t && mv ./t shop.go
    printf 'go 1.24\n\nuse (\n\t.\n\t../dep\n)\n' > go.work
    noted "a go.work" "4 proven" --no-cache
    printf 'go 1.24\n\nuse ../dep\n' > go.work
    noted "a go.work without the module" "go.work" --no-cache
    rm ./go.work
    printf '\nrequire example.com/dep v0.0.0\n\nreplace example.com/dep => ../dep\n' >> go.mod
    # To vendor, Go wants every module that a file imports, also one that only proof files import.
    printf '\nrequire github.com/derpx06/holdsup/frontends/go v0.1.0\n\nreplace github.com/derpx06/holdsup/frontends/go => "%s/frontends/go"\n' "$root" >> go.mod
    go mod vendor
    noted "a vendor folder" "4 proven" --no-cache
    mkdir zz_holdsup
    noted "a folder with the name that we need" "zz_holdsup has a name that holdsup needs for itself" --no-cache
  )
  # Where this doesn't keep Go from writing, as on Windows, it has its own folder there.
  [ "$(ls "$dir.out/modules" | grep -v '^cache$')" = "$(printf 'go\nholdsup')" ] || { echo "WRONG: something was written into the folder for modules"; exit 1; }
else
  echo "SKIPPED: a Go in the folder for modules, because there are no links here"
fi
if [ "$(go env GOOS)" = linux ]; then
  mkdir -p "$dir.out/older/holdsup"
  (cd "$root/frontends/go" && GOFLAGS= go build -ldflags "-X runtime.buildVersion=go1.21" -o "$dir.out/older/reader" ./cmd/holdsup-go)
  read=$(XDG_CACHE_HOME=$dir.out/older "$dir.out/older/reader" "$root/frontends/go" frontend "$dir" "$dir/shop_holdsup_test.go")
  case "$read-$(go version "$dir.out/older/holdsup/"holdsup-go-*)" in
    *'never negative'*-*": $(go env GOVERSION)") echo "ok: a reader that an older Go built" ;;
    *) echo "WRONG: a reader that an older Go built"; echo "$read"; ls "$dir.out/older/holdsup"; exit 1 ;;
  esac
fi

# What is in vendor/ is what Go reads.
mkdir "$dir.out/copied" "$dir.out/copied/dep" "$dir.out/copied/app"
(
  cd "$dir.out/copied"
  printf 'module example.com/dep\n\ngo 1.24\n' > dep/go.mod
  printf 'package dep\n\nconst One = 1\n' > dep/d.go
  cd app
  printf 'module example.com/app\n\ngo 1.24\n\nrequire example.com/dep v0.0.0\n\nreplace example.com/dep => ../dep\n' > go.mod
  # To vendor, Go wants every module that a file imports, also one that only proof files import.
  printf '\nrequire github.com/derpx06/holdsup/frontends/go v0.1.0\n\nreplace github.com/derpx06/holdsup/frontends/go => "%s/frontends/go"\n' "$root" >> go.mod
  printf 'package app\n\nimport "example.com/dep"\n\nfunc one(n int) int { return dep.One }\n' > a.go
  printf '//go:build holdsup\n\npackage app\n\nimport "github.com/derpx06/holdsup/frontends/go"\n\nvar _ = holdsup.Contract(one, holdsup.Spec{Inputs: holdsup.Inputs{"n": holdsup.Any()}, Ensures: holdsup.Rules{"one": func(r, n int) bool { return r == 1 }}})\n' > a_holdsup_test.go
  export GOFLAGS=
  noted "a module that isn't copied" "example.com/dep is ../dep"
  go mod vendor
  noted "one that is" "example.com/dep is ./vendor/example.com/dep"
  printf 'package dep\n\nconst One = 2\n' > vendor/example.com/dep/d.go
  noted "and the copy is read" "BROKEN"
  rm -r ./vendor
  printf 'go 1.24\n\nuse (\n\t.\n\t../dep\n)\n' > go.work
  noted "another module of a go.work" "example.com/dep is ../dep, with go.work"
  printf 'go 1.24\n\nuse .\n' > go.work
  go work vendor
  noted "with a copy" "example.com/dep is ./vendor/example.com/dep, with go.work"
)

# Where Go may round once instead of twice, a product or quotient has no result that is known. On amd64, only GOAMD64=v3 does so.
mkdir fused
printf 'package fused\n\nfunc middle(lo, hi float64) float64 { return lo/2 + hi/2 }\nfunc assigned(lo, hi float64) float64 { lo /= 2; return lo + 1 }\nfunc apart(lo, hi float64) float64 { return float64(lo/2) + float64(hi*2) }\nfunc cut(lo, hi float64) float64 { return float64(uint64(lo*hi)) }\nfunc unknown(lo, hi float64) float64 { return lo / (hi + 1) }\nfunc never(lo, hi float64) float64 { return 1/(lo+1) + hi/3 }\n' > fused/a.go
for f in middle assigned apart cut unknown never; do
  printf '//go:build holdsup\n\npackage fused\n\nimport "github.com/derpx06/holdsup/frontends/go"\n\nvar _ = holdsup.Contract(%s, holdsup.Spec{Inputs: holdsup.Inputs{"lo": holdsup.Float(0, 9), "hi": holdsup.Float(0, 9)}, Ensures: holdsup.Rules{"not negative": func(r, lo, hi float64) bool { return r >= 0 }}})\n' $f > fused/${f}_holdsup_test.go
done
fuses=$(go env GOARCH)
if [ "$fuses" = amd64 ]; then
  fused() { GOAMD64=$1 "$HOLDSUP_BIN" check --json fused 2>&1 | grep -c "$2" || true; }
  case "$(fused v1 'x/8 + z') $(fused v3 'join this product or quotient')" in 0* | *" 0") echo "WRONG: fused divisions"; GOAMD64=v3 "$HOLDSUP_BIN" check fused; exit 1 ;; esac
  fuses='amd64 with GOAMD64=v3'
fi
for f in middle assigned cut unknown; do (export GOAMD64=v3; noted "a sum that is rounded once in $f" "UNKNOWN on $fuses, " fused/${f}_holdsup_test.go) || exit 1; done
for f in apart never; do (export GOAMD64=v3; noted "and one that isn't in $f" "PROVEN  not negative" fused/${f}_holdsup_test.go) || exit 1; done
rm -r ./fused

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

# A package behind a link that leads out of the module. Go builds it for the code that uses it, and `./...` leaves it out.
rm -r ./one ./two ./three ./four
project 'max(0, price-cut)' ''
mkdir "$dir.out/rates"
sed 's/^package shop/package rates/' shop_holdsup_test.go > "$dir.out/rates/shop_holdsup_test.go"
printf 'package rates\n\nfunc off(price, cut int) int { return price - cut }\n' > "$dir.out/rates/shop.go"
if ln -s "$dir.out/rates" rates 2>/dev/null && [ -L rates ]; then
  expect "a package behind a link is not left out in silence" fail 'is not checked, because that is a link out of the project'
  cp shop_test.go both.txt
  sed 's/"\.\/\.\.\."/".\/rates\/..."/' shop_test.go > t && mv ./t shop_test.go
  expect "and is checked by its name" fail 'BROKEN: off(price: 0, cut: 1) returned -1'
  printf 'package rates\n\nfunc off(price, cut int) int { return max(0, price-cut) }\n' > "$dir.out/rates/shop.go"
  sed 's/{ holdsuptest/{ holdsuptest.Check(t, ".\/rates\/..."); holdsuptest/' both.txt > shop_test.go
  expect "both in one test" pass ''
fi
