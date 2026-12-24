// Runs contracts as tests. Apart from the Holdsup module, which the runner needs without Foundation.

import Foundation

/// One rule of a contract, already checked.
public struct Rule: Decodable, Sendable, CustomStringConvertible {
    public let id: String, ok: Bool, message: String
    public var description: String { id }
}

public struct ContractError: Error, CustomStringConvertible {
    public let description: String
}

/// Also printed, because nobody may read the exception of a task.
private func failure(_ message: String) -> ContractError {
    FileHandle.standardError.write(Data("\(message)\n".utf8))
    return ContractError(description: message)
}

private struct Report: Decodable {
    struct Problem: Decodable { let file: String, line: Int, message: String }
    let schema: Int, errors: [Problem], results: [Rule], left_out: Int?
}

/// Checks the proof files in these files and folders, or in the whole package. It throws an error that says what is wrong with every rule
/// that doesn't pass. So a test only has to call it, with Swift Testing or in a method of an XCTestCase:
///
///     @Test func contracts() throws { try checkContracts(["Contracts"]) }
///
/// It returns the rules, for a test of its own for each:
///
///     @Test(arguments: try checkContracts(["Contracts"]))
///     func contract(rule: Rule) { #expect(rule.ok, "\(rule.message)") }
///
/// A test that passes is no proof. holdsup can only run Swift code on many inputs, which it calls TESTED. `accept` says which verdicts
/// besides PROVEN pass: BOUNDED, TESTED or UNKNOWN.
///
/// It needs `swiftc` and holdsup's engine, on PATH or where the environment variable HOLDSUP_BIN says. Paths start at the folder of
/// Package.swift. `swift test` remembers no results.
@discardableResult
public func checkContracts(_ paths: [String] = [], accept: [String] = ["TESTED"], file: String = #filePath) throws -> [Rule] {
    let environment = ProcessInfo.processInfo.environment
    let files = FileManager.default
    let set = environment["HOLDSUP_BIN"] ?? ""
    #if os(Windows)
    let bin = try windowsEngine(set, environment.first { $0.key.uppercased() == "PATH" }?.value ?? "")
    #else
    let found = (environment["PATH"] ?? "").split(separator: ":").map { "\($0)/holdsup" }.first { files.isExecutableFile(atPath: $0) }
    let bin = set.isEmpty ? found ?? "holdsup" : set
    #endif
    let engine = Process()
    engine.executableURL = URL(fileURLWithPath: bin)
    engine.arguments = ["check", "--json", "--language", "swift"] + accept.flatMap { ["--accept", $0] }
        + paths.map { $0.hasPrefix("-") ? "./\($0)" : $0 }
    var folder = URL(fileURLWithPath: file).deletingLastPathComponent()
    // The folder above `/` or `C:\` is no shorter.
    while !files.fileExists(atPath: folder.appendingPathComponent("Package.swift").path), folder.deletingLastPathComponent().path.count < folder.path.count {
        folder.deleteLastPathComponent()
    }
    if files.fileExists(atPath: folder.appendingPathComponent("Package.swift").path) { engine.currentDirectoryURL = folder }

    // Standard error goes to a file, so that reading one can't wait for the other.
    let said = files.temporaryDirectory.appendingPathComponent("holdsup-\(UUID().uuidString)")
    defer { try? files.removeItem(at: said) }
    try Data().write(to: said)
    let output = Pipe()
    engine.standardInput = FileHandle.nullDevice
    engine.standardOutput = output
    engine.standardError = try FileHandle(forWritingTo: said)
    do {
        try engine.run()
    } catch {
        throw failure("holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.\n\(error)")
    }
    let json = output.fileHandleForReading.readDataToEndOfFile()
    engine.waitUntilExit()

    struct Version: Decodable { let schema: Int }
    guard let version = try? JSONDecoder().decode(Version.self, from: json) else {
        let reason = String(decoding: try Data(contentsOf: said), as: UTF8.self)
        throw failure("holdsup stopped without a result: \(reason)")
    }
    guard version.schema == 1, let report = try? JSONDecoder().decode(Report.self, from: json) else {
        throw failure("this version of holdsup prints results that this package can't read")
    }
    if !report.errors.isEmpty {
        throw failure(report.errors.map { "\($0.file):\($0.line): \($0.message)" }.joined(separator: "\n"))
    }
    if let left = report.left_out, left != 0 {
        throw failure("holdsup left out \(left) proof files, so this would pass without them")
    }
    if report.results.isEmpty { throw failure("holdsup found no contracts") }
    // What holdsup says about files that it didn't check.
    FileHandle.standardError.write(try Data(contentsOf: said))
    // Here and not when somebody looks at the result, because nobody has to.
    let wrong = report.results.filter { !$0.ok }
    if !wrong.isEmpty { throw failure(wrong.map { "\($0.id): \($0.message)" }.joined(separator: "\n")) }
    return report.results
}

/// The full path of the engine on Windows. A script would be run by cmd.exe, which also runs what comes after an `&` in a path.
func windowsEngine(_ set: String, _ path: String) throws -> String {
    var bare = set.lowercased()[...]
    while bare.last == "." || bare.last == " " { bare.removeLast() }
    if bare.hasSuffix(".cmd") || bare.hasSuffix(".bat") { throw failure("HOLDSUP_BIN has to be holdsup.exe itself, not a script") }
    let name = set.isEmpty ? "holdsup" : set
    let folders = name.contains { "/\\:".contains($0) } ? [""] : path.split(separator: ";").map { "\($0)/" }
    let files = folders.flatMap { ["\($0)\(name)", "\($0)\(name).exe"] }
    guard let file = files.first(where: { $0.lowercased().hasSuffix(".exe") && FileManager.default.fileExists(atPath: $0) }) else {
        throw failure("holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.")
    }
    return file
}
