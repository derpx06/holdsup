package must

import (
	"slices"
	"strconv"
	"strings"
)

// Functions in variables, tables and parameters.

func double(x int) int { return 2 * x }
func halved(x int) int { return x / 2 }

func chosen(kind string, x int) int {
	f := double
	if kind == "half" {
		f = halved
	}
	return f(x)
}

func fromSwitch(level, cents int) int {
	var rate func(int) int
	switch level {
	case 0:
		rate = func(c int) int { return 0 }
	case 1:
		rate = func(c int) int { return c / 10 }
	default:
		rate = func(c int) int { return c / level }
	}
	return cents - rate(cents)
}

var operators = map[string]func(a, b int) int{
	"+":   func(a, b int) int { return a + b },
	"-":   func(a, b int) int { return a - b },
	"max": larger,
}

func larger(a, b int) int { return max(a, b) }

func calculate(sign string, a, b int) (int, bool) {
	f, ok := operators[sign]
	if !ok {
		return 0, false
	}
	return f(a, b), true
}

type rule struct {
	name  string
	fails func(age int) bool
}

var rules = []rule{
	{"too young", func(age int) bool { return age < 18 }},
	{"too old", func(age int) bool { return age > 120 }},
}

func problem(age int) string {
	for _, r := range rules {
		if r.fails(age) {
			return r.name
		}
	}
	return ""
}

func mapped[T, U any](xs []T, f func(T) U) []U {
	out := make([]U, 0, len(xs))
	for _, x := range xs {
		out = append(out, f(x))
	}
	return out
}

func kept(xs []int, keep func(int) bool) []int {
	var out []int
	for _, x := range xs {
		if keep(x) {
			out = append(out, x)
		}
	}
	return out
}

func atLeast(xs []int, least int) []int {
	return kept(xs, func(x int) bool { return x >= least })
}

func labels(xs []int) string {
	return strings.Join(mapped(xs, label), "/")
}

func label(x int) string { return strconv.Itoa(x) }

func position(xs []int, least int) int {
	return slices.IndexFunc(xs, func(x int) bool { return x >= least })
}

func steps(x int) int {
	for _, f := range []func(int) int{double, halved, double} {
		x = f(x)
	}
	return x
}

func adder(n int) func(int) int { return func(x int) int { return x + n } }

func added(n, x int) int { return adder(n)(x) }

func orElse(f func(int) int, x int) int {
	if f == nil {
		return x
	}
	return f(x)
}

func optional(x int) int { return orElse(nil, x) + orElse(double, x) }

func total(xs ...int) int {
	n := 0
	for _, x := range xs {
		n += x
	}
	return n
}

func variadic(x int) int {
	f := total
	if x > 5 {
		f = func(xs ...int) int { return len(xs) }
	}
	return f(x, x, x)
}

func functionValue(x int) int {
	f := closure
	return f(x)
}

func keptOther(x int) int {
	f := func(y int) int { return y + 1 }
	if x > 3 {
		f = func(y int) int { return y + 2 }
	}
	return f(x)
}

func keptPassed(x int) int {
	f := func(y int) int { return y + 1 }
	return func(g func(int) int) int { return g(x) }(f)
}

func libAny(x int) bool { return slices.ContainsFunc([]int{x}, func(y int) bool { return y == x }) }
