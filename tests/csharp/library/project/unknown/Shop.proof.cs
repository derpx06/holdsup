using Holdsup;
using static Holdsup.Proofs;

static class UnknownProof
{
    // No input is allowed, so nothing can be tried.
    [Proof]
    static void Discounted() => Contract((int price) => price,
        inputs: new() { ["price"] = Int(0, 100) },
        requires: new() { ["small"] = (int price) => price < 50, ["large"] = (int price) => price > 50 },
        ensures: new() { ["never negative"] = (int result) => result >= 0 });
}
