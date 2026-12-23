// Runs contracts as tests of xUnit, NUnit or MSTest, without needing any of them.

using System.ComponentModel;
using System.Diagnostics;
using System.Runtime.CompilerServices;
using System.Text;
using System.Text.Json;

namespace Holdsup;

/// <summary>One rule of a contract, already checked.</summary>
public sealed record Rule(string Id, bool Ok, string Message)
{
    /// <summary>Fails if the rule does not hold, and says why.</summary>
    public void Verify()
    {
        if (!Ok) throw new Exception(Message);
    }

    /// <summary>The name of the test.</summary>
    public override string ToString() => Id;
}

/// <summary>
/// Runs contracts as tests. With xUnit, each rule becomes a test of its own:
/// <code>
/// public static IEnumerable&lt;object[]&gt; Rules() => Contracts.Check(["Proofs"]);
///
/// [Theory, MemberData(nameof(Rules), DisableDiscoveryEnumeration = true)]
/// public void Contract(Rule rule) => rule.Verify();
/// </code>
/// The same method works for NUnit's TestCaseSource and MSTest's DynamicData. DisableDiscoveryEnumeration keeps xUnit from running the
/// engine twice.
/// <para>
/// A test that passes is no proof. holdsup can only run C# code on many inputs, which it calls TESTED.
/// </para>
/// It needs holdsup's engine, on PATH or where the environment variable HOLDSUP_BIN says. Nothing remembers a result: `dotnet test` always
/// runs the tests, and the engine compiles code that changed, also after `--no-build`.
/// </summary>
public static class Contracts
{
    /// <summary>Checks the proof files in these files and folders, or in the whole project.</summary>
    /// <param name="paths">Relative to the folder of the project (*.csproj) that calls this.</param>
    /// <param name="accept">The verdicts besides PROVEN that pass: BOUNDED, TESTED or UNKNOWN. Without it, only TESTED.</param>
    /// <param name="caller">Filled in by the compiler.</param>
    public static IEnumerable<object[]> Check(string[]? paths = null, string[]? accept = null, [CallerFilePath] string caller = "")
    {
        var bin = Environment.GetEnvironmentVariable("HOLDSUP_BIN");
        var start = new ProcessStartInfo(string.IsNullOrEmpty(bin) ? "holdsup" : bin)
        {
            WorkingDirectory = Project(caller), StandardOutputEncoding = Encoding.UTF8, StandardErrorEncoding = Encoding.UTF8,
            RedirectStandardInput = true, RedirectStandardOutput = true, RedirectStandardError = true,
        };
        foreach (var a in new[] { "check", "--json", "--language", "csharp" }) start.ArgumentList.Add(a);
        foreach (var a in accept ?? ["TESTED"])
        {
            start.ArgumentList.Add("--accept");
            start.ArgumentList.Add(a);
        }
        foreach (var p in paths ?? []) start.ArgumentList.Add(p.StartsWith('-') ? "./" + p : p);

        Process run;
        try
        {
            run = Process.Start(start)!;
        }
        catch (Win32Exception e)
        {
            throw new Exception($"holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.\n{e.Message}");
        }
        using var _ = run;
        run.StandardInput.Close();
        var err = run.StandardError.ReadToEndAsync();
        var output = run.StandardOutput.ReadToEnd();

        JsonElement report;
        try
        {
            report = JsonDocument.Parse(output).RootElement;
        }
        catch (JsonException)
        {
            throw new Exception($"holdsup stopped without a result: {err.Result.Trim()}");
        }
        if (report.GetProperty("schema").GetRawText() != "1") throw new Exception("this version of holdsup prints results that this package can't read");
        var errors = report.GetProperty("errors").EnumerateArray().Select(e => $"{e.GetProperty("file")}:{e.GetProperty("line")}: {e.GetProperty("message")}").ToList();
        if (errors.Count > 0) throw new Exception(string.Join("\n", errors));
        var rules = report.GetProperty("results").EnumerateArray()
            .Select(r => new object[] { new Rule(r.GetProperty("id").GetString()!, r.GetProperty("ok").ValueKind == JsonValueKind.True, r.GetProperty("message").GetString()!) }).ToList();
        return rules.Count > 0 ? rules : throw new Exception("holdsup found no contracts");
    }

    /// Test tools run in the folder with the compiled code, so the project is looked for: from the source file, or from the compiled
    /// code if the compiler was told to leave the real paths out.
    static string Project(string caller)
    {
        var start = File.Exists(caller) ? Path.GetDirectoryName(caller) : AppContext.BaseDirectory;
        for (var dir = new DirectoryInfo(start!); dir != null; dir = dir.Parent)
            if (dir.EnumerateFiles("*.*proj").Any()) return dir.FullName;
        return Directory.GetCurrentDirectory();
    }
}
