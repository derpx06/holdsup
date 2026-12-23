import Holdsup

enum ShopProof: Proof {
    static func contracts() {
        numbers()
        collections()
    }

    static func numbers() {
        contract("applyDiscount") { c in
            let price = c.input("price", int(0...1_000_000))
            let off = c.input("off", int(0...1_000_000))
            c.call { applyDiscount(price: price(), off: off()) }
                .ensures("never negative") { $0 >= 0 }
                .ensures("never above the price") { $0 <= price() }
        }

        contract("half") { c in
            let x = c.input("x", number(-1000...1000))
            c.call { half(x()) }.ensures("twice is the whole") { $0 * 2 == x() || abs(x()) < 1e-300 }
        }

        contract("kind") { c in
            let x = c.input("x", number())
            c.call { kind(x()) }
                .ensures("NaN") { ($0 == "nan") == (x() != x()) }
                .ensures("infinities") { ($0 == "infinite") == (abs(x()) == .infinity) }
                .ensures("minus zero") { ($0 == "minus zero") == (x().bitPattern == 1 << 63) }
        }

        contract("following") { c in
            let n = c.input("n", int(Int.min...Int.max - 1))
            c.call { following(n()) }.ensures("exact") { $0 - 1 == n() }
        }

        contract("divide") { c in
            let a = c.input("a", int(-100...100))
            let b = c.input("b", int(-5...5))
            c.mayFail { b() == 0 }
            c.call { try divide(a(), b()) }.ensures("rounds towards zero") { $0 * b() + a() % b() == a() }
        }

        contract("spend") { c in
            let balance = c.input("balance", int(0...1000))
            let amount = c.input("amount", int(0...1000))
            c.requires("enough money") { amount() <= balance() }
            c.call { spend(balance(), amount()) }.ensures("never in debt") { $0 >= 0 }
        }

        contract("noisy") { c in
            let n = c.input("n", int(0...9))
            c.call { noisy(n()) }.ensures("still answers") { $0 == n() }
        }
    }

    static func collections() {
        contract("total") { c in
            let xs = c.input("xs", array(int(-100...100), max: 6))
            c.call { total(xs()) }.ensures("within bounds") { abs($0) <= 100 * xs().count }
        }

        contract("area") { c in
            let box = c.input("box", record { r in
                let width = r.input("width", int(0...50))
                let height = r.input("height", int(0...50))
                return { Box(width: width(), height: height()) }
            })
            c.call { area(box()) }.ensures("zero only without a side") { ($0 == 0) == (box().width == 0 || box().height == 0) }
        }

        contract("greeting") { c in
            let name = c.input("name", optional(oneOf("Ann", "Bob")))
            c.call { greeting(name()) }.ensures("names the person") { $0.hasSuffix(name() ?? "Hello") }
        }

        contract("drain") { c in
            let basket = c.input("basket", record { r in
                let items = r.input("items", array(int(0...9), max: 5))
                return { Basket(items()) }
            })
            c.call { drain(basket()) }.ensures("counts what it was given") { $0 == basket().items.count }
        }

        contract("swapped") { c in
            let pair = c.input("pair", tuple(int(0...9), bool()))
            c.call { swapped(pair()) }.ensures("swapped") { $0 == (pair().1, pair().0) }
        }

        contract("echo") { c in
            let v = c.input("v", record { r in
                let n = r.input("n", int())
                let big = r.input("big", int(UInt64.min...UInt64.max))
                let x = r.input("x", number())
                let flag = r.input("flag", bool())
                let kind = r.input("kind", oneOf(Payment.card, Payment.cash))
                let xs = r.input("xs", array(number(), max: 3))
                let pair = r.input("pair", tuple(int(), bool()))
                let note = r.input("note", optional(int(Int32.min...Int32.max)))
                return { Order(n: n(), big: big(), x: x(), flag: flag(), kind: kind(), xs: xs(), pair: pair(), note: note()) }
            })
            c.call { echo(v()) }.ensures("is the same") { $0.n == v().n && $0.big == v().big && $0.note == v().note }
        }
    }
}
