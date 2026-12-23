import Holdsup

// No input is allowed, so nothing can be tried.
enum UnknownProof: Proof {
    static func contracts() {
        contract("discounted") { c in
            let price = c.input("price", int(0...100))
            c.requires("small") { price() < 50 }
            c.requires("large") { price() > 50 }
            c.call { price() }.ensures("never negative") { $0 >= 0 }
        }
    }
}
