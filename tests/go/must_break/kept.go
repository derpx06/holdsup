package must

// Functions in variables. They see the variables around them as those are when they are called.

func keptLater(x int) int {
	k := 1
	f := func(y int) int { return y + k }
	k = 2 + hit(x)
	return f(x) - x
}

func keptArray(x int) int {
	a := [3]int{1, 2, 3}
	sum := func() (n int) {
		for _, v := range a {
			n += v
		}
		return
	}
	first := sum()
	a[1] = hit(x)
	return first*10 + sum()
}

func keptTwice(x int) int {
	n := x & 7
	add := func(y int) int { return y + n }
	both := func(y int) int {
		n := 100 // another one
		return add(add(y)) + n
	}
	n++
	return both(hit(x))
}

func keptLoop(x int) (all int) {
	for i := range 4 {
		weight := func(k int) int { return i * k }
		i++
		all += weight(1 + hit(x))
	}
	return all
}

func keptAtOnce(x int) int {
	return func(a, b int) int { return a - b }(hit(x), 1)
}

func keptPanic(x int) int {
	check := func(ok bool) int {
		if !ok {
			panic("no")
		}
		return 1
	}
	return check(hit(x) == 0)
}

func keptList(x int) int {
	xs := []int{1}
	total := func(more ...int) int { return len(xs) + len(more) + xs[0] }
	xs[0] = 5 + hit(x)
	xs = append(xs, 2)
	return total(7, 8)
}

func keptGeneric[T ~int8 | ~int](x T) T {
	double := func(y T) T { return y + x }
	return double(x)
}

func keptSmall(x int8) int8 { return keptGeneric(x) }

func keptMakes(x int) int {
	twice := func(xs []int) []int {
		var out []int
		for _, v := range xs {
			out = append(out, v, v+hit(x))
		}
		return out
	}
	xs := []int{x}
	ys := twice(twice([]int{1, 2}))
	xs[0] = 5
	return len(ys) + ys[7] + xs[0]
}

func keptSwaps(x int) int {
	a, b := 1, x
	diff := func() int { return a - b }
	a, b = b, diff()
	a, b = diff(), a+hit(x)
	return a*2 + b
}

func keptNone(x int) int {
	five := func() int { return 5 }
	return five() + func() int { return hit(1) }() + hit(x)
}

func keptNothing(x int) int {
	check := func() {}
	check()
	return hit(x)
}
