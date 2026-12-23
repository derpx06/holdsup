import holdsup.*

val bank = proofs {
    contract("spend") {
        val balance by int(0, 100)
        val amount by int(0, 100)
        requires("enough money") { amount < balance }
        requires("not enough money") { amount > balance }
        call { spend(balance, amount) }.ensures("never in debt") { it >= 0 }
    }
}
