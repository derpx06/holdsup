// Runs the real methods for holdsup. One JSON object per line each way; see protocol/PROTOCOL.md.
//
// The protocol goes through the files that HOLDSUP_REQUESTS and HOLDSUP_REPLIES name. Standard output is for what the code prints.

using System.Collections;
using System.IO.Pipes;
using System.Numerics;
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Text.Encodings.Web;
using System.Text.Json;
using System.Text.RegularExpressions;
using Microsoft.Win32.SafeHandles;

namespace Holdsup;

static class Runner
{
    static readonly Dictionary<string, Declared> contracts = [];
    static string root = "";

    static void Main(string[] args)
    {
        root = args[0] + "/";
        using var input = new StreamReader(Open("HOLDSUP_REQUESTS", PipeDirection.In));
        using var output = new StreamWriter(Open("HOLDSUP_REPLIES", PipeDirection.Out)) { AutoFlush = true };
        string? broken = null;
        try
        {
            Load();
        }
        catch (Exception e)
        {
            broken = Failure(e);
        }
        var json = new JsonSerializerOptions { Encoder = JavaScriptEncoder.UnsafeRelaxedJsonEscaping };
        while (input.ReadLine() is { } line)
        {
            object reply;
            try
            {
                var request = JsonDocument.Parse(line).RootElement;
                reply = broken != null ? new { error = broken } : request.GetProperty("op").GetString() switch
                {
                    "describe" => Describe(),
                    "call" => Call(contracts[request.GetProperty("contract").GetString()!], request.GetProperty("inputs")),
                    var op => new { error = $"unknown request {op}" },
                };
            }
            catch (Exception e)
            {
                reply = new { error = Failure(e) };
            }
            output.WriteLine(JsonSerializer.Serialize(reply, json));
        }
    }

    /// One of the two files. On Windows they are named pipes, elsewhere descriptors under the name /dev/fd/N.
    static Stream Open(string variable, PipeDirection way)
    {
        var name = Environment.GetEnvironmentVariable(variable)!;
        if (!OperatingSystem.IsWindows())
            return new FileStream(new SafeFileHandle(int.Parse(name["/dev/fd/".Length..]), false), way == PipeDirection.In ? FileAccess.Read : FileAccess.Write);
        var pipe = new NamedPipeClientStream(".", name[@"\\.\pipe\".Length..], way);
        pipe.Connect();
        return pipe;
    }

    static void Load()
    {
        const BindingFlags any = BindingFlags.Static | BindingFlags.Public | BindingFlags.NonPublic;
        foreach (var proof in typeof(Runner).Assembly.GetTypes().SelectMany(t => t.GetMethods(any)).Where(m => m.IsDefined(typeof(ProofAttribute))))
            proof.Invoke(null, null);
        foreach (var c in Proofs.All.OrderBy(c => c.File, StringComparer.Ordinal).ThenBy(c => c.Line))
        {
            var id = $"{Relative(c.File)}#{c.Label}";
            var n = 1;
            while (!contracts.TryAdd(n == 1 ? id : $"{id}.{n}", c)) n++;
        }
    }

    static string Relative(string file)
    {
        if (OperatingSystem.IsWindows()) file = file.Replace('\\', '/');
        return file.StartsWith(root, OperatingSystem.IsWindows() ? StringComparison.OrdinalIgnoreCase : StringComparison.Ordinal) ? file[root.Length..] : file;
    }

    static string Failure(Exception e)
    {
        while (e is TargetInvocationException && e.InnerException != null) e = e.InnerException;
        return $"{e.GetType().Name}: {e.Message}";
    }

    static object Describe()
    {
        object Rules(Declared c, Dictionary<string, Delegate> rules) => rules.Keys.Select(n => new { name = n, text = Text(c, n) });
        return new
        {
            protocol = 1,
            language = "csharp",
            contracts = contracts.Select(x => new
            {
                id = x.Key, label = x.Value.Label, file = Relative(x.Value.File), line = x.Value.Line,
                inputs = x.Value.Fn.Method.GetParameters().Select(p => new[] { p.Name!, x.Value.Inputs[p.Name!].Describe(p.ParameterType) }),
                requires = Rules(x.Value, x.Value.Requires), ensures = Rules(x.Value, x.Value.Ensures),
                may_fail = x.Value.MayFail != null ? Text(x.Value, "mayFail") : null,
            }),
        };
    }

    /// The source of a rule, to show to people.
    static string Text(Declared c, string name)
    {
        var after = string.Join("\n", File.ReadLines(c.File).Skip(c.Line - 1));
        var rule = Regex.Match(after, Regex.Escape(name) + @"""?\]?\s*[=:]\s*\([^)]*\)\s*=>\s*((?:[^][(){},]|\((?<d>)|\)(?<-d>)|\[(?<d>)|\](?<-d>)|\{(?<d>)|\}(?<-d>)|(?(d),|(?!)))+)");
        return rule.Success ? Regex.Replace(rule.Groups[1].Value, @"\s+", " ").Trim() : name;
    }

    static object Call(Declared c, JsonElement json)
    {
        // Fresh values each time, so that code which changes its inputs can't affect the rules.
        object?[] Fresh(IEnumerable<ParameterInfo> ps) => ps.Select(p => c.Inputs[p.Name!].Decode(json.GetProperty(p.Name!), p.ParameterType)).ToArray();
        bool Holds(Delegate rule, params object?[] result)
        {
            try
            {
                return rule.DynamicInvoke([.. result, .. Fresh(rule.Method.GetParameters().Skip(result.Length))]) is true;
            }
            catch (TargetInvocationException)
            {
                return false;
            }
        }

        if (!c.Requires.Values.All(r => Holds(r))) return new { allowed = false };
        object? result;
        var given = Fresh(c.Fn.Method.GetParameters());
        try
        {
            result = c.Fn.DynamicInvoke(given);
        }
        catch (TargetInvocationException e)
        {
            return new { allowed = true, threw = Failure(e), may_fail = c.MayFail != null && Holds(c.MayFail) };
        }
        var returned = Encode(result, 0);
        return new { allowed = true, returned, rules = c.Ensures.ToDictionary(r => r.Key, r => Holds(r.Value, result)) };
    }

    static object? Encode(object? v, int depth)
    {
        switch (v)
        {
            case null or bool or string or decimal:
                return v;
            case double or float or Half:
                var x = Convert.ToDouble(v is Half h ? (double)h : v);
                return double.IsNaN(x) ? "NaN" : double.IsInfinity(x) ? (x > 0 ? "Infinity" : "-Infinity") : x == 0 && double.IsNegative(x) ? "-0" : x;
            case sbyte or byte or short or ushort or int or uint or long or ulong or nint or nuint or Int128 or UInt128 or BigInteger:
                var n = Proofs.Whole(v);
                return BigInteger.Abs(n) <= 1L << 53 ? (long)n : n.ToString();
        }
        // An object that contains itself would never end.
        if (depth > 32 || v is Enum) return v.ToString();
        if (v is IDictionary map) return map.Keys.Cast<object>().ToDictionary(k => $"{k}", k => Encode(map[k], depth + 1));
        if (v is ITuple tuple) return Enumerable.Range(0, tuple.Length).Select(i => Encode(tuple[i], depth + 1)).ToList();
        if (v is IEnumerable xs) return xs.Cast<object?>().Select(x => Encode(x, depth + 1)).ToList();
        if (v.GetType().Namespace?.StartsWith("System") == true) return v.ToString();
        const BindingFlags all = BindingFlags.Public | BindingFlags.Instance;
        var fields = v.GetType().GetFields(all).Select(f => (f.Name, Value: f.GetValue(v)));
        var properties = v.GetType().GetProperties(all).Where(p => p.GetIndexParameters().Length == 0).Select(p => (p.Name, Value: p.GetValue(v)));
        return fields.Concat(properties).ToDictionary(f => f.Name, f => Encode(f.Value, depth + 1));
    }
}
