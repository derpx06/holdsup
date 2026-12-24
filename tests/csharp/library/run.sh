#!/bin/sh
# Packs the package, and uses it from a folder of packages in a project with xUnit. xUnit itself is downloaded.
set -eu
lang=csharp
here=$(cd "$(dirname "$0")" && pwd)
. "$here/../../library.sh"
need dotnet
# macOS's folder for temporary files is behind a link, and .NET can't install packages into a folder that has two names.
[ -n "$exe" ] || dir=$(cd "$dir" && pwd -P)
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1

cp -r "$here/project/." "$dir/project"
cp -r "$root/frontends/csharp" "$dir/source"
(
  dotnet pack "$dir/source/Holdsup.csproj" -c Release -o "$dir/project/feed"
  cd "$dir/project"
  dotnet build
) > "$dir/log" 2>&1 || { cat "$dir/log"; exit 1; }

# Without a double quote, unlike the other languages: .NET's own compiler does not start with one in a path.
odd="odd \$(touch pwned) ;'& -x"
tests() { dotnet test --logger "console;verbosity=normal"; }
cases "Passed: 3" "BROKEN: Shop.Discounted(price: 0, off: 1) returned -1" "bad/Shop.proof.cs(1,"
expect "each rule is named" pass "good/Shop.proof.cs#Shop.Discounted/never-negative" PROOFS=good
expect "tested is not proven" fail "TESTED: " PROOFS=good ACCEPT=
expect "what can't be decided fails" fail "UNKNOWN: " PROOFS=unknown
expect "unless it is accepted" pass "Passed: 2" PROOFS=unknown ACCEPT=UNKNOWN
expect "accepting UNKNOWN doesn't accept a broken rule" fail "BROKEN: " PROOFS=broken ACCEPT=UNKNOWN
expect "two rules with the same id" fail "Total tests: 2" PROOFS=good HOLDSUP_BIN="$dir/twice$exe"
expect "proof files that belong to the test project pass" pass "Passed: 3" PROOFS=usual

for f in good usual/shop; do cp "$dir/project/broken/Shop.cs" "$dir/project/$f/"; done
tests() { dotnet test --no-build; }
expect "changed code is checked again, without a new build" fail "BROKEN: " PROOFS=good
expect "changed code of another project, too" fail "BROKEN: " PROOFS=usual

# In a container, a user can be one that the system doesn't know, whose home folder can't be written.
cp -r "$here/project/good" "$dir/homeless"
tests() { cd "$dir/homeless" && HOME="$dir/nowhere" "$HOLDSUP_BIN" check --accept TESTED; }
expect "no home folder" pass "3 tested" PROOFS=.
# Windows knows the folder without a variable.
{ [ -n "$exe" ] || [ -d "$dir/homeless/.holdsup/home" ]; } && [ ! -e "$dir/nowhere" ] || { echo "WRONG: $lang: it was not without a home folder"; exit 1; }

# A solution: a library, one that needs it, and a test project with proofs for each.
make() { mkdir -p "$dir/solution/$1"; sed "$3" "$here/project/$2" > "$dir/solution/$1/$1.csproj"; }
none='/<Compile Remove/d; /<Compile Include/d; /EnableDefaultCompileItems/d'
make Prices usual/shop/Shop.csproj "$none"
make Shop usual/shop/Shop.csproj 's|<Compile Remove.*|<ProjectReference Include="../Prices/Prices.csproj" />|'
make Shop.Tests Shop.Tests.csproj "$none; s|usual/shop/Shop.csproj|../Shop/Shop.csproj|"
make Prices.Tests Shop.Tests.csproj "$none; s|usual/shop/Shop.csproj|../Prices/Prices.csproj|"
cp -r "$dir/project/feed" "$dir/solution/feed"
sed 's|"packages"|"../project/packages"|' "$here/project/nuget.config" > "$dir/solution/nuget.config"
echo 'public static class Prices { public static int Lowest() => 0; public static int Least(int a, int b) => Math.Min(a, b); }' > "$dir/solution/Prices/Prices.cs"
sed 's/Math.Max(0,/Math.Max(Prices.Lowest(),/' "$here/project/good/Shop.cs" > "$dir/solution/Shop/Shop.cs"
cp "$here/project/good/Shop.proof.cs" "$here/project/ContractsTest.cs" "$dir/solution/Shop.Tests/"
sed 's/ShopProof/PricesProof/; s/Shop.Discounted/Prices.Least/; s/\["price"\]/["a"]/; s/\["off"\]/["b"]/; s/int price/int a/; s/<= price/<= a/' "$here/project/good/Shop.proof.cs" > "$dir/solution/Prices.Tests/Prices.proof.cs"
cp "$here/project/ContractsTest.cs" "$dir/solution/Prices.Tests/"
(cd "$dir/solution" && dotnet new sln -n All && dotnet sln add Prices Shop Shop.Tests Prices.Tests) > "$dir/log" 2>&1 || { cat "$dir/log"; exit 1; }
tests() { cd "$dir/solution" && "$HOLDSUP_BIN" check --accept TESTED; }
expect "a solution with several projects" pass "6 tested" PROOFS=.
tests() { cd "$dir/solution" && dotnet test --logger "console;verbosity=normal"; }
expect "each test project has its own rules" pass "Prices.proof.cs#Prices.Least/never-negative" PROOFS=.
make Other usual/shop/Shop.csproj "$none"
make Other.Tests Shop.Tests.csproj "$none; s|usual/shop/Shop.csproj|../Other/Other.csproj|"
cp "$here/project/good/Shop.cs" "$dir/solution/Other/"
sed 's/ShopProof/OtherProof/' "$here/project/good/Shop.proof.cs" > "$dir/solution/Other.Tests/Other.proof.cs"
tests() { cd "$dir/solution" && "$HOLDSUP_BIN" check --accept TESTED; }
expect "two projects with one class together" fail "The type 'Shop' exists in both" PROOFS=.
tests() { cd "$dir/solution" && "$HOLDSUP_BIN" check --accept TESTED Other.Tests; }
expect "one at a time" pass "3 tested" PROOFS=.
sed 's/ => 0;/ => -1;/' "$dir/solution/Prices/Prices.cs" > "$dir/Prices.cs"
cp "$dir/Prices.cs" "$dir/solution/Prices/Prices.cs"
tests() { cd "$dir/solution" && "$HOLDSUP_BIN" check --accept TESTED Shop.Tests; }
expect "changed code of a project that another one needs" fail "1 broken, 2 tested" PROOFS=.
