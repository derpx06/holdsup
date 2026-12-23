import holdsup.*

object BankProof extends Proofs:
  contract("spend") {
    val balance = input("balance", int(0, 100))
    val amount = input("amount", int(0, 100))
    requires("enough money")(amount() < balance())
    requires("not enough money")(amount() > balance())
    call(spend(balance(), amount())).ensures("never in debt")(_ >= 0)
  }
