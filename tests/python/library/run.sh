#!/bin/sh
# Installs the Python package that scripts/packages.sh made, in a new environment, and uses it as a project would.
# run.sh [WHEEL]. Without holdsup on PATH and without HOLDSUP_BIN, so the engine has to come with the package.
set -eu
command -v uv >/dev/null || { echo "uv is not installed" >&2; exit 77; }
root=$(cd "$(dirname "$0")/../../.." && pwd)
wheel=${1:-$(ls -t "$root"/dist/holdsup-*.whl 2>/dev/null | head -1)}
[ -f "$wheel" ] || { echo "there is no package. Run scripts/packages.sh first" >&2; exit 77; }
# An old package passes the old tests and says nothing about the code of now.
newer=$(find "$root/crates" "$root/frontends/python" \( -name '*.rs' -o -name '*.py' \) -not -path '*/tests/*' -newer "$wheel" | head -1)
[ $# -gt 0 ] || [ -z "$newer" ] || { echo "the package in dist/ is older than $newer. Run scripts/packages.sh again" >&2; exit 1; }
unset HOLDSUP_BIN HOLDSUP_HOME HOLDSUP_LIBRARY HOLDSUP_Z3 HOLDSUP_PYTHON3 || true
dir=$(mktemp -d "${TMPDIR:-/tmp}/holdsup py \$x.XXXXXX")
trap 'rm -rf "$dir" || true' EXIT
# Python and uv end lines with \r\n on Windows, and the shell only takes off the \n. Some machines ask for colors even here.
UV_CACHE_DIR=$(uv cache dir --color never | tr -d '\r'); export UV_CACHE_DIR  # before the next line moves it
export XDG_CACHE_HOME="$dir/cache"
cd "$dir"
uv venv --quiet venv
bin=venv/bin exe=
[ ! -d venv/Scripts ] || bin=venv/Scripts exe=.exe  # Windows
uv pip install --quiet --python "$bin/python$exe" "$wheel" pytest
python=$dir/$bin/python
mkdir src
PYTHONPATH=$dir/src; export PYTHONPATH

# A package that only this environment has: the code must run in the Python that runs the tests.
site=$("$python" -c 'import holdsup, pathlib; print(pathlib.Path(holdsup.__file__).parent.parent)' | tr -d '\r')
echo 'LIMIT = 0' > "$site/onlyhere.py"

# project BODY
project() {
  printf 'def off(price: int, cut: int) -> int:\n    %s\n' "$1" > src/shop.py
  cat > src/shop_proof.py <<'PY'
from holdsup import contract, ints
from shop import off

contract(
    off,
    inputs={"price": ints(0, 1_000_000), "cut": ints(0, 1_000_000)},
    ensures={"never negative": lambda result: result >= 0},
)
PY
}
# expect NAME pass|fail TEXT ACCEPT: runs the project's tests with pytest and with unittest, and looks for TEXT.
expect() {
  printf 'from holdsup.testing import check_contracts\n\ntest_contracts = check_contracts("src", accept=[%s])\n' "$4" > test_shop.py
  printf 'from holdsup.testing import ContractTests\n\n\nclass TestShop(ContractTests):\n    paths = ["src"]\n    accept = [%s]\n' "$4" > unit_shop.py
  for with in "pytest -q -rP test_shop.py" "unittest unit_shop"; do
    # shellcheck disable=SC2086
    if out=$("$python" -m $with 2>&1); then got=pass; else got=fail; fi
    # unittest shows nothing for a test that passes.
    case $with-$2 in unittest*-pass) text= ;; *) text=$3 ;; esac
    case $got-$out in
      "$2-"*"$text"*) echo "ok: $1 (${with%% *})" ;;
      *) echo "WRONG: $1 ($with): $got, but expected $2 with '$3'"; echo "$out"; exit 1 ;;
    esac
  done
}

project 'return max(0, price - cut)'
expect "a proven contract passes" pass 'PROVEN, assuming' ''
project 'return price - cut'
expect "a broken rule fails with the input" fail 'BROKEN: off(price: 0, cut: 1) returned -1' ''
expect "a broken rule can't be accepted" fail 'BROKEN: off(' '"UNKNOWN", "TESTED", "BOUNDED"'
expect "only three verdicts can be accepted" fail 'accept needs BOUNDED, TESTED or UNKNOWN' '"BROKEN"'
project 'return len(open("/dev/null").read())'
expect "what can't be decided fails" fail 'UNKNOWN: ' ''
expect "unless it is accepted" pass 'UNKNOWN: ' '"UNKNOWN"'
project 'from onlyhere import LIMIT; return max(LIMIT, price - cut)'
expect "it uses the packages of this environment" pass '' '"UNKNOWN"'
project 'return max(0, price - cut)'
mkdir old
printf 'def off(price, cut):\n    return price - cut\n' > old/shop.py
export PYTHONPATH="$dir/old:$dir/src"
expect "an old copy that the tests import is noticed" fail 'shop.py for `shop`, but holdsup read ' ''
export PYTHONPATH="$dir/src"
(export HOLDSUP_BIN=/nowhere/holdsup; expect "a missing engine fails" fail "engine was not found" '') || exit 1
sed 's/"cut": ints/"cat": ints/' src/shop_proof.py > t && mv ./t src/shop_proof.py
expect "a contract that is written wrongly fails" fail 'shop_proof.py:' ''
rm ./src/shop_proof.py
expect "no contracts at all fails" fail 'there are no proof files in' ''

project 'return price - cut'
cat > src/shop_proof.py <<'PY'
from holdsup import contract, ints
from shop import off

contract(off, inputs={"price": ints(0, 9), "cut": ints(0, 9)}, ensures={"never negative": lambda result: result >= 0})
PY
for c in "$bin/holdsup" "$bin/python -m holdsup"; do
  code=0; out=$($c check src 2>&1) || code=$?
  case $code-$out in 1-*BROKEN*) echo "ok: the command \`$c\`" ;; *) echo "WRONG: $c: $code $out"; exit 1 ;; esac
done

# As somebody new would: `doctor` is content, `init` writes the test file, and the tests run the contracts.
mkdir new
(
  cd new
  printf '[project]\nname = "new"\nversion = "1"\ndependencies = ["holdsup", "pytest"]\n' > pyproject.toml
  out=$("$dir/$bin/holdsup" init 2>&1) || { echo "WRONG: init: $out"; exit 1; }
  printf 'def off(price: int, cut: int) -> int:\n    return price - cut\n' > shop.py
  printf 'from holdsup import contract, ints\nfrom shop import off\n\ncontract(off, inputs={"price": ints(0, 9), "cut": ints(0, 9)}, ensures={"never negative": lambda result: result >= 0})\n' > shop_proof.py
  code=0; out=$(PYTHONPATH= "$python" -m pytest -q -p no:cacheprovider test_contracts.py 2>&1) || code=$?
  case $code-$out in 1-*BROKEN*) echo "ok: a new project, with the test file that init wrote" ;; *) echo "WRONG: a new project: $code $out"; exit 1 ;; esac
  out=$("$dir/$bin/holdsup" doctor 2>&1) || true
  case $out in *Ready.*) echo "ok: doctor is content" ;; *) echo "WRONG: doctor: $out"; exit 1 ;; esac
)
# The package checks other languages, too, without anything else from holdsup.
if command -v go > /dev/null; then
  mkdir other
  (
    cd other
    printf 'module example.com/shop\n\ngo 1.24\n' > go.mod
    printf 'package shop\n\nfunc Off(price, cut int) int { return price - cut }\n' > shop.go
    printf '//go:build holdsup\n\npackage shop\n\nimport "github.com/derpx06/holdsup/frontends/go"\n\nvar _ = holdsup.Contract(Off, holdsup.Spec{Inputs: holdsup.Inputs{"price": holdsup.Int(0, 9), "cut": holdsup.Int(0, 9)}, Ensures: holdsup.Rules{"never negative": func(result, price, cut int) bool { return result >= 0 }}})\n' > shop_holdsup_test.go
    code=0; out=$("$dir/$bin/holdsup" check 2>&1) || code=$?
    case $code-$out in 1-*BROKEN*) echo "ok: a Go project, with nothing but this package" ;; *) echo "WRONG: a Go project: $code $out"; exit 1 ;; esac
  )
fi

# Without the engine, the command must not find itself on PATH and start itself for ever.
rm -r "$site/holdsup/_engine"
command -v timeout > /dev/null || timeout() { perl -e 'alarm shift; exec @ARGV' "$@"; }  # for macOS
code=0; out=$(PATH="$dir/$bin:$PATH" timeout 20 "$bin/holdsup" check src 2>&1) || code=$?
case $code-$out in 3-*"engine was not found"*) echo "ok: the command without an engine" ;; *) echo "WRONG: the command without an engine: $code $out"; exit 1 ;; esac
