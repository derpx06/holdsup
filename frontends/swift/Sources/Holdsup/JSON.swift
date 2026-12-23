// Just enough JSON for the protocol, without Foundation, which is slow to load.

/// Numbers stay text, so that every range can read them exactly.
enum JSON {
    case null
    case bool(Bool)
    case text(String)
    case list([JSON])
    case object([String: JSON])

    var text: String { if case .text(let s) = self { return s } else { fatalError("bad input: \(self)") } }
    var bool: Bool { if case .bool(let b) = self { return b } else { fatalError("bad input: \(self)") } }
    var list: [JSON] { if case .list(let xs) = self { return xs } else { fatalError("bad input: \(self)") } }
    subscript(name: String) -> JSON { if case .object(let o) = self { return o[name] ?? .null } else { fatalError("bad input: \(self)") } }

    init(_ line: String) {
        var reader = Reader(s: Array(line.utf8))
        self = reader.value()
    }
}

private struct Reader {
    let s: [UInt8]
    var at = 0

    init(s: [UInt8]) { self.s = s }

    mutating func take(_ c: Character) -> Bool {
        while s[at] == 32 { at += 1 }
        guard s[at] == c.asciiValue else { return false }
        at += 1
        return true
    }

    mutating func value() -> JSON {
        if take("\"") { return .text(string()) }
        if take("{") {
            var out: [String: JSON] = [:]
            if take("}") { return .object(out) }
            repeat {
                precondition(take("\""), "bad JSON")
                let name = string()
                precondition(take(":"), "bad JSON")
                out[name] = value()
            } while take(",")
            precondition(take("}"), "bad JSON")
            return .object(out)
        }
        if take("[") {
            var out: [JSON] = []
            if take("]") { return .list(out) }
            repeat { out.append(value()) } while take(",")
            precondition(take("]"), "bad JSON")
            return .list(out)
        }
        let start = at
        while at < s.count, !",]} ".utf8.contains(s[at]) { at += 1 }
        switch String(decoding: s[start..<at], as: UTF8.self) {
        case "null": return .null
        case "true": return .bool(true)
        case "false": return .bool(false)
        case let number: return .text(number)
        }
    }

    mutating func string() -> String {
        var out: [UInt8] = []
        while true {
            let c = s[at]
            at += 1
            if c == UInt8(ascii: "\"") { return String(decoding: out, as: UTF8.self) }
            guard c == UInt8(ascii: "\\") else { out.append(c); continue }
            at += 1
            switch s[at - 1] {
            case UInt8(ascii: "u"):
                // ponytail: holdsup only writes control characters this way.
                out.append(UInt8(String(decoding: s[at..<at + 4], as: UTF8.self), radix: 16)!)
                at += 4
            case UInt8(ascii: "n"): out.append(10)
            case UInt8(ascii: "t"): out.append(9)
            case UInt8(ascii: "r"): out.append(13)
            case UInt8(ascii: "b"): out.append(8)
            case UInt8(ascii: "f"): out.append(12)
            case let other: out.append(other)
            }
        }
    }
}

func quote(_ s: String) -> String {
    var out = "\""
    for c in s.unicodeScalars {
        if c.value < 32 {
            out += "\\u00" + (c.value < 16 ? "0" : "") + String(c.value, radix: 16)
        } else {
            if c == "\"" || c == "\\" { out += "\\" }
            out.unicodeScalars.append(c)
        }
    }
    return out + "\""
}

private func list(_ xs: some Sequence<Any>, _ depth: Int) -> String { "[" + xs.map { write($0, depth + 1) }.joined(separator: ",") + "]" }

/// Any value. What JSON can't hold is written as `print` shows it.
func write(_ v: Any, _ depth: Int = 0) -> String {
    switch v {
    case is Void: return "null"
    case let b as Bool: return "\(b)"
    case let s as String: return quote(s)
    case let n as any FixedWidthInteger:
        let digits = "\(n)"
        guard let small = Int(digits), small.magnitude <= 1 << 53 else { return "\"\(digits)\"" }
        return digits
    case let x as any BinaryFloatingPoint:
        let d = Double(x)
        if d.isNaN { return "\"NaN\"" }
        if d.isInfinite { return d > 0 ? "\"Infinity\"" : "\"-Infinity\"" }
        return d == 0 && d.sign == .minus ? "\"-0\"" : "\(d)"
    default: break
    }
    let mirror = Mirror(reflecting: v)
    // An object that contains itself would never end.
    if depth > 32 { return quote("\(v)") }
    switch mirror.displayStyle {
    case .optional: return mirror.children.first.map { write($0.value, depth) } ?? "null"
    case .collection, .set, .tuple: return list(mirror.children.lazy.map(\.value), depth)
    case .dictionary:
        let pairs = mirror.children.map { Array(Mirror(reflecting: $0.value).children) }
        return "{" + pairs.map { quote("\($0[0].value)") + ":" + write($0[1].value, depth + 1) }.joined(separator: ",") + "}"
    case .struct, .class:
        if mirror.children.isEmpty { return quote("\(v)") }
        return "{" + mirror.children.map { quote($0.label ?? "") + ":" + write($0.value, depth + 1) }.joined(separator: ",") + "}"
    default: return quote("\(v)")
    }
}
