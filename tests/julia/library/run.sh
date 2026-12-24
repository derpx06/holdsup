#!/bin/sh
# Uses the package from its folder in a package with Test and `Pkg.test`.
set -eu
lang=julia
here=$(cd "$(dirname "$0")" && pwd)
. "$here/../../library.sh"
need julia
# Nothing is downloaded: there are no other packages. Without a registry, Pkg would fetch the general one.
mkdir -p "$dir/depot/registries/Empty"
cat > "$dir/depot/registries/Empty/Registry.toml" << 'END'
name = "Empty"
uuid = "7b0f3a52-6c1e-4d5b-9a38-0d4e1f2c6b7a"
repo = ""
[packages]
END
export JULIA_PKG_OFFLINE=true JULIA_PKG_SERVER= JULIA_DEPOT_PATH="$dir/depot$sep"

cp -r "$here/project/." "$dir/project"
cp -r "$root/frontends/julia" "$dir/source"

tests() { julia --startup-file=no --project=. -e 'using Pkg; Pkg.test()'; }
cases "tests passed" "BROKEN: discounted(price: 0, off: 1) returned -1" "nonsense"

# With every rule fine: proof files that were left out, and what the engine says about those that it didn't check.
fake left '{"schema": 1, "errors": [], "left_out": 2, "results": [{"id": "a#b/x", "ok": true, "message": "fine"}]}'
expect "proof files that were left out fail" fail "holdsup left out 2 proof files" PROOFS=good HOLDSUP_BIN="$dir/left$exe"
if [ -z "$exe" ]; then
  mkdir "$dir/outside" "$dir/project/links"
  cp "$dir/project/good/"* "$dir/project/links/"
  for f in "$dir/project/good/"*roof*; do cp "$f" "$dir/outside/"; done
  ln -s "$dir/outside" "$dir/project/links/linked"
  expect "a proof file that is not checked is named" pass "is not checked, because that is a link out of the project" PROOFS=links
fi

. "$here/../../kotlin/library/windows.sh"
cat > "$dir/engine.jl" <<'END'
import Holdsup
for line in split(ENV["WINDOWS"], '\n')
    println("engine: ", try Holdsup.windows_engine(error, split(line, '|')...) catch e; e.msg end)
end
END
(tests() { windows julia --startup-file=no --project="$dir/source" "$dir/engine.jl"; }; expect "on Windows, only holdsup.exe would be started" pass "" PROOFS=good)
expect "each rule is named" pass "good/shop_proof.jl#discounted/never-negative" PROOFS=good
expect "tested is not proven" fail "TESTED: " PROOFS=good ACCEPT=
expect "what can't be decided fails" fail "UNKNOWN: " PROOFS=unknown
expect "unless it is accepted" pass "tests passed" PROOFS=unknown ACCEPT=UNKNOWN
expect "accepting UNKNOWN doesn't accept a broken rule" fail "BROKEN: " PROOFS=broken ACCEPT=UNKNOWN
expect "one broken rule of two with the same id fails" fail "a#b/x-0: one" PROOFS=good HOLDSUP_BIN="$dir/twice$exe"
fake same '{"schema": 1, "errors": [], "results": [{"id": "a#b/x", "ok": true, "message": "fine"}, {"id": "a#b/x", "ok": true, "message": "fine"}]}'
expect "two rules with the same id are two tests" pass "tests passed" PROOFS=good HOLDSUP_BIN="$dir/same$exe"
expect "a proof of the package's own code" pass "test/shop_proof.jl#discounted/never-negative" PROOFS=test

# Tests that never look at what the rules say.
printf '#!/bin/sh\necho too deep >&2\nkill -ABRT $$\n' > "$dir/dies"
chmod +x "$dir/dies"
cp "$dir/project/test/runtests.jl" "$dir/"
plain() {
  printf 'using Holdsup, Test\n%s\n' "$2" > "$dir/project/test/runtests.jl"
  expect "$1: every rule passes" pass "tests passed" PROOFS=good
  expect "$1: a broken rule fails" fail "BROKEN: discounted(price: 0, off: 1) returned -1" PROOFS=broken
  [ -n "$exe" ] || expect "$1: an engine that crashes fails" fail "holdsup stopped without a result: too deep" PROOFS=good HOLDSUP_BIN="$dir/dies"
}
rules='check_contracts([ENV["PROOFS"]])'
plain "the result is ignored" "$rules"
plain "a test that is true for any rules" "@testset \"contracts\" begin @test !isempty($rules) end"
plain "a generator that nobody runs" "checks = (@test(Holdsup.verify(rule)) for rule in $rules)"
plain "a test set without a test" "@testset \"\$(rule.id)\" for rule in $rules; rule.ok; end"
printf 'using Holdsup\ncheck = @async %s\nwhile !istaskdone(check) sleep(0.1) end\n' "$rules" > "$dir/project/test/runtests.jl"
expect "a task whose exception nobody reads says what is broken" pass "BROKEN: discounted(price: 0, off: 1) returned -1" PROOFS=broken
cp "$dir/runtests.jl" "$dir/project/test/"

sed 's/max(0, price - off)/price - off/' "$here/project/src/Shop.jl" > "$dir/project/src/Shop.jl"
expect "changed code is checked again" fail "BROKEN: " PROOFS=test

# A project that needs another package, and has Holdsup among its own.
mkdir -p "$dir/prices/src" "$dir/needs"
printf 'name = "Prices"\nuuid = "3c6d2a0e-5b1f-4e7a-8d29-6f0a1b2c3d4e"\nversion = "0.1.0"\n' > "$dir/prices/Project.toml"
printf 'module Prices\nexport lowest\nlowest() = 0\nend\n' > "$dir/prices/src/Prices.jl"
printf 'using Prices\ndiscounted(price, off) = max(lowest(), price - off)\n' > "$dir/needs/shop.jl"
cp "$here/project/good/shop_proof.jl" "$dir/needs/"
(cd "$dir/needs" && julia --startup-file=no --project=. -e 'using Pkg; Pkg.develop([PackageSpec(path="../prices"), PackageSpec(path="../source")])') > "$dir/log" 2>&1 || { cat "$dir/log"; exit 1; }
tests() { cd "$dir/needs" && "$HOLDSUP_BIN" check --accept TESTED; }
expect "code that needs packages passes" pass "3 tested" PROOFS=needs
sed -i.old 's/= 0$/= -1/' "$dir/prices/src/Prices.jl"
expect "changed code of a package is checked again" fail "1 broken, 2 tested" PROOFS=needs

# In a container, a user can be one that the system doesn't know, whose home folder can't be written.
cp -r "$here/project/good" "$dir/homeless"
tests() { cd "$dir/homeless" && env -u JULIA_DEPOT_PATH HOME="$dir/nowhere" "$HOLDSUP_BIN" check --accept TESTED; }
expect "no home folder" pass "3 tested" PROOFS=.
# Windows knows the folder without a variable.
{ [ -n "$exe" ] || [ -d "$dir/homeless/.holdsup/home" ]; } && [ ! -e "$dir/nowhere" ] || { echo "WRONG: $lang: it was not without a home folder"; exit 1; }

# A package that is installed only where JULIA_DEPOT_PATH says. Pkg installs from a git repository, so there is one.
mkdir "$dir/alone"
sed -i.old 's/= -1$/= 0/' "$dir/prices/src/Prices.jl"
cp "$dir/needs/shop.jl" "$dir/needs/shop_proof.jl" "$dir/alone/"
cat > "$dir/install.jl" << 'END'
using Pkg, LibGit2
repo = LibGit2.init("../prices")
LibGit2.add!(repo, "Project.toml", "src/Prices.jl")
me = LibGit2.Signature("test", "test@localhost")
LibGit2.commit(repo, "prices"; author=me, committer=me)
Pkg.add(PackageSpec(path="../prices"))
END
(cd "$dir/alone" && julia --startup-file=no --project=. "$dir/install.jl") > "$dir/log" 2>&1 || { cat "$dir/log"; exit 1; }
tests() { cd "$dir/alone" && "$HOLDSUP_BIN" check --accept TESTED; }
expect "a package from JULIA_DEPOT_PATH" pass "3 tested" PROOFS=alone
expect "which is nowhere else" fail "Prices" PROOFS=alone JULIA_DEPOT_PATH="$dir/other"
