# Swift

holdsup can only test Swift code on many inputs. The best answer is `TESTED`, which is **not a proof**. The names of proof files end with `.proof.swift`.

```swift
import Holdsup

enum PriceProof: Proof {
    static func contracts() {
        contract("applyDiscount") { c in
            let price = c.input("price", int(0...1_000_000))
            let off = c.input("off", int(0...100))
            c.requires("it fits") { off() <= price() }
            c.mayFail { price() == 0 } // leave out if it must never throw
            c.call { try applyDiscount(price: price(), off: off()) }
                .ensures("never negative") { result in result >= 0 }
                .ensures("never above the price") { result in result <= price() }
        }
    }
}
```

- **Ranges:** `int(0...9)` for every integer type, `number()` or `number(0...1)` for Double, `bool()`, `oneOf("a", "b")`, `array(item, max: 5)`, `tuple(a, b)`,
  `optional(item)`, and for structs `record { f in let width = f.input("width", int(0...50)); return { Box(width: width()) } }`
- An input is read with `()`, and only inside a rule, `call`, or the closure that `record` returns
- A crash, such as an overflow, always breaks a contract, also in a rule. Use real limits
- **holdsup compiles all `.swift` files of the project itself, as one module and without packages.** Don't import your own modules in a proof file,
  and don't have two files or types with one name. Folders named `Tests` and `build`, `main.swift` and `Package.swift` are left out. Code that
  needs a package can't be checked: SwiftPM has no fixed place for the modules it builds, and they fit only the same compiler
- Keep proof files out of SwiftPM's targets: in a folder of their own next to `Package.swift`, such as `Contracts/`

For the tests, add the package, and `.product(name: "HoldsupTesting", package: "Holdsup")` to the test target, and this:

```swift
import HoldsupTesting
import Testing

@Test(arguments: try checkContracts(["Contracts"])) // paths from the folder of Package.swift
func contract(rule: Rule) { #expect(rule.ok, "\(rule.message)") }
```

Run `swift test`. `checkContracts(["Contracts"], accept: ["TESTED", "UNKNOWN"])` lets `UNKNOWN` pass as well. `swiftc` and `holdsup` have to be on `PATH`, or holdsup in
`HOLDSUP_BIN`.
