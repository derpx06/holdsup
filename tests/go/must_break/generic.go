package must

import "fmt"

type Clock [3]int

// Go copies an array before it loops over it, whatever the function calls its type.
func tick[C ~[3]int](c, size C) C {
	c[0]++
	for i, v := range c {
		if i < len(c)-1 && v >= size[i] {
			c[i] = 0
			c[i+1]++
		}
	}
	return c
}

func shift[T ~[4]int](xs T) int {
	s := 0
	for i, v := range xs {
		if i < 3 {
			xs[i+1] += v
		}
		s += v
	}
	return s
}

func shifted(a, b, c, d int) int { return shift([4]int{a, b, c, d}) }

// The same loop over a slice reads what it has just written.
func pushed[T ~[]int](a int) int {
	xs, s := T{a, 0}, 0
	for i, v := range xs {
		xs[1] += i + v
		s += v
	}
	return s
}

func pushedInts(a int) int { return pushed[[]int](a) }

// How long a type parameter is isn't constant, so Go looks at the row.
func width[T ~[3]int](rows []T, k int) int {
	n := 0
	for i := range rows[k] {
		n += i
	}
	return n
}

func widthHit(x int) int { return width([]Clock{{1, 2, 3}}, hit(x)) }

func rounds[T ~[3]int](rows []T, k int) int {
	n := 0
	for range rows[k] {
		n++
	}
	return n
}

func roundsHit(x int) int { return rounds([]Clock{{1, 2, 3}}, hit(x)) }

// The length of this one is constant.
func widthOf[T any](rows [][3]T, k int) int {
	n := 0
	for i := range rows[k] {
		n += i
	}
	return n
}

func widthOfHit(x int) int { return widthOf([][3]int{{1, 2, 3}}, hit(x)) }

// Neither are constants of a type parameter's type.
func shl[T ~int | ~int8](x T) T { return x << T(-1) }

func far[T ~int](xs [3]int, x T) int { return xs[T(5)] + int(x) }

func byZero[T ~int | ~float64](x T) T { return x / 0 }

func half[T ~int | ~float64](x T) T { return x + T(1)/T(2) }

func upTo[T ~int8](n T) (s T) {
	for i := range n {
		s += i
	}
	return s
}

// The text of a plain number needs no other code.
func low[T ~int](x T) error { return fmt.Errorf("%v is too low", x) }

func lowInt(x int) bool { return low(x) == nil }
