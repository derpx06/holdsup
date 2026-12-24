package must

import (
	"math"
	"slices"
	"strings"
)

// Functions as values that holdsup can't follow. All of the rules are true in Go.

func changesLater(x int) int {
	n := 1
	add := func(y int) int { return y + n }
	n = x
	return use(add, 1)
}

func use(f func(int) int, x int) int { return f(x) }

func changesInLoop(x int) (sum int) {
	var all []func() int
	for i := 0; i < 3; i++ {
		all = append(all, func() int { return i })
	}
	for _, f := range all {
		sum += f()
	}
	return sum + x
}

func listInside(x int) int {
	xs := []int{1}
	first := []func() int{func() int { return xs[0] }}
	xs[0] = x
	return first[0]()
}

func keeps(xs []int) func() int { return func() int { return xs[0] } }

func keptList(x int) int {
	xs := []int{1}
	first := keeps(xs)
	xs[0] = x
	return first()
}

func counter(x int) int {
	n := 0
	next := []func() int{func() int { n++; return n }}
	next[0]()
	return next[0]() + x
}

func composed(x int) int {
	both := func(f, g func(int) int) func(int) int {
		return func(x int) int { return g(f(x)) }
	}
	return both(func(x int) int { return x + 1 }, func(x int) int { return 2 * x })(x)
}

type purse struct{ cents int }

func (p purse) left(price int) int { return p.cents - price }

func ofMethod(x int) int { return use(purse{x}.left, 1) }

func ofLibrary(x int) float64 {
	f := math.Sqrt
	if x > 60 {
		f = math.Abs
	}
	return f(4)
}

func callsItself(x int) int {
	var down func(int) int
	down = func(y int) int {
		if y <= 0 {
			return 0
		}
		return down(y - 1)
	}
	return use(down, x)
}

func overYield(x int) (n int) {
	for y := range func(yield func(int) bool) { yield(x) } {
		n += y
	}
	return
}

var hooks = map[string]func(int) int{"a": func(x int) int { return x }}

func init() { hooks["a"] = func(x int) int { return x + 1 } }

func changedTable(x int) int { return hooks["a"](x) }

func sharesResult(x int) int {
	xs := []int{1}
	same := []func([]int) []int{func(ys []int) []int { return ys }}
	ys := same[0](xs)
	xs[0] = x
	return ys[0]
}

func outOfLiteral(x int) int {
	n := 1
	make := func() func() int { return func() int { return n } }
	f := make()
	n = x
	return f()
}

func sorted(x int) int {
	xs := []int{3, x, 1}
	slices.SortFunc(xs, func(a, b int) int { return a - b })
	return xs[0]
}

type coin struct {
	cents int
	sides [2]int
}

func changedField(x int) int {
	c := coin{cents: 1}
	value := []func() int{func() int { return c.cents }}
	if x == 7 {
		c.cents = 2
	}
	return value[0]()
}

func changedItem(x int) int {
	c := coin{}
	first := []func() int{func() int { return c.sides[0] }}
	c.sides[0]++
	return first[0]() + x
}

func copiedInto(x int) int {
	c := coin{}
	first := []func() int{func() int { return c.sides[0] }}
	copy(c.sides[:], []int{x})
	return first[0]()
}

func valueAndFunc(x int) (n int, f func() int) {
	f = func() int { return n }
	return x, f
}

func changedResult(x int) int {
	_, f := valueAndFunc(x)
	return f()
}

func writtenLater(x int) string {
	var b strings.Builder
	so := []func() string{func() string { return b.String() }}
	b.WriteByte('a')
	return so[0]()
}
