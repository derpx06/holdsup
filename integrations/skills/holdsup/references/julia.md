# Julia

holdsup can only test Julia code on many inputs. The best answer is `TESTED`, which is **not a proof**. The names of proof files end with `_proof.jl`.

```julia
using Holdsup
include("price.jl") # or `using Shop`

contract(apply_discount;
    inputs = (price = int(0, 1_000_000), off = int(0, 100)), # a range for every argument, in order
    requires = ["it fits" => i -> i.off <= i.price],
    ensures = [ # rules take the result, or the result and the inputs
        "never negative" => result -> result >= 0,
        "never above the price" => (result, i) -> result <= i.price,
    ],
    may_fail = i -> i.price == 0) # leave out if it must never throw
```

- **Ranges:** `int(min, max)` of the type of the ends, or `int(UInt8)` for all of a type, `number()` or `number(min, max)` for Float64, `bool()`, `one_of("a", "b")`,
  `list(item, max = 5)`, `tuple_of(a, b)`, `record(Box, width = int(0, 50))` or `record(width = int(0, 50))`, `optional(item)`
- `Int` wraps around in rules as in the function. Use real limits
- With a single input, mind the comma: `inputs = (price = int(0, 100),)`

For the tests, add `Holdsup` and `Test` to the test dependencies, and this:

```julia
# test/runtests.jl
using Holdsup, Test

@testset verbose = true "contracts" begin # without it, the tests would stop at the first rule that fails
    @testset "$(rule.id)" for rule in check_contracts(["test"])
        @test Holdsup.verify(rule)
    end
end
```

Paths start at the package's folder. Run `Pkg.test()`. `check_contracts(["test"]; accept = ["TESTED", "UNKNOWN"])` lets `UNKNOWN` pass as well.
`holdsup` has to be on `PATH`, or in `HOLDSUP_BIN`.
