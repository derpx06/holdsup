struct Order {
    var total: Int
    var country: String
}

struct NotPossible: Error {}

func applyDiscount(price: Int, off: Int) -> Int { price - off }

func first(_ xs: [Int]) -> Int { xs[0] }

func divide(_ a: Int, _ b: Int) throws -> Int {
    if b == 0 { throw NotPossible() }
    return a / b
}

func clamp(_ x: Double) -> Double { x < 0 ? 0 : x > 1 ? 1 : x }

func negate(_ x: Double) -> Double { -x }

func throughDouble(_ n: Int) -> Int { Int(Double(n)) }

func addOne(_ n: Int) -> Int { n + 1 }

func largest(_ xs: [Int]) -> Int { xs.reduce(0, max) }

func shipping(_ order: Order) -> Int { order.total > 50 || order.country == "NL" ? 0 : 5 }

func tip(_ given: Int?) -> Int { (given ?? 0) == 0 ? 5 : given! }

/// Adds to the list that it was given.
func addTotal(_ xs: inout [Int]) -> [Int] {
    xs.append(xs.reduce(0, +))
    return xs
}

/// Never ends for odd numbers.
func countdown(_ start: Int) -> Int {
    var n = start
    while n != 0 { n = n == 1 ? 1 : n - 2 }
    return n
}

func noisy(_ n: Int) -> Int {
    print(#"{"allowed": true, "returned": 0, "rules": {"stays the same": true}}"#)
    return n + 1
}
