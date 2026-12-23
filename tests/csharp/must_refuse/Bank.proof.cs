using Holdsup;
using static Holdsup.Proofs;

static class BankProof
{
    [Proof]
    static void Spend() => Contract(Bank.Spend,
        inputs: new() { ["balance"] = Int(0, 100), ["amount"] = Int(0, 100) },
        requires: new()
        {
            ["enough money"] = (int balance, int amount) => amount < balance,
            ["not enough money"] = (int balance, int amount) => amount > balance,
        },
        ensures: new() { ["never in debt"] = (int result) => result >= 0 });
}
