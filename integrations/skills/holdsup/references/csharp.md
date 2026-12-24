# C#

holdsup can only test C# code on many inputs. The best answer is `TESTED`, which is **not a proof**. The names of proof files end with `.proof.cs`.

```csharp
using Holdsup;
using static Holdsup.Proofs;

static class PriceProof
{
    [Proof]
    static void ApplyDiscount() => Contract(Price.ApplyDiscount, // a public static method, or a lambda that calls what you mean
        inputs: new() { ["price"] = Int(0, 1_000_000), ["off"] = Int(0, 100) }, // the names of its parameters
        requires: new() { ["it fits"] = (int price, int off) => off <= price },
        ensures: new() // takes the result, then any inputs by name
        {
            ["never negative"] = (int result) => result >= 0,
            ["never above the price"] = (int result, int price) => result <= price,
        },
        mayFail: (int price) => price == 0); // leave out if it must never throw
}
```

- **Ranges:** `Int(min, max)` for every number type, `Number()` or `Number(min, max)` for doubles, `Bool()`, `OneOf("a", "b")`, `List(item, max, min)`, `Tuple(a, b)`,
  `Record(new() { ["Balance"] = Int(0, 100) })`, `Optional(item)`
- `int` wraps around in rules as in the function. Use real limits, or `long` in the rule
- Put proof files in the test project. If they are in a project without the Holdsup package, that project needs `<Compile Remove="**/*.proof.cs" />`
- A solution with several projects works. If two of them have a class with one name, `holdsup check` needs the path of one test project at a time

For the tests, the test project needs a `PackageReference` to `Holdsup`, and this:

```csharp
using Holdsup;
using Xunit;

public class ContractsTest
{
    [Fact] public void Contract() => Contracts.Check(["Proofs"]); // throws unless every rule passes. Paths from the folder of the .csproj
}
```

Run `dotnet test --logger "console;verbosity=normal"`. Without the option, it hides what holdsup says about files that it didn't check. `accept: ["TESTED", "UNKNOWN"]` lets `UNKNOWN` pass as well. `holdsup` has to be on `PATH`, or in `HOLDSUP_BIN`.
