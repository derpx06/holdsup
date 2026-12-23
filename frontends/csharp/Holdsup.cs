// The library that `*.proof.cs` files use: `Contract`, and the ranges for its inputs.

using System.Globalization;
using System.Numerics;
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Text.Json;

namespace Holdsup;

/// <summary>Marks a static method without parameters that declares contracts.</summary>
[AttributeUsage(AttributeTargets.Method)]
public sealed class ProofAttribute : Attribute;

/// <summary>A range of values. The type that the function asks for decides which C# value is made.</summary>
/// <param name="Describe">The range as in docs/VIR.md.</param>
/// <param name="Decode">Makes a value of the type from its JSON.</param>
public sealed record Domain(Func<Type, object> Describe, Func<JsonElement, Type, object?> Decode);

public sealed record Declared(
    string Label, string File, int Line, Delegate Fn, Dictionary<string, Domain> Inputs,
    Dictionary<string, Delegate> Requires, Dictionary<string, Delegate> Ensures, Delegate? MayFail);

public static class Proofs
{
    public static readonly List<Declared> All = [];

    /// <summary>
    /// States what <paramref name="fn"/> must do for every input in the ranges.
    /// Rules are lambdas that return true. They take the inputs that they need by name, and `ensures` rules first take the result.
    /// `mayFail` says for which inputs the function may throw.
    /// </summary>
    public static void Contract(
        Delegate fn, Dictionary<string, Domain> inputs, Dictionary<string, Delegate>? ensures = null,
        Dictionary<string, Delegate>? requires = null, Delegate? mayFail = null, string? name = null,
        [CallerFilePath] string file = "", [CallerLineNumber] int line = 0)
    {
        var label = name ?? (fn.Method.Name.Contains('<') ? "function" : $"{fn.Method.DeclaringType?.Name}.{fn.Method.Name}");
        var names = fn.Method.GetParameters().Select(p => p.Name!).ToList();
        // A mistake in the contract is not a bug in the code under test.
        if (!names.ToHashSet().SetEquals(inputs.Keys))
            throw new ArgumentException($"{file}:{line}: the inputs of `{label}` must be its parameters: {string.Join(", ", names)}");
        void Check(string rule, Delegate f, int skip)
        {
            var unknown = f.Method.GetParameters().Skip(skip).FirstOrDefault(p => !inputs.ContainsKey(p.Name!));
            if (unknown != null || f.Method.GetParameters().Length < skip)
                throw new ArgumentException($"{file}:{line}: the rule `{rule}` must take {(skip == 1 ? "the result, and then " : "")}inputs by name, but not `{unknown?.Name}`");
        }
        foreach (var (n, f) in ensures ?? []) Check(n, f, 1);
        foreach (var (n, f) in requires ?? []) Check(n, f, 0);
        if (mayFail != null) Check("mayFail", mayFail, 0);
        All.Add(new(label, file, line, fn, inputs, requires ?? [], ensures ?? [], mayFail));
    }

    /// <summary>Every value of a whole-number type, or those from `min` to `max`. Any numeric parameter can take one.</summary>
    public static Domain Int(BigInteger? min = null, BigInteger? max = null) => new(
        t =>
        {
            BigInteger? End(string field) => Whole(t.GetField(field)?.GetValue(null) ?? throw new ArgumentException($"`Int` can't be used for a {t.Name}"));
            var real = t == typeof(double) || t == typeof(float) || t == typeof(decimal);
            if (real && (min == null || max == null)) throw new ArgumentException($"`Int` needs bounds for a {t.Name}");
            var (lo, hi) = real || t == typeof(BigInteger) ? (null, null) : (End("MinValue"), End("MaxValue"));
            if (min < lo || max > hi) throw new ArgumentException($"the range from {min} to {max} doesn't fit in {t.Name}");
            return new { int_range = new[] { (min ?? lo)?.ToString(), (max ?? hi)?.ToString() } };
        },
        (j, t) =>
        {
            var n = BigInteger.Parse(j.ValueKind == JsonValueKind.String ? j.GetString()! : j.GetRawText(), CultureInfo.InvariantCulture);
            return t == typeof(BigInteger) ? n : Convert.ChangeType((decimal)n, t, CultureInfo.InvariantCulture);
        });

    /// <summary>
    /// Every double, including NaN and infinities. With bounds: every finite double between them.
    /// A float or decimal parameter gets the nearest value.
    /// </summary>
    public static Domain Number() => new(
        t => t != typeof(decimal) ? new { f64_any = true } : throw new ArgumentException("`Number` needs bounds for a decimal"), DecodeNumber);

    public static Domain Number(double min, double max) => new(
        _ => new { f64_range = new[] { min, max }.Select(x => $"0x{BitConverter.DoubleToUInt64Bits(x):x16}") }, DecodeNumber);

    static object? DecodeNumber(JsonElement j, Type t)
    {
        var x = j.ValueKind == JsonValueKind.Number ? j.GetDouble() : j.GetString() switch
        {
            "NaN" => double.NaN,
            "Infinity" => double.PositiveInfinity,
            "-Infinity" => double.NegativeInfinity,
            _ => -0.0,
        };
        return t == typeof(double) ? x : Convert.ChangeType(x, t, CultureInfo.InvariantCulture);
    }

    public static Domain Bool() => new(_ => new { bool_any = true }, (j, _) => j.GetBoolean());

    /// <summary>One of these strings or enum values.</summary>
    public static Domain OneOf(params object[] values) => new(
        _ => new { union_of = values.Select(v => new object[] { v.ToString()!, new { unit_any = true } }) },
        (j, _) => values.First(v => v.ToString() == j.GetString()));

    /// <summary>Arrays, lists and other collections with a length from `min` to `max`.</summary>
    public static Domain List(Domain item, int max, int min = 0) => new(
        t => new { array_of = item.Describe(ItemType(t)), min, max },
        (j, t) =>
        {
            var type = ItemType(t);
            var xs = Array.CreateInstance(type, j.GetArrayLength());
            for (var i = 0; i < xs.Length; i++) xs.SetValue(item.Decode(j[i], type), i);
            if (t.IsArray) return xs;
            var list = typeof(List<>).MakeGenericType(type);
            return Activator.CreateInstance(t.IsAssignableFrom(list) ? list : t, xs);
        });

    static Type ItemType(Type t) => t.GetElementType() ?? t.GetGenericArguments().FirstOrDefault() ?? throw new ArgumentException($"`List` can't be used for {t.Name}");

    /// <summary>A tuple with exactly these items.</summary>
    public static Domain Tuple(params Domain[] items) => new(
        t => new { record_of = items.Select((d, i) => new[] { $"{i}", d.Describe(t.GetGenericArguments()[i]) }) },
        (j, t) => Activator.CreateInstance(t, items.Select((d, i) => d.Decode(j[i], t.GetGenericArguments()[i])).ToArray()));

    /// <summary>An object of a class, record or struct. Fields go to the constructor's parameters or to properties with the same name.</summary>
    public static Domain Record(Dictionary<string, Domain> fields) => new(
        t => new { record_of = fields.Select(f => new[] { f.Key, f.Value.Describe(Member(t, f.Key).Type) }) },
        (j, t) =>
        {
            var values = fields.ToDictionary(f => f.Key, f => f.Value.Decode(j.GetProperty(f.Key), Member(t, f.Key).Type), StringComparer.OrdinalIgnoreCase);
            var make = t.GetConstructors().Where(c => c.GetParameters().All(p => values.ContainsKey(p.Name!))).MaxBy(c => c.GetParameters().Length);
            var given = make?.GetParameters().Select(p => p.Name!).ToHashSet(StringComparer.OrdinalIgnoreCase) ?? [];
            var made = make != null ? make.Invoke(given.Select(n => values[n]).ToArray()) : Activator.CreateInstance(t)!;
            foreach (var (n, v) in values)
                if (!given.Contains(n)) Member(t, n).Set(made, v);
            return made;
        });

    static (Type Type, Action<object, object?> Set) Member(Type t, string name)
    {
        const BindingFlags any = BindingFlags.Public | BindingFlags.Instance | BindingFlags.IgnoreCase;
        if (t.GetProperty(name, any) is { } p) return (p.PropertyType, p.SetValue);
        if (t.GetField(name, any) is { } f) return (f.FieldType, f.SetValue);
        throw new ArgumentException($"{t.Name} has no public `{name}`");
    }

    /// <summary>A value or null.</summary>
    public static Domain Optional(Domain item) => new(
        t => new { option_of = item.Describe(Nullable.GetUnderlyingType(t) ?? t) },
        (j, t) => j.ValueKind == JsonValueKind.Null ? null : item.Decode(j, Nullable.GetUnderlyingType(t) ?? t));

    internal static BigInteger Whole(object v) => BigInteger.Parse(((IFormattable)v).ToString("D", CultureInfo.InvariantCulture), CultureInfo.InvariantCulture);
}
