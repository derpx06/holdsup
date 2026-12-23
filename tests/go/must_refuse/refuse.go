package must

import (
	"errors"
	"fmt"
	"math"
	"slices"
	"strconv"
	"strings"
)

func channel(x int) int {
	c := make(chan int, 1)
	c <- x
	return <-c
}

func goroutine(x int) int {
	go func() {}()
	return x
}

func deferred(x int) (result int) {
	defer func() { result++ }()
	return x
}

func recovered(x int) (result int) {
	defer func() { recover() }()
	return 1 / x
}

func pointer(x int) int {
	p := &x
	*p = 5
	return x
}

type Counter struct{ n int }

func (c *Counter) up() { c.n++ }

func pointerMethod(x int) int {
	c := Counter{x}
	c.up()
	return c.n
}

func closure(x int) int {
	add := func(y int) int { return x + y }
	return add(1)
}

type Shape interface{ area() int }
type Square struct{ side int }

func (s Square) area() int { return s.side * s.side }

func throughInterface(x int) int {
	var s Shape = Square{x}
	return s.area()
}

func asAny(x int) int {
	var a any = x
	return a.(int)
}

func single(x int) float32 { return float32(x) }

func singleInside(x float64) float64 { return float64(float32(x)) }

func complexNumber(x float64) float64 { return real(complex(x, 1)) }

var limit = 10

func packageVariable(x int) int { return min(x, limit) }

func writesPackageVariable(x int) int {
	limit = x
	return x
}

func falls(x int) int {
	n := 0
	switch x {
	case 1:
		n++
		fallthrough
	case 2:
		n++
	}
	return n
}

func labelled(x int) int {
outer:
	for i := range 3 {
		for j := range 3 {
			if i*j == x {
				break outer
			}
		}
	}
	return x
}

func jumps(x int) int {
	if x > 0 {
		goto end
	}
	x = 1
end:
	return x
}

func room(xs []int) int { return cap(xs) }

func isNil(xs []int) bool { return xs == nil }

// Go allows this if the capacity is large enough.
func pastTheEnd(xs []int) int { return len(xs[:3]) }

func appendsToInput(xs []int) int { return len(append(xs, 1)) }

func writesInput(xs []int) int {
	xs[0] = 5
	return xs[0]
}

// Both names are the same list.
func aliased() int {
	a := make([]int, 2)
	b := a
	b[0] = 5
	return a[0]
}

func aliasedWindow() int {
	a := make([]int, 3)
	b := a[1:]
	a[1] = 5
	return b[0]
}

type Holder struct{ items []int }

func aliasedInStruct() int {
	a := make([]int, 2)
	h := Holder{a}
	a[0] = 5
	return h.items[0]
}

func setFirst(xs []int) { xs[0] = 5 }

func changedByCallee() int {
	a := make([]int, 2)
	setFirst(a)
	return a[0]
}

func appendWhileLooping() int {
	xs := []int{1, 2}
	n := 0
	for range xs {
		xs = append(xs, 1)
		n++
	}
	return n
}

// The result is different on arm64 and amd64.
func overflowingFloat(x float64) int32 { return int32(x) }

func power(x float64) float64 { return math.Pow(x, 2) }

func sine(x float64) float64 { return math.Sin(x) }

func fused(x float64) float64 { return math.FMA(x, x, 1) }

func joined(x int) bool { return "a"+strconv.Itoa(x) != "" }

func library(x int) bool { return strings.Contains("abc", "b") && slices.Contains([]int{1, x}, x) }

var ErrA = errors.New("a")

func whichError(x int) error { return ErrA }

func comparesErrors(x int) bool { return whichError(x) == ErrA }

func unwraps(x int) bool { return errors.Is(fmt.Errorf("b: %w", ErrA), ErrA) }

func address(x int) int { return int(uintptr(x)) }

func functionValue(x int) int {
	f := closure
	return f(x)
}

func sequence(yield func(int) bool) { yield(1) }

func overFunction(x int) int {
	n := x
	for range sequence {
		n++
	}
	return n
}

func typeSwitch(x int) int {
	switch any(x).(type) {
	case int:
		return 1
	}
	return 0
}

type Node struct {
	value int
	next  []Node
}

func recursiveType(x int) int { return Node{value: x}.value }

func printed(x int) int {
	fmt.Println(x)
	return x
}

func boom(x int) int {
	if x == 0 {
		panic("zero")
	}
	return x
}

func loops(x int) int {
	for x > 1000 {
	}
	return x
}

// Go doesn't say which side comes first.
func whichFirst(xs []int, x int) int { return xs[x] + loops(x) }

func addressOfItem(x int) int {
	xs := [2]int{1, 2}
	p := &xs[0]
	*p = x
	return xs[0]
}

func sliceOfArray(x int) int {
	xs := [2]int{1, 2}
	ys := xs[:]
	ys[0] = x
	return xs[0]
}

func recursive(n int) int {
	if n <= 0 {
		return 0
	}
	return recursive(n-1) + 0
}

func selects(x int) int {
	select {
	default:
		return x
	}
}

func hugeRoom(n int) int { return len(make([]int, 0, n)) }

func bytesOf(on bool) int { return len([]byte("abc")) }

func overString(x int) int {
	for range "abc" {
		x++
	}
	return x
}

func cleared(x int) int {
	xs := []int{x}
	clear(xs)
	return xs[0]
}

// This `continue` is for the loop, and the `break` for the switch.
func bothWays(n int) int {
	sum := 0
	for i := range 4 {
		switch {
		case i < 2:
			if i == n {
				continue
			}
			if n > 5 {
				break
			}
			sum++
		}
		sum += 10
	}
	return sum
}
