package must

import "example.com/must_refuse/hidden"

// Lists and maps that something changes, or could change.

type price struct{ cents int }

func (p *price) raise() { p.cents++ }

var (
	raised   = [2]price{{1}, {2}}
	pointed  = [2]int{1, 2}
	sliced   = [2]int{1, 2}
	shared   = []int{1, 2}
	filled   = map[int]int{1: 1}
	emptied  = map[int]int{1: 1}
	given    = map[int]int{1: 1}
	ranged   = [2]int{1, 2}
	counted  = [2]int{1, 2}
	inTest   = [2]int{1, 2}
	worked   = [2]int{1, len(shared)}
	inside   = [1][]int{{1, 2}}
	captured = struct{ xs []int }{[]int{1, 2}}
	doubled  = map[price]int{{1}: 1, {1}: 2}
	plain    = 3
)

var lowered = [2]price{{1}, {2}}

func (p price) half() int { return p.cents / 2 }

func tLowered(x int) int { return lowered[0].half() + 1 }

var measured = map[int]int{1: 1}

func tMeasured(x int) int { return measured[1] }

func give(m map[int]int) { m[1] = 2 }

func Upset() {
	raised[0].raise()
	p := &pointed[0]
	*p = 5
	s := sliced[:]
	s[0] = 5
	t := shared
	t[0] = 5
	filled[1] = 2
	delete(emptied, 1)
	give(given)
	for ranged[0] = range 3 {
	}
	counted[0]++
	for _, xs := range inside {
		xs[0] = 5
	}
	c := captured
	c.xs[0] = 5
	hidden.Rates[0] = 5
	plain = 4
}

func tRaised(x int) int   { return raised[0].cents }
func tPointed(x int) int  { return pointed[0] }
func tSliced(x int) int   { return sliced[0] }
func tShared(x int) int   { return shared[0] }
func tFilled(x int) int   { return filled[1] }
func tCleared(x int) int  { return emptied[1] }
func tGiven(x int) int    { return given[1] }
func tRanged(x int) int   { return ranged[0] }
func tCounted(x int) int  { return counted[0] }
func tInTest(x int) int   { return inTest[0] }
func tWorked(x int) int   { return worked[1] - 1 }
func tInside(x int) int   { return inside[0][0] }
func tCaptured(x int) int { return captured.xs[0] }
func tDoubled(x int) int  { return len(doubled) }
func tHidden(x int) int   { return hidden.Rates[0] }
func tPlain(x int) int    { return plain - 2 }

func tLocal(x int) int {
	m := map[int]int{1: 1}
	m[2] = x
	return m[1]
}

func tSecond(x int) int {
	m := map[int]int{1: 1}
	n := m
	n[1] = x
	return m[1] - x + 1
}

func tAgain(x int) int {
	m := map[int]int{1: 1}
	m = map[int]int{1: 2}
	return m[1] - 1
}

func tLoop(x int) (last int) {
	for k := range map[int]int{1: 1, 2: 1} {
		last = k
	}
	return min(last, 1)
}

func tClosure(x int) int {
	m := map[int]int{1: 1}
	f := func() { m[1] = x }
	f()
	return m[1]
}

func tParam(x int) int { return tGet(map[int]int{1: 1}) }

func tGet(m map[int]int) int { return m[1] }

// A method gets a copy of the item, but with the same list in it.
type row struct{ xs []int }

func (r row) wreck() { r.xs[0] = 9 }

var (
	wrecked   = []row{{[]int{1}}}
	wreckedBy = []row{{[]int{1}}}
)

func Wreck() {
	wrecked[0].wreck()
	row.wreck(wreckedBy[0])
}

func tWrecked(x int) int { return wrecked[0].xs[0] }

func tWreckedBy(x int) int { return wreckedBy[0].xs[0] }
