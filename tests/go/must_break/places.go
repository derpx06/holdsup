package must

// Assignments to several places: Go works out all places on the left first, and then changes them one by one.
// The results come from running Go.

// hit is 1 only for 7654321, and has no branch that would lead anybody there.
func hit(x int) int {
	y := x*3 + 5
	return y/22962968 - y/22962969
}

func hitAndOne(x int) (int, int) { return hit(x), 1 }

func pCall(x int) int {
	i := 0
	out := [2]int{}
	i, out[i] = hitAndOne(x)
	return out[0] + 0*i
}

func pCallSlice(x int) int {
	i := 0
	out := []int{0, 0}
	i, out[i] = hitAndOne(x)
	return out[0] + 0*i
}

func pRange(x int) int {
	i := hit(x)
	out := [2]int{5, 5}
	for i, out[i] = range [1]int{7} {
	}
	return out[0] + i
}

func pRangeSlice(x int) int {
	i := hit(x)
	out := []int{5, 5}
	for i, out[i] = range []int{7} {
	}
	return out[0] + i
}

func pPairs(x int) int {
	i := hit(x)
	out := [2]int{5, 5}
	i, out[i] = 1, 7
	return out[0] + 0*i
}

func pSwap(x int) int {
	i := hit(x)
	out := [2]int{0, 1}
	i, out[i], out[1-i] = out[1-i], out[1], out[i]
	return out[1] + 0*i
}

func pReplacedLater(x int) int {
	xs := []Item{{1}, {2}}
	xs[0].n, xs = 5, []Item{{1 + hit(x)}, {6}}
	return xs[0].n
}

func pReplacedArray(x int) int {
	a := [2]int{1, 2}
	a, a[0] = [2]int{5, 6}, 7+hit(x)
	return a[0]
}

type Item struct{ n int }

// Two types with one name.
func front[T any](xs []T) T { return xs[0] }

func pLocalA(x int) int {
	type local struct{ a, b int }
	return front([][]local{{{x, hit(x)}}})[0].b
}

func pLocalB(x int) int {
	type local struct{ b, a int }
	return front([][]local{{{x, hit(x)}}})[0].a + pLocalA(x)
}
