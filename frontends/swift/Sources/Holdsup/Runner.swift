// Runs the real functions for holdsup. One JSON object per line each way; see protocol/PROTOCOL.md.
//
// The protocol goes through the files that HOLDSUP_REQUESTS and HOLDSUP_REPLIES name. Standard output is for what the code prints.

#if canImport(Darwin)
import Darwin
#elseif canImport(Musl)
import Musl
#elseif os(Windows)
import CRT
#else
import Glibc
#endif

public func run(root: String, _ proofs: [any Proof.Type]) {
    let input = named("HOLDSUP_REQUESTS", "rb"), output = named("HOLDSUP_REPLIES", "wb")
    for p in proofs { p.contracts() }
    var contracts: [(id: String, path: String, contract: Contract)] = []
    for c in declared {
        #if os(Windows)
        let file = String(c.file.map { $0 == "\\" ? "/" : $0 })
        #else
        let file = c.file
        #endif
        let path = file.hasPrefix(root + "/") ? String(file.dropFirst(root.count + 1)) : file
        let base = "\(path)#\(c.name)"
        let ids = [base] + (2...declared.count + 1).map { "\(base).\($0)" }
        contracts.append((ids.first { id in !contracts.contains { $0.id == id } }!, path, c))
    }
    while let line = readLine(input) {
        let request = JSON(line)
        let reply: String
        switch request["op"].text {
        case "describe":
            let all = contracts.map { describe($0.id, $0.path, $0.contract) }
            reply = "{\"protocol\":1,\"language\":\"swift\",\"contracts\":[\(all.joined(separator: ","))]}"
        case "call":
            let id = request["contract"].text
            reply = contracts.first { $0.id == id }.map { call($0.contract, request["inputs"]) } ?? "{\"error\":\(quote("no contract \(id)"))}"
        case let op: reply = "{\"error\":\(quote("unknown request \(op)"))}"
        }
        fputs(reply + "\n", output)
        fflush(output)
    }
}

private func named(_ variable: String, _ mode: String) -> UnsafeMutablePointer<FILE> {
    fopen(getenv(variable)!, mode)!
}

private func readLine(_ file: UnsafeMutablePointer<FILE>) -> String? {
    var bytes: [UInt8] = []
    while bytes.last != 10, case let c = getc(file), c != EOF { bytes.append(UInt8(truncatingIfNeeded: c)) }
    return bytes.isEmpty ? nil : String(decoding: bytes, as: UTF8.self)
}

private func describe(_ id: String, _ path: String, _ c: Contract) -> String {
    var code = ""
    if let file = fopen(c.file, "r") {
        defer { fclose(file) }
        var n = 0
        while let line = readLine(file) {
            n += 1
            if n >= c.line { code += line }
        }
    }
    func rules(_ names: [String]) -> String {
        "[" + names.map { "{\"name\":\(quote($0)),\"text\":\(quote(text(code, quote($0)) ?? $0))}" }.joined(separator: ",") + "]"
    }
    let mayFail = c.failure == nil ? "null" : quote(text(code, "mayFail") ?? "mayFail")
    return "{\"id\":\(quote(id)),\"label\":\(quote(c.name)),\"file\":\(quote(path)),\"line\":\(c.line),\"inputs\":\(c.vir),"
        + "\"requires\":\(rules(c.requirements.map(\.name))),\"ensures\":\(rules(c.promises.map(\.name))),\"may_fail\":\(mayFail)}"
}

/// The source of a rule, to show to people: what is between the braces after its name.
private func text(_ code: String, _ name: String) -> String? {
    var rest = Substring(code)
    while !rest.isEmpty, !rest.hasPrefix(name) { rest = rest.dropFirst() }
    guard let open = rest.firstIndex(of: "{") else { return nil }
    rest = rest[rest.index(after: open)...]
    var depth = 1
    let end = rest.firstIndex { c in
        depth += c == "{" ? 1 : c == "}" ? -1 : 0
        return depth == 0
    }
    return end.map { rest[..<$0].split(whereSeparator: \.isWhitespace).joined(separator: " ") }
}

private func call(_ c: Contract, _ json: JSON) -> String {
    // Fresh values each time, so that code which changes its inputs can't affect the rules.
    func holds(_ rule: () throws -> Bool) -> Bool {
        c.fill(json)
        return (try? rule()) ?? false
    }
    guard c.requirements.allSatisfy({ holds($0.rule) }) else { return "{\"allowed\":false}" }
    c.fill(json)
    let result: Any
    do {
        result = try c.function!()
    } catch {
        return "{\"allowed\":true,\"threw\":\(quote("\(type(of: error)): \(error)")),\"may_fail\":\(c.failure.map { holds($0) } ?? false)}"
    }
    let returned = write(result)
    let rules = c.promises.map { p in "\(quote(p.name)):\(holds { try p.rule(result) })" }
    return "{\"allowed\":true,\"returned\":\(returned),\"rules\":{\(rules.joined(separator: ","))}}"
}
