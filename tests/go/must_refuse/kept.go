package must

// Functions in variables that do more than work something out, or are used in another way.

func keptChanges(x int) int {
	n := 0
	add := func() { n += x }
	add()
	return n
}

func keptItem(x int) int {
	xs := []int{1}
	set := func() { xs[0] = x }
	set()
	return xs[0]
}

func keptGrows(x int) int {
	xs := []int{1}
	push := func(v int) int { xs = append(xs, v); return len(xs) }
	push(x)
	return len(xs)
}

func keptShares(x int) int {
	xs := []int{1}
	same := func() []int { return xs }
	ys := same()
	xs[0] = x
	return ys[0]
}

func keptOther(x int) int {
	f := func(y int) int { return y + 1 }
	if x > 3 {
		f = func(y int) int { return y + 2 }
	}
	return f(x)
}

func keptCalls(x int) int {
	var down func(int) int
	down = func(y int) int {
		if y <= 0 {
			return 0
		}
		return down(y - 1)
	}
	return down(x)
}

func keptPassed(x int) int {
	f := func(y int) int { return y + 1 }
	return func(g func(int) int) int { return g(x) }(f)
}

func keptAddress(x int) int {
	f := func(y int) int { return y + 1 }
	p := &f
	*p = func(y int) int { return y }
	return f(x)
}

func keptGiven(x int) int {
	xs := []int{1}
	same := func(ys []int) []int { return ys }
	zs := same(xs)
	xs[0] = x
	return zs[0]
}

func keptInStruct(x int) int {
	type pair struct{ xs []int }
	xs := []int{1}
	wrap := func() pair { ys := xs; return pair{ys} }
	p := wrap()
	xs[0] = x
	return p.xs[0]
}

func keptInner(x int) int {
	xs := []int{1}
	first := func() []int { return xs }
	second := func() []int { return first() }
	ys := second()
	xs[0] = x
	return ys[0]
}

func keptAtOnce(x int) int {
	xs := []int{1}
	ys := func(zs ...int) []int { return zs }(xs...)
	xs[0] = x
	return ys[0]
}

func keptDeferred(x int) (n int) {
	defer func() { n = x }()
	return 1
}

func keptWritten(x int) int {
	a := [2]int{}
	func() { a[1] = x }()
	return a[1]
}
