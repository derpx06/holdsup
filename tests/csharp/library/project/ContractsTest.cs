using Holdsup;
using Xunit;

public class ContractsTest
{
    static string? Env(string name) => Environment.GetEnvironmentVariable(name);

    public static IEnumerable<object[]> Rules() => Contracts.Check([Env("PROOFS")!], Env("ACCEPT")?.Split(' ', StringSplitOptions.RemoveEmptyEntries));

    [Theory, MemberData(nameof(Rules), DisableDiscoveryEnumeration = true)]
    public void Contract(Rule rule) => rule.Verify();
}
