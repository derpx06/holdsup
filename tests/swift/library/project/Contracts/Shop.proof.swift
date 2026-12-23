import Holdsup

enum ShopProof: Proof {
    static func contracts() {
        contract("inShop") { c in
            let price = c.input("price", int(0...1_000_000))
            let off = c.input("off", int(0...1_000_000))
            c.call { inShop(price: price(), off: off()) }
                .ensures("never negative") { $0 >= 0 }
                .ensures("never above the price") { $0 <= price() }
        }
    }
}
