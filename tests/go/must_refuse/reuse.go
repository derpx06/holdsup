package must

import "slices"

// A slice that is used again, while something else still sees its items. Each rule is false for one input.

func seen(x int) bool { return x*3 == 22962963 } // Random inputs don't find this one.

func usedAgain(x int) int {
	xs := []int{1, 0}
	ys := xs
	if seen(x) {
		xs = append(xs[:1], 9)
	}
	return ys[1]*len(xs) + 3
}

func sameRow(x int) int {
	var rows [][]int
	row := []int{0}
	for i := range 2 {
		if seen(x) {
			row[0] = i
		}
		rows = append(rows, row)
	}
	return rows[0][0]
}

func rowOfTheLoop(x int) int {
	var rows [][]int
	for row := []int{0}; len(rows) < 2; {
		if seen(x) {
			row[0] = len(rows)
		}
		rows = append(rows, row)
	}
	return rows[0][0]
}

func rowAfterwards(x int) int {
	var rows [][]int
	for range 2 {
		row := []int{0}
		rows = append(rows, row)
		if seen(x) {
			row[0] = 5
		}
	}
	return rows[0][0]
}

func rowEmptied(x int) int {
	var rows [][]int
	for i := range 2 {
		row := []int{0}
		rows = append(rows, row)
		if seen(x) {
			row = row[:0]
			row = append(row, i+1)
		}
	}
	return rows[0][0]
}

func clobbers(x int) int {
	_, b := bothEnds(x)
	return b
}

func bothEnds(x int) ([]int, int) {
	out := []int{1, 0}
	if seen(x) {
		return append(out[:1], 9), out[1]
	}
	return []int{0, 0}, 0
}

func twoTails(x int) int {
	a, _ := tails(x)
	return a[1] / 2
}

func tails(x int) ([]int, []int) {
	out := make([]int, 1, 4)
	if seen(x) {
		return append(out, 1), append(out, 2)
	}
	return []int{0, 0}, []int{0, 0}
}

func inserts(x int) int {
	xs := []int{1, 2, 3}
	if seen(x) {
		xs = append(append(xs[:1], 7), xs[1:]...)
		return xs[2] - 2
	}
	return 0
}

func changedInside(x int) int {
	xs := []int{1, 0, 0}
	sum := 0
	for i, y := range xs[1:] {
		if seen(x) && i == 0 {
			xs[2] = 5
		}
		sum += y
	}
	return sum
}

func shorterInside(x int) int {
	xs := []int{0, 0, 0}
	sum := 0
	for i, y := range xs {
		if seen(x) && i == 0 {
			xs = xs[1:]
			xs[0] = 5
		}
		sum += y
	}
	return sum
}

func bothAtOnce(x int) int {
	xs := []int{1, 0, 3}
	if seen(x) {
		xs[1], xs = 5, xs[1:]
		return xs[0]
	}
	return 0
}

func ofTheCaller(x int) int {
	xs := []int{0, 0}
	starts(xs, x)
	return xs[0]
}

func starts(xs []int, x int) int {
	if seen(x) {
		xs = xs[:0]
		xs = append(xs, 5)
	}
	return len(xs)
}

func batchEmptied(x int) int {
	var out [][]int
	batch := []int{}
	for i := range 2 {
		batch = append(batch, i)
		out = append(out, batch)
		if seen(x) {
			batch = batch[:0]
		} else {
			batch = nil
		}
	}
	return out[0][0]
}

// Go's append writes first, and `first` sees it.
func oldFirst(x int) int {
	_, old := firstAndOld(x)
	return old - 1
}

func firstAndOld(x int) ([]int, int) {
	xs := []int{1, 2}
	first := func() int { return xs[0] }
	n := 1
	if seen(x) {
		n = 5
	}
	return append(xs[:0], n), first()
}

func oldTotal(x int) int {
	xs, before := []int{0, 0, 0}, 0
	if seen(x) {
		xs[0] = 1
	}
	total := func() int {
		sum := 0
		for _, y := range xs {
			sum += y
		}
		return sum
	}
	again := func() int { return total() }
	xs, before = append(xs[:0], xs[1:]...), again()
	return before + len(xs) - 2 - one(x)
}

func one(x int) int {
	if seen(x) {
		return 1
	}
	return 0
}

type pair struct{ A, B int }

func oldInside(x int) int {
	xs, p := []int{1, 2}, pair{}
	first := func(k int) int { return xs[k] }
	xs, p = append(xs[:0], 1+one(x)), pair{B: max(-first(0), -9)}
	return p.B + 1 + p.A*len(xs)
}

func oldIfAny(x int) int {
	xs, some := []int{0, 2}, false
	first := func() int { return xs[0] }
	xs, some = append(xs[:0], one(x)), len(xs) < 9 && first() > 0
	if some {
		return len(xs)
	}
	return 0
}

// The second name comes before the first one is given away.
func keptBefore(x int) int {
	prev := []int{0}
	cur := []int{1}
	kept := cur
	prev = cur
	prev[0] += one(x)
	return kept[0] - 1
}

func readLater(x int) int {
	prev := []int{0}
	cur := []int{1}
	first := func() int { return cur[0] }
	prev = cur
	prev[0] += one(x)
	return first() - 1
}

func readAfterwards(x int) int {
	prev := []int{0}
	cur := []int{1}
	prev = cur
	prev[0] += one(x)
	return cur[0] - 1
}

func sameEachRound(x int) int {
	prev := []int{0, 0}
	cur := []int{0, 0}
	sum := 0
	for range 2 {
		sum += cur[1]
		prev = cur
		prev[1] = one(x)
	}
	return sum
}

func givenInside(x int) int {
	prev := []int{0, 0}
	sum := 0
	cur := []int{0, 0}
	for i, y := range cur {
		sum += y
		if i == 0 {
			prev = cur
			prev[1] = one(x)
		}
	}
	return sum
}

func swapped(x int) int {
	prev, cur := []int{0}, []int{1}
	kept := prev
	prev, cur = cur, prev
	cur[0] = one(x)
	return kept[0] + prev[0] - 1
}

// What stands behind the part is lost.
func withAnEnd(x int) int {
	xs := []int{1, 0}
	sum := 0
	for _, y := range append(xs[:1], one(x)) {
		sum += y
	}
	return sum - one(x) - 1 + xs[1]
}

func twoEnds(x int) int {
	xs := make([]int, 1, 4)
	sum := 0
	for i, y := range append(xs, 0) {
		sum += y
		if i == 0 {
			for range append(xs, one(x)) {
			}
		}
	}
	return sum
}

func endAndMore(x int) int {
	xs := make([]int, 1, 4)
	sum := 0
	for i, y := range append(xs, 0) {
		sum += y
		if i == 0 {
			xs = append(xs, one(x))
		}
	}
	return sum
}

func endOfTheCaller(x int) int {
	xs := []int{1, 0}
	return withEnd(xs[:1], x) - 1 - one(x) + xs[1]
}

func withEnd(xs []int, x int) int {
	sum := 0
	for _, y := range append(xs, one(x)) {
		sum += y
	}
	return sum
}

// A result that somebody else still has.
func writesHalf(x int) int {
	a, b := halves()
	a = append(a, one(x))
	return b[0] + len(a) - 2
}

func halves() ([]int, []int) {
	xs := []int{1, 0}
	xs = append(xs, 0)
	return xs[:1], xs[1:]
}

func writesArgument(x int) int {
	xs := []int{1, 0}
	ys := head(xs)
	ys = append(ys, one(x))
	return xs[1] + len(ys) - 2
}

func head(xs []int) (out []int) {
	out = xs[:1]
	return out
}

func writesOneOfTwo(x int) int {
	xs := []int{1, 0}
	ys := headOrNew(xs, x)
	ys = append(ys, 7)
	return xs[1] + len(ys) - 2
}

func headOrNew(xs []int, x int) []int {
	if seen(x) {
		return xs[:1]
	}
	out := []int{1}
	out[0] = 0
	return out
}

var fees = []int{1, 0}

func writesTable(x int) int {
	ys := someFees()
	ys = append(ys, one(x))
	return fees[1] + len(ys) - 2
}

func someFees() []int { return fees[:1] }

type rowAndFirst struct{ Row, Same []int }

func writesPart(x int) int {
	r := both()
	ys := r.Row
	ys = append(ys[:0], 1+one(x))
	return r.Same[0] - 1 + len(ys) - 1
}

func both() rowAndFirst {
	xs := []int{0}
	xs[0] = 1
	return rowAndFirst{xs, xs}
}

func writesKept(x int) int {
	xs := []int{1, 0}
	get := func() []int { return xs[:1] }
	ys := get()
	ys = append(ys, one(x))
	return xs[1] + len(ys) - 2
}

func resultGiven(x int) int { return givesResult(x)[0] - 1 }

func givesResult(x int) (out []int) {
	prev := []int{0}
	out = []int{1}
	prev = out
	prev[0] += one(x)
	return
}

func givenByTheCaller(x int) int {
	xs := []int{1}
	return givesParameter(xs, x) + xs[0] - 1
}

func givesParameter(xs []int, x int) int {
	prev := []int{0}
	cur := xs
	prev = cur
	prev[0] += one(x)
	return 0 * len(prev)
}

func keepsHalf(x int) int {
	xs := []int{1, 0}
	kept := head(xs)
	xs[0] += one(x)
	return kept[0] - 1
}

// A new list of rows, but the row in it is the caller's.
func wrapped(x int) int {
	cur := []int{1}
	rows := wrap(cur)
	cur[0] += one(x)
	return rows[0][0] - 1
}

func wrap(xs []int) [][]int { return [][]int{xs} }

func clonedInOneCase(x int) int {
	xs := []int{1}
	clonesIf(xs, x)
	return xs[0] - 1
}

func clonesIf(xs []int, x int) int {
	if !seen(x) {
		xs = slices.Clone(xs)
	}
	xs[0] = 5
	return xs[0]
}

func clonedTooLate(x int) int {
	xs := []int{1}
	clonesLate(xs, x)
	return xs[0] - 1
}

func clonesLate(xs []int, x int) int {
	xs[0] += one(x)
	xs = slices.Clone(xs)
	xs[0] = 7
	return xs[0]
}

func batchIsHalf(x int) int {
	var rows [][]int
	batch := []int{1, 2}
	batch[1] = 3
	rows = append(rows, batch)
	batch = head(batch)
	batch = append(batch, 3+one(x))
	return rows[0][1] - 3
}

func appendsToHalf(x int) int {
	xs := []int{1, 0}
	ys := append(head(xs), one(x))
	return xs[1] + len(ys) - 2
}

func twiceToHalf(x int) int {
	xs := []int{1, 0, 0}
	ys := append(append(head(xs), 0), one(x))
	return xs[2] + len(ys) - 3
}

func bothTheSame(x int) int {
	prev, cur := []int{0}, []int{1}
	prev, cur = cur, cur
	cur[0] += one(x)
	return prev[0] - 1
}

func swappedWithTheCaller(x int) int {
	xs := []int{0}
	swapsWith(xs, x)
	return xs[0]
}

func swapsWith(xs []int, x int) int {
	cur := []int{1}
	prev := xs
	prev, cur = cur, prev
	cur[0] = one(x)
	return prev[0]
}

func swappedInside(x int) int {
	prev, cur := []int{0, 0}, []int{0, 0}
	sum := 0
	for i, y := range cur {
		sum += y
		if i == 0 {
			prev, cur = cur, prev
			prev[1] = one(x)
		}
	}
	return sum
}
