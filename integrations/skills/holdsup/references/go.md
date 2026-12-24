# Go

The names of proof files end with `holdsup_test.go`, such as `price_holdsup_test.go`. Contracts in other files are an error. They are in the same package as the function, and start with a build tag.

```go
//go:build holdsup

package price

import "holdsup"

var _ = holdsup.Contract(applyDiscount, holdsup.Spec{
	Inputs:   holdsup.Inputs{"price": holdsup.Int(0, 1_000_000), "off": holdsup.Int(0, 100)},
	Requires: holdsup.Rules{"it fits": func(price, off int) bool { return off <= price }}, // takes all inputs
	Ensures: holdsup.Rules{ // take the results, then all inputs
		"never negative":        func(result, price, off int) bool { return result >= 0 },
		"never above the price": func(result, price, off int) bool { return result <= price },
	},
	MayPanic: func(price, off int) bool { return price == 0 }, // leave out if it must never panic
})
```

- **Ranges:** `Int(min, max)`, `Uint(min, max)` for limits above the largest `int64`, `Float`, `Whole` (floats without a fraction, never -0), `OneOf("a", "b")`, `Slice(item, min, max)`, `Array(item)`,
  `Struct(holdsup.Fields{"Balance": holdsup.Int(0, 100)})`. `Any()` is every value of the type, also of a whole struct
- **Rules are Go code:** `int64` wraps around in them as in the function. With unbounded inputs, `balance - result >= -overdraft` can itself overflow.
  Give the inputs real limits, or write a helper that checks before it adds
- Rules can call functions and constants of the package, and helper functions in the proof file
- A method is named as `Account.Withdraw`, and its receiver is the first input. That also works if `Account` has it from an embedded struct
- `go test` also builds the other test files. If one declares a name such as `max`, or a method for a type of the package, functions that use it are `UNKNOWN`
- Functions that make texts work, with `fmt.Sprintf`, `strconv.Itoa`, `+`, `strings.Builder` and the usual parts of `strings`, for whole numbers, strings and booleans, and rules can use the same: `strings.HasSuffix(result, "%")`,
  `result == strconv.Itoa(n)+" items"`. Floats aren't written into texts, so work in whole cents. String inputs are `OneOf` with a few known ones. The solver needs seconds for texts, and less with a smaller range
- Functions can be values, as in `map[string]func(int) int{...}`, but the function under contract can't take or give one. Write the contract for a function that calls it
- Write ranges and rules in place. A variable with one is fine, as long as only contracts use it

For the tests, `go.mod` needs `require holdsup` (and a `replace` that says where it is, as long as it isn't published). The proof files alone don't.

```go
// contracts_test.go, without a build tag. With one, Go never runs it
package price

import (
	"testing"

	"holdsup/holdsuptest"
)

func TestContracts(t *testing.T) { holdsuptest.Check(t, "./...") }
```

Call `Check` directly in a `Test…` function, with its own `t` and without `go`. Then `go test -v` lists every rule.

`holdsup` has to be on `PATH`, or in `HOLDSUP_BIN`. The contracts are checked every time, and Go never shows an old result.
For one folder and all in it, write `./sub/...`. `./sub...` is an error, because it also means `./subway` in Go.
Build tags and `-race` are passed on. `-modfile` and `-coverpkg` have to be in `GOFLAGS`, `-overlay` is refused, and `go test` needs packages, not files. If the test was built from other code than holdsup reads, it fails.

Read the assumptions of each result: system, tags, cgo or not, and versions of other modules. If a release is built in another way, such as with `CGO_ENABLED=0`, run `holdsup check` with that too.
