struct Box {
    var width: Int
    var height: Int
}

enum Payment { case card, cash }

final class Order {
    let n: Int, big: UInt64, x: Double, flag: Bool, kind: Payment, xs: [Double], pair: (Int, Bool), note: Int32?

    init(n: Int, big: UInt64, x: Double, flag: Bool, kind: Payment, xs: [Double], pair: (Int, Bool), note: Int32?) {
        (self.n, self.big, self.x, self.flag, self.kind, self.xs, self.pair, self.note) = (n, big, x, flag, kind, xs, pair, note)
    }
}

final class Basket {
    var items: [Int]
    init(_ items: [Int]) { self.items = items }
}

struct NotPossible: Error {}

func applyDiscount(price: Int, off: Int) -> Int { max(0, price - off) }

func half(_ x: Double) -> Double { x / 2 }

func kind(_ x: Double) -> String {
    if x.isNaN { return "nan" }
    if x.isInfinite { return "infinite" }
    return x == 0 && x.sign == .minus ? "minus zero" : "finite"
}

func following(_ n: Int) -> Int { n + 1 }

func total(_ xs: [Int]) -> Int { xs.reduce(0, +) }

func area(_ box: Box) -> Int { box.width * box.height }

func greeting(_ name: String?) -> String { name.map { "Hello, \($0)" } ?? "Hello" }

/// Empties the basket that it was given.
func drain(_ basket: Basket) -> Int {
    defer { basket.items = [] }
    return basket.items.count
}

func noisy(_ n: Int) -> Int {
    print("to standard output")
    print("{}")
    return readLine() == nil ? n : -1
}

func divide(_ a: Int, _ b: Int) throws -> Int {
    if b == 0 { throw NotPossible() }
    return a / b
}

func swapped(_ pair: (Int, Bool)) -> (Bool, Int) { (pair.1, pair.0) }

func spend(_ balance: Int, _ amount: Int) -> Int { balance - amount }

func echo(_ v: Order) -> Order { v }
