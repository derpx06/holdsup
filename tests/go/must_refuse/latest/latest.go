package latest

import (
	"errors"
	"slices"
	"strings"
)

// What came with Go 1.21 to 1.27 and isn't supported. Each has to say so.

func same[T any](x T) T { return x }

// Go 1.27: the type arguments of `same` come from the place where it is assigned.
func assigned(x int) int {
	f := [1]func(int) int{same}
	return f[0](x)
}

func passed(x int) int {
	var f func(int) int
	f = same
	return f(x)
}

type Box struct{ v int }

func (b Box) As[T any](t T) T { return t }

func method(x int) int {
	f := Box{x}.As[int]
	return f(x)
}

// Go 1.26: `new` with a value.
func pointer(x int) int { return *new(x + 1) }

type failure struct{ code int }

func (f failure) Error() string { return "failed" }

func which(x int) bool {
	_, ok := errors.AsType[failure](errors.New("no"))
	return ok
}

// Go 1.23: loops over functions.
func iterated(x int) int {
	n := 0
	for _, v := range slices.Backward([]int{x, 1}) {
		n = v
	}
	return n
}

func counted(x int) int {
	n := 0
	for v := range func(yield func(int) bool) { yield(x) } {
		n = v
	}
	return n
}

// Go 1.21.
func cleared(x int) int {
	xs := []int{x}
	clear(xs)
	return xs[0]
}

func last(x int) bool {
	_, _, ok := strings.CutLast("a-b", "-")
	return ok
}

// Go 1.26: a type parameter that names itself.
type Adder[A Adder[A]] interface{ Add(A) A }
type Num int

func (n Num) Add(m Num) Num { return n + m }

func double[A Adder[A]](a A) A { return a.Add(a) }

func doubled(n int8) Num { return double(Num(n)) }
