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

# With every rule fine: proof files that were left out, and what the engine says about those that it didn't check.
fake left '{"schema": 1, "errors": [], "left_out": 2, "results": [{"id": "a#b/x", "ok": true, "message": "fine"}]}'
expect "proof files that were left out fail" fail "holdsup left out 2 proof files" PROOFS=good HOLDSUP_BIN="$dir/left$exe"
if [ -z "$exe" ]; then
  mkdir "$dir/outside"
  cp -r "$here/project/good" "$dir/project/links"
  for f in "$dir/project/good/"*roof*; do cp "$f" "$dir/outside/"; done
  ln -s "$dir/outside" "$dir/project/links/linked"
  expect "a proof file that is not checked is named" pass "is not checked, because that is a link out of the project" PROOFS=links
fi

. "$here/../../kotlin/library/windows.sh"
cp "$dir/project/ContractsTest.cs" "$dir/"
cat > "$dir/project/ContractsTest.cs" <<'END'
using System.Reflection;
using Holdsup;
using Xunit;

public class EngineTest
{
    [Fact]
    public void Engines()
    {
        // It is private to the library.
        var ask = typeof(Contracts).GetMethod("WindowsEngine", BindingFlags.NonPublic | BindingFlags.Static)!;
        var said = new List<string>();
        foreach (var line in Environment.GetEnvironmentVariable("WINDOWS")!.Split('\n'))
        {
            try { said.Add($"engine: {ask.Invoke(null, line.Split('|'))}"); }
            catch (TargetInvocationException e) { said.Add($"engine: {e.InnerException!.Message}"); }
        }
        File.WriteAllLines(Environment.GetEnvironmentVariable("ANSWERS")!, said);
    }
}
END
engines() { ANSWERS="$dir/engines" dotnet test && cat "$dir/engines"; }
tests() { windows engines; }
expect "on Windows, only holdsup.exe would be started" pass "" PROOFS=good
cp "$dir/ContractsTest.cs" "$dir/project/"
tests() { dotnet test --logger "console;verbosity=normal"; }
expect "each rule is named" pass "good/Shop.proof.cs#Shop.Discounted/never-negative" PROOFS=good
expect "tested is not proven" fail "TESTED: " PROOFS=good ACCEPT=
expect "what can't be decided fails" fail "UNKNOWN: " PROOFS=unknown
expect "unless it is accepted" pass "Passed: 2" PROOFS=unknown ACCEPT=UNKNOWN
expect "accepting UNKNOWN doesn't accept a broken rule" fail "BROKEN: " PROOFS=broken ACCEPT=UNKNOWN
expect "one broken rule of two with the same id fails" fail "a#b/x-0: one" PROOFS=good HOLDSUP_BIN="$dir/twice$exe"
fake same '{"schema": 1, "errors": [], "results": [{"id": "a#b/x", "ok": true, "message": "fine"}, {"id": "a#b/x", "ok": true, "message": "fine"}]}'
expect "two rules with the same id are two tests" pass "Passed: 2" PROOFS=good HOLDSUP_BIN="$dir/same$exe"
expect "proof files that belong to the test project pass" pass "Passed: 3" PROOFS=usual


# Tests that never look at what the rules say.
printf '#!/bin/sh\necho too deep >&2\nkill -ABRT $$\n' > "$dir/dies"
chmod +x "$dir/dies"
cp "$dir/project/ContractsTest.cs" "$dir/"
plain() {
  printf 'using Holdsup;\nusing Xunit;\npublic class ContractsTest%s\n' "$2" > "$dir/project/ContractsTest.cs"
  expect "$1: every rule passes" pass "Passed!" PROOFS=good
  expect "$1: a broken rule fails" fail "BROKEN: Shop.Discounted(price: 0, off: 1) returned -1" PROOFS=broken
  [ -n "$exe" ] || expect "$1: an engine that crashes fails" fail "holdsup stopped without a result: too deep" PROOFS=good HOLDSUP_BIN="$dir/dies"
}
rules='Contracts.Check([Environment.GetEnvironmentVariable("PROOFS")!])'
other='[Fact] public void Other() {}'
tests() { dotnet test; }
plain "the result is ignored" "{ [Fact] public void Contract() => $rules; }"
plain "a test that is true for any rules" "{ [Fact] public void Contract() => Assert.NotEmpty($rules); }"
plain "a query that nobody runs" "{ [Fact] public void Contract() { var checks = $rules.Select(r => { ((Rule)r[0]).Verify(); return 0; }); } }"
plain "a theory that doesn't look at the rule" "{ public static IEnumerable<object[]> Rules() => $rules; [Theory, MemberData(nameof(Rules))] public void Contract(Rule rule) => Assert.NotNull(rule); }"
plain "in the constructor of a fixture" "(ContractsTest.Checked all) : IClassFixture<ContractsTest.Checked> { public class Checked { public Checked() { $rules; } } [Fact] public void Other() => Assert.NotNull(all); }"
plain "in Dispose of a fixture" ": IClassFixture<ContractsTest.Checked> { public class Checked : IDisposable { public void Dispose() { $rules; } } $other }"
printf 'using Holdsup;\nusing Xunit;\npublic class ContractsTest { [Fact] public async Task Contract() { var check = Task.Run(() => %s); await Task.WhenAny(check); } }\n' "$rules" > "$dir/project/ContractsTest.cs"
tests() { dotnet test --logger "console;verbosity=normal"; } # Otherwise it hides what a passing test prints.
expect "a task whose exception nobody reads says what is broken" pass "BROKEN: Shop.Discounted(price: 0, off: 1) returned -1" PROOFS=broken
cp "$dir/ContractsTest.cs" "$dir/project/"
(cd "$dir/project" && dotnet build) > "$dir/log" 2>&1 || { cat "$dir/log"; exit 1; }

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

# Its programs can't be in a folder that has the character in its name which separates paths there.
[ -z "$exe" ] || odd="odd \$(touch pwned) '& -x"
cp -r "$here/project/good" "$dir/$odd"
tests() { cd "$dir/$odd" && "$HOLDSUP_BIN" check --accept TESTED; }
expect "a project in a folder with spaces and shell characters" pass "3 tested" PROOFS=.
cp -r "$here/project/good" "$dir/two${sep}folders"
tests() { cd "$dir/two${sep}folders" && "$HOLDSUP_BIN" check --accept TESTED; }
expect "a folder that .NET would split is an error" fail ".NET can't run a program in a folder with \`$sep\` in its name" PROOFS=.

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
# A build of the user, or the check of another test project, can run at the same time.
tests() { cd "$dir/solution" && find . -name obj -not -path "*/.holdsup/*" | grep . || echo none; }
expect "holdsup doesn't build in the folders of the projects" pass "none" PROOFS=.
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
