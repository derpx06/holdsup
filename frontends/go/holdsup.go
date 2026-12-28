//go:build go1.24

// Package holdsup states what a function must do. `holdsup check` proves it for every input, or finds one that breaks it.
//
// Contracts live in files named `*holdsup_test.go`, in the same package as the function. Start the file with
// `//go:build holdsup`, and `go build`, `go vet` and `go test` leave it alone:
//
//	//go:build holdsup
//
//	package price
//
//	import "github.com/derpx06/holdsup/frontends/go"
//
//	var _ = holdsup.Contract(applyDiscount, holdsup.Spec{
//		Inputs: holdsup.Inputs{
//			"price": holdsup.Int(0, 1_000_000),
//			"off":   holdsup.Int(0, 100),
//		},
//		Ensures: holdsup.Rules{
//			"never negative":        func(result, price, off int) bool { return result >= 0 },
//			"never above the price": func(result, price, off int) bool { return result <= price },
//		},
//	})
//
// The checker finds this package by itself, so go.mod doesn't have to mention it.
package holdsup

import (
	"reflect"
	"runtime"
	"time"
)

// Spec is what a function promises, and for which inputs.
type Spec struct {
	// Inputs has a range for every parameter, by the parameter's name. For a method, the receiver is one of them.
	Inputs Inputs
	// Requires is what callers promise. Each rule is a function literal that takes the inputs and returns a bool.
	// Inputs that break one of these are not checked.
	Requires Rules
	// Ensures is what the function promises, each under a name that explains it. Each rule is a function literal that
	// takes the function's results, then its inputs, and returns a bool.
	Ensures Rules
	// MayPanic is a function literal that takes the inputs, and says for which of them the function may panic.
	// Without it, any panic breaks the contract.
	MayPanic any
	// Unroll is how many times to follow each loop. The default is 16, or the length of the longest input.
	Unroll int
	// Timeout is the limit for each question to the solver. The default is 10 seconds.
	Timeout time.Duration
}

type (
	Inputs map[string]Domain
	Fields map[string]Domain
	Rules  map[string]any
)

// Domain is a range of values for one input. The checker reads it from the source text, so it holds nothing here.
type Domain interface{ domain() }

type domain struct{}

func (domain) domain() {}

// Any is every value of the parameter's type. For float64 that includes NaN and both infinities.
func Any() Domain { return domain{} }

// Int is every integer from min to max, both included. It fits every integer type that can hold them.
func Int[T ~int | ~int8 | ~int16 | ~int32 | ~int64 | ~uint | ~uint8 | ~uint16 | ~uint32 | ~uint64](min, max T) Domain {
	return domain{}
}

// Uint is like Int, for bounds that don't fit an int.
func Uint(min, max uint64) Domain { return domain{} }

// Float is every float64 from min to max, both included.
func Float(min, max float64) Domain { return domain{} }

// Whole is every float64 from min to max that is a whole number, but never -0.
func Whole(min, max int64) Domain { return domain{} }

// OneOf is one of these exact strings.
func OneOf[T ~string](values ...T) Domain { return domain{} }

// Texts is every string with a length from Min to Max. As in Go, that counts bytes: "é" has two of them. All bytes are allowed, also
// broken characters such as "\xff". `Texts{Max: 20, First: ' ', Last: '~'}` only has the characters from the first to the last one.
type Texts struct {
	Max, Min    int
	First, Last rune // ASCII. Without them, there is no limit.
}

func (Texts) domain() {}

// Slice is every slice with a length from min to max. A proof says nothing about longer ones.
func Slice(item Domain, min, max int) Domain { return domain{} }

// Array is every array whose items are all in the same range.
func Array(item Domain) Domain { return domain{} }

// Struct has a range for every field.
func Struct(fields Fields) Domain { return domain{} }

type recorded struct {
	fn   reflect.Value
	spec Spec
	file string
	line int
}

var contracts []recorded

// Contract states what fn must do. Call it at the top level of a proof file, as `var _ = holdsup.Contract(...)`.
func Contract(fn any, spec Spec) struct{} {
	_, file, line, _ := runtime.Caller(1)
	contracts = append(contracts, recorded{reflect.ValueOf(fn), spec, file, line})
	return struct{}{}
}
