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

private struct Report: Decodable {
    struct Problem: Decodable { let file: String, line: Int, message: String }
    let schema: Int, errors: [Problem], results: [Rule]
}

/// Checks the proof files in these files and folders, or in the whole package. With Swift Testing, each rule becomes a test of its own:
///
///     @Test(arguments: try checkContracts(["Contracts"]))
///     func contract(rule: Rule) { #expect(rule.ok, "\(rule.message)") }
///
/// With XCTest: `for rule in try checkContracts(["Contracts"]) { XCTAssert(rule.ok, rule.message) }`.
///
/// A test that passes is no proof. holdsup can only run Swift code on many inputs, which it calls TESTED. `accept` says which verdicts
/// besides PROVEN pass: BOUNDED, TESTED or UNKNOWN.
///
/// It needs `swiftc` and holdsup's engine, on PATH or where the environment variable HOLDSUP_BIN says. Paths start at the folder of
/// Package.swift. `swift test` remembers no results.
public func checkContracts(_ paths: [String] = [], accept: [String] = ["TESTED"], file: String = #filePath) throws -> [Rule] {
    let environment = ProcessInfo.processInfo.environment
    let files = FileManager.default
    var bin = environment["HOLDSUP_BIN"] ?? ""
    if bin.isEmpty {
        #if os(Windows)
        let (separator, name) = (Character(";"), "holdsup.exe")
        let path = environment.first { $0.key.uppercased() == "PATH" }?.value ?? ""
        #else
        let (separator, name) = (Character(":"), "holdsup")
        let path = environment["PATH"] ?? ""
        #endif
        bin = path.split(separator: separator).map { "\($0)/\(name)" }.first { files.isExecutableFile(atPath: $0) } ?? name
    }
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
        throw ContractError(description: "holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.\n\(error)")
    }
    let json = output.fileHandleForReading.readDataToEndOfFile()
    engine.waitUntilExit()

    struct Version: Decodable { let schema: Int }
    guard let version = try? JSONDecoder().decode(Version.self, from: json) else {
        let reason = String(decoding: try Data(contentsOf: said), as: UTF8.self)
        throw ContractError(description: "holdsup stopped without a result: \(reason)")
    }
    guard version.schema == 1, let report = try? JSONDecoder().decode(Report.self, from: json) else {
        throw ContractError(description: "this version of holdsup prints results that this package can't read")
    }
    if !report.errors.isEmpty {
        throw ContractError(description: report.errors.map { "\($0.file):\($0.line): \($0.message)" }.joined(separator: "\n"))
    }
    if report.results.isEmpty { throw ContractError(description: "holdsup found no contracts") }
    return report.results
}
