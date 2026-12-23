// The library that `*.proof.swift` files import: `Proof`, `contract`, and the ranges for inputs.

/// A range of values. `vir` is the range as in docs/VIR.md, written as JSON. `decode` makes a value from its JSON.
public struct Domain<Value> {
    let vir: String
    let decode: (JSON) -> Value
}

/// Every Int.
public func int() -> Domain<Int> { int(Int.min...Int.max) }

/// Whole numbers in a range, of any integer type.
public func int<T: FixedWidthInteger>(_ range: ClosedRange<T>) -> Domain<T> {
    Domain(vir: "{\"int_range\":[\"\(range.lowerBound)\",\"\(range.upperBound)\"]}") { T($0.text)! }
}

/// Every Double, including NaN and infinities.
public func number() -> Domain<Double> { Domain(vir: "{\"f64_any\":true}", decode: decodeDouble) }

/// Every finite Double in a range.
public func number(_ range: ClosedRange<Double>) -> Domain<Double> {
    let ends = [range.lowerBound, range.upperBound].map { x in
        let digits = String(x.bitPattern, radix: 16)
        return "\"0x" + String(repeating: "0", count: 16 - digits.count) + digits + "\""
    }
    return Domain(vir: "{\"f64_range\":[\(ends[0]),\(ends[1])]}", decode: decodeDouble)
}

private func decodeDouble(_ j: JSON) -> Double {
    switch j.text {
    case "NaN": return .nan
    case "Infinity": return .infinity
    case "-Infinity": return -.infinity
    default: return Double(j.text)!
    }
}

public func bool() -> Domain<Bool> { Domain(vir: "{\"bool_any\":true}") { $0.bool } }

/// One of these strings, enum cases or other values with a name.
public func oneOf<T>(_ values: T...) -> Domain<T> {
    let names = values.map { "[\(quote("\($0)")),{\"unit_any\":true}]" }
    return Domain(vir: "{\"union_of\":[\(names.joined(separator: ","))]}") { j in values.first { "\($0)" == j.text }! }
}

/// Arrays with a length from `min` to `max`.
public func array<T>(_ item: Domain<T>, min: Int = 0, max: Int) -> Domain<[T]> {
    Domain(vir: "{\"array_of\":\(item.vir),\"min\":\(min),\"max\":\(max)}") { $0.list.map(item.decode) }
}

public func tuple<A, B>(_ a: Domain<A>, _ b: Domain<B>) -> Domain<(A, B)> {
    Domain(vir: "{\"record_of\":[[\"0\",\(a.vir)],[\"1\",\(b.vir)]]}") { (a.decode($0.list[0]), b.decode($0.list[1])) }
}

public func tuple<A, B, C>(_ a: Domain<A>, _ b: Domain<B>, _ c: Domain<C>) -> Domain<(A, B, C)> {
    Domain(vir: "{\"record_of\":[[\"0\",\(a.vir)],[\"1\",\(b.vir)],[\"2\",\(c.vir)]]}") {
        (a.decode($0.list[0]), b.decode($0.list[1]), c.decode($0.list[2]))
    }
}

/// A struct or object with fields. `declare` names them, and returns a closure that makes the value.
public func record<T>(_ declare: (Fields) -> () -> T) -> Domain<T> {
    let fields = Fields()
    let make = declare(fields)
    return Domain(vir: "{\"record_of\":\(fields.vir)}") { j in
        fields.fill(j)
        return make()
    }
}

/// A value or nil.
public func optional<T>(_ item: Domain<T>) -> Domain<T?> {
    Domain(vir: "{\"option_of\":\(item.vir)}") { if case .null = $0 { return nil } else { return item.decode($0) } }
}

/// An input. Call it to get its value: `price()`.
public final class Input<Value> {
    let name: String
    var value: Value?

    init(_ name: String) { self.name = name }

    public func callAsFunction() -> Value {
        guard let value else { fatalError("`\(name)` can only be read inside a rule or `call`") }
        return value
    }
}

/// Names with their ranges.
public class Fields {
    private var inputs: [(name: String, vir: String, fill: (JSON) -> Void)] = []

    public func input<T>(_ name: String, _ domain: Domain<T>) -> Input<T> {
        let input = Input<T>(name)
        inputs.append((name, domain.vir, { input.value = domain.decode($0) }))
        return input
    }

    var vir: String { "[" + inputs.map { "[\(quote($0.name)),\($0.vir)]" }.joined(separator: ",") + "]" }

    /// Always makes new values.
    func fill(_ json: JSON) {
        for i in inputs { i.fill(json[i.name]) }
    }
}

/// What a function must do.
public final class Contract: Fields {
    let name: String, file: String, line: Int
    var requirements: [(name: String, rule: () throws -> Bool)] = []
    var promises: [(name: String, rule: (Any) throws -> Bool)] = []
    var failure: (() throws -> Bool)?
    var function: (() throws -> Any)?

    init(_ name: String, _ file: String, _ line: Int) { (self.name, self.file, self.line) = (name, file, line) }

    /// What callers promise. Inputs that break it are not tried.
    public func requires(_ name: String, _ rule: @escaping () throws -> Bool) { requirements.append((name, rule)) }

    /// The inputs for which the function may throw. A crash, such as an overflow, is never allowed: it ends the process.
    public func mayFail(_ rule: @escaping () throws -> Bool) { failure = rule }

    /// Runs the function under test.
    @discardableResult
    public func call<R>(_ function: @escaping () throws -> R) -> Call<R> {
        precondition(self.function == nil, "`\(name)` has more than one `call`")
        self.function = function
        return Call(contract: self)
    }
}

public struct Call<R> {
    let contract: Contract

    /// What the function promises about its result.
    @discardableResult
    public func ensures(_ name: String, _ rule: @escaping (R) throws -> Bool) -> Call {
        contract.promises.append((name, { try rule($0 as! R) }))
        return self
    }
}

/// Holds the contracts of a proof file.
public protocol Proof {
    static func contracts()
}

var declared: [Contract] = []

/// States what a function must do. `name` is what reports call it.
public func contract(_ name: String, file: String = #filePath, line: Int = #line, _ declare: (Contract) -> Void) {
    let c = Contract(name, file, line)
    declare(c)
    precondition(c.function != nil, "the contract for `\(name)` has no `call`")
    declared.append(c)
}
