package must

import "slices"

// Slices that a function makes and then uses again.

func emptied(x int) int {
	buf := []int{x, 1, 2}
	sum := 0
	for i := range 3 {
		buf = buf[:0]
		buf = append(buf, i, x)
		sum += len(buf)*100 + buf[0]
	}
	return sum + hit(x)
}

func popped(x int) int {
	stack := []int{1}
	stack = append(stack, x, 3)
	top := stack[len(stack)-1]
	stack = stack[:len(stack)-1]
	stack[len(stack)-1]++
	last, stack := stack[len(stack)-1], stack[:len(stack)-1]
	stack = append(stack, 7)
	return top*1000 + last - x + stack[1]*10 + hit(x)
}

func rowByRow(x int) int {
	var rows [][]int
	for i := range 3 {
		row := []int{i}
		row = append(row, i*10)
		if x > 0 {
			row[0] = hit(x)
		}
		rows = append(rows, row)
	}
	return rows[0][0] + rows[1][1] + rows[2][1]
}

func clonedAndChanged(xs []int, x int) int {
	ys := slices.Clone(xs)
	if len(ys) > 0 {
		ys[0] = hit(x)
	}
	ys = append(ys, 5)
	return len(ys)*100 + ys[0] - len(xs)*100
}

func rest(xs []int, from int) []int {
	out := []int{0}
	for i, x := range xs {
		if i == from {
			return append(out, xs[i:]...)
		}
		out = append(out, x+1)
	}
	return out
}

func without(x int) int {
	xs := []int{1, 2, 3, x}
	xs = append(xs[:1], xs[2:]...)
	xs[0]++
	return len(xs)*1000 + xs[0]*100 + xs[1]*10 + hit(xs[2])
}

func lastWithout(xs []int, i int) []int {
	out := []int{}
	for _, x := range xs {
		out = append(out, x)
	}
	return append(out[:i], out[i+1:]...)
}

func fromTheSecond(x int) int {
	own := []int{1, 2}
	own = append(own, x)
	sum := 0
	for i, y := range own[1:] {
		sum += y * (i + 1)
	}
	own[1] = 9
	return sum + hit(x)
}

func batches(x int) int {
	var out [][]int
	batch := []int{}
	for i := range 5 {
		batch = append(batch, i+hit(x))
		if len(batch) == 2 {
			out = append(out, batch)
			batch = nil
		}
	}
	out = append(out, batch)
	return out[0][0]*100 + out[1][1]*10 + len(out)
}

func changes(a, b []int) int {
	prev := make([]int, len(b)+1)
	for j := range prev {
		prev[j] = j
	}
	for i, x := range a {
		cur := []int{i + 1}
		for j, y := range b {
			cost := 1
			if x == y {
				cost = 0
			}
			cur = append(cur, min(prev[j]+cost, prev[j+1]+1, cur[j]+1))
		}
		prev = cur
	}
	return prev[len(prev)-1]
}

func lastRound(x int) int {
	last := []int{0}
	for i := range 3 {
		if i > 0 {
			next := []int{last[0] + i, hit(x)}
			last = next
		}
		last[0]++
	}
	return last[0]*10 + last[1]
}

type word struct{ At, Of int }

func words(xs []int) (out []word, n int) {
	for i, x := range xs {
		if x > 0 {
			out = append(out, word{i, x})
			n++
		}
	}
	return
}

func withEnd(xs []int) int {
	found, n := words(xs)
	sum := 0
	for _, w := range append(found, word{At: 9}) {
		sum = sum*2 + w.At
	}
	return sum + n + len(found)*100
}

func ownResult(x int) int {
	xs := countTo(3)
	xs[0] = hit(x)
	xs = append(xs, countTo(2)...)
	ys := countTo(1)
	ys = append(ys, 8)
	return len(xs)*1000 + xs[0]*100 + xs[4]*10 + ys[1]
}

func countTo(n int) []int {
	out := make([]int, 0, 8)
	for i := range n {
		out = append(out, i)
	}
	return out
}

func totalAndRest(xs []int, x int) ([]int, int) {
	own := []int{1, 2, x}
	twice := func(y int) int { return y * 2 }
	return append(own[:1], own[2:]...), twice(hit(x)) + len(xs)
}

func withNinetyNine(x int) int {
	xs := append(countTo(2), 99)
	ys := append(append(countTo(1), hit(x)), xs[2])
	return len(xs)*1000 + ys[1]*100 + ys[2]
}

func newBatches(xs []int, x int) int {
	var rows [][]int
	batch := countTo(0)
	for _, y := range xs {
		batch = append(batch, y)
		if len(batch) == 2 {
			rows = append(rows, batch)
			batch = countTo(0)
		}
	}
	return len(rows)*10 + len(batch) + hit(x)
}

func evens(xs []int) []int {
	out := make([]int, 0, len(xs))
	for _, x := range xs {
		if x%2 == 0 {
			out = append(out, x)
		}
	}
	return out
}

func evensAgain(xs []int, x int) int {
	cur := evens(xs)
	cur = append(cur, 1, hit(x)*2)
	cur = evens(cur)
	return len(cur)*10 + cur[len(cur)-1]
}

func changesACopy(xs []int, x int) ([]int, int) {
	first := 0
	if len(xs) > 0 {
		first = xs[0]
	}
	xs = slices.Clone(xs)
	xs = append(xs, 4)
	xs[0] = hit(x)
	return xs, first
}

func takingTurns(xs []int, x int) int {
	prev, cur := []int{1, 0}, []int{0, 0}
	for _, y := range xs {
		for j := range cur {
			cur[j] = prev[j] + y
		}
		prev, cur = cur, prev
	}
	return prev[0] + hit(x)
}

func added(xs []int) (sum int) {
	for _, x := range xs {
		sum += x
	}
	return sum
}

type shade [64][32]float64

func someRoom(x int) int {
	all := make([]shade, 0, 1+hit(x)*1000)
	return len(all) + hit(x)
}
