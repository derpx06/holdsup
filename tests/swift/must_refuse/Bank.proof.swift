import Holdsup

enum BankProof: Proof {
    static func contracts() {
        contract("spend") { c in
            let balance = c.input("balance", int(0...100))
            let amount = c.input("amount", int(0...100))
            c.requires("enough money") { amount() < balance() }
            c.requires("not enough money") { amount() > balance() }
            c.call { spend(balance(), amount()) }.ensures("never in debt") { $0 >= 0 }
        }
    }
}
