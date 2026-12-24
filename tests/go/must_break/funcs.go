package must

// Functions as values, where one of them is wrong.

func one(x int) int { return x + 1 }

func oneOf(x int) int {
	f := one
	if hit(x) == 1 {
		f = func(y int) int { return y - 1 }
	}
	return f(5)
}

func nobody(x int) int {
	var f func(int) int
	if hit(x) == 0 {
		f = one
	}
	return f(1)
}

var steps = map[string]func(int) int{"up": one, "same": func(x int) int { return x }}

func missing(name string, x int) int { return steps[name](x) }

func count(xs []int, is func(int) bool) (n int) {
	for _, x := range xs {
		if is(x) {
			n++
		}
	}
	return
}

func above(xs []int, least int) int { return count(xs, func(x int) bool { return x > least }) }

func later(n int) func() int { return func() int { return n * n } }

func both(x int) int {
	f, g := later(x), later(x+1)
	if hit(x) == 1 {
		f, g = g, f
	}
	return f() - g()
}

func inTurn(x int) int {
	for _, f := range [...]func(int) int{one, func(y int) int { return y * 2 }, one} {
		x = f(x)
	}
	return x
}
