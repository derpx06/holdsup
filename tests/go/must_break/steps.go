package must

import "slices"

// Statements and calls in forms that are easy to translate too simply.

func hitWithin(x int) int {
	n := 0
	switch {
	case x > 5:
		if n = 1; x*3 == 22962963 {
			n = 7
			break
		}
		n = 2
	default:
		if x < 0 {
			break
		}
		n = 3
	}
	return n
}

func hitInLoop(x int) (n int) {
	for i := range 4 {
		switch i {
		case 1:
			if x*3 == 22962963 {
				break
			}
			n += 10
		case 2:
			switch {
			case x > 0:
				if x > 1 {
					break
				}
				n += 100
			}
			n += 1000
		}
		n++
	}
	return n
}

func hitTag(x int) int {
	out := 1
	switch y := x * 3; y {
	case 1, 22962963:
		for range 3 {
			out++
			break
		}
		if y > 1 {
			break
		}
		return 5
	}
	return out
}

func pairOf(x int) (int, int) { return x + 1, hit(x) }

func minus(a, b int) int { return a - b }

func sumOf(first int, more ...int) int {
	for i, m := range more {
		first += m * (i + 2)
	}
	return first
}

func spreads(x int) int { return minus(pairOf(x)) }

func spreadsMore(x int) int { return sumOf(pairOf(x)) }

func (a adder) plus(b, c int) int { return a.n*100 + b*10 + c }

type adder struct{ n int }

func spreadsMethod(x int) int { return adder{x & 1}.plus(pairOf(x&7)) + hit(x) }

func total(xs []int) (sum int) {
	for i, x := range xs {
		sum += x * (i + 1)
	}
	return sum
}

func tail(x int) int {
	xs := []int{x, 1, 2}
	xs[1] = hit(x)
	ys := append([]int{}, xs[1:]...)
	xs[2] = 5
	return total(xs[1:]) + len(xs[2:]) + ys[1]
}

func moved(x int) int {
	xs := []int{hit(x), 1, 2, 3}
	copy(xs, xs[1:])
	return xs[0]*1000 + xs[1]*100 + xs[2]*10 + xs[3] + total(xs[4:])*x
}

func textLength(on bool) int {
	s := "four"
	if on {
		s = "é"
	}
	return len(s)
}

func textEmpty(s string) bool { return len(s) == 0 }

func notNil(xs []int) bool { return xs == nil }

func cloned(x int) int {
	xs := slices.Clone([]int{x, 2})
	return xs[0] + hit(x)
}

func overlaps(x int) int {
	xs := []int{1, 2, 3, x}
	copy(xs, xs[1:])
	return xs[0]*1000 + xs[1]*100 + xs[2]*10 + xs[3]
}
