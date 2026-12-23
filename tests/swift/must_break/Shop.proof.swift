import Holdsup

enum ShopProof: Proof {
    static func contracts() {
        contract("applyDiscount") { c in
            let price = c.input("price", int(0...1_000_000))
            let off = c.input("off", int(0...1_000_000))
            c.call { applyDiscount(price: price(), off: off()) }
                .ensures("never negative") { $0 >= 0 }
                .ensures("ok: never above the price") { $0 <= price() }
        }

        contract("first") { c in
            let xs = c.input("xs", array(int(0...9), max: 4))
            c.call { first(xs()) }
        }

        contract("divide") { c in
            let a = c.input("a", int(-100...100))
            let b = c.input("b", int(-5...5))
            c.mayFail { b() == 1 }
            c.call { try divide(a(), b()) }
        }

        contract("clamp") { c in
            let x = c.input("x", number())
            // One statement for each rule: in a long chain, Swift can give up on the types.
            let call = c.call { clamp(x()) }
            call.ensures("from 0 to 1") { $0 >= 0 && $0 <= 1 }
            call.ensures("ok: from 0 to 1 for numbers") { x().isNaN || ($0 >= 0 && $0 <= 1) }
        }

        contract("negate") { c in
            let x = c.input("x", number(-1...1))
            c.call { negate(x()) }.ensures("no minus zero") { "\($0)" != "-0.0" }
        }

        contract("throughDouble") { c in
            let n = c.input("n", int(-(1 << 62)...1 << 62))
            c.call { throughDouble(n()) }
                .ensures("exact") { $0 == n() }
                .ensures("ok: exact for small numbers") { abs(n()) > 1 << 53 || $0 == n() }
        }

        contract("addOne") { c in
            let n = c.input("n", int(Int.max - 3...Int.max))
            c.call { addOne(n()) }
        }

        contract("largest") { c in
            let xs = c.input("xs", array(int(-9...9), min: 1, max: 4))
            c.call { largest(xs()) }.ensures("is in the list") { xs().contains($0) }
        }

        contract("shipping") { c in
            let order = c.input("order", record { r in
                let total = r.input("total", int(0...100))
                let country = r.input("country", oneOf("NL", "DE"))
                return { Order(total: total(), country: country()) }
            })
            c.call { shipping(order()) }.ensures("free from 50") { order().total < 50 || $0 == 0 }
        }

        contract("tip") { c in
            let given = c.input("given", optional(int(0...20)))
            c.call { tip(given()) }
                .ensures("keeps what was given") { given() == nil || $0 == given() }
                .ensures("ok: 5 if nothing was given") { given() != nil || $0 == 5 }
        }

        contract("addTotal") { c in
            let xs = c.input("xs", array(int(0...9), max: 3))
            c.call {
                var changed = xs()
                return addTotal(&changed)
            }
            .ensures("same length") { $0.count == xs().count }
            .ensures("ok: one longer") { $0.count == xs().count + 1 }
        }

        contract("countdown") { c in
            let n = c.input("n", int(0...9))
            c.call { countdown(n()) }
        }

        contract("noisy") { c in
            let n = c.input("n", int(0...9))
            c.call { noisy(n()) }.ensures("stays the same") { $0 == n() }
        }
    }
}
