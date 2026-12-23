import Foundation
import HoldsupTesting
import Testing

let environment = ProcessInfo.processInfo.environment
let accept = environment["ACCEPT"].map { $0.split(separator: " ").map(String.init) } ?? ["TESTED"]

@Test(arguments: try checkContracts([environment["PROOFS"]!], accept: accept))
func contract(rule: Rule) { #expect(rule.ok, "\(rule.message)") }
