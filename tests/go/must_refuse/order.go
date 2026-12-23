package must

// Two names for the same items, where one of them changes. The results come from running Go.

type H struct{ items []int }

func id(xs []int) []int    { return xs }
func same(xs ...int) []int { return xs }

func tident(x int) int {
	xs := make([]int, 2)
	ys := id(xs)
	xs[0] = 9
	return ys[0]
}

func tloopprev(x int) int {
	var prev []int
	for i := range 3 {
		cur := make([]int, 1)
		prev = cur
		cur[0] = i + 4
	}
	return prev[0]
}

func tescape(x int) int {
	xs := []int{1}
	ys := xs
	if x > 100 {
		ys = []int{4}
	}
	xs[0] = 2
	return ys[0]
}

func tpart(x int) int {
	xs := []int{1, 0}
	ys := xs[1:]
	if x*3 == 22962963 { // which random inputs don't find
		xs[1] = x
	}
	return ys[0]
}

func trows(x int) int {
	row := []int{1}
	var rs [][]int
	rs = append(rs, row)
	row[0] = 5
	return rs[0][0]
}

func tvariadicalias(x int) int {
	xs := []int{1, 2}
	ys := same(xs...)
	xs[0] = 9
	return ys[0]
}

func tstructs(x int) int {
	h := H{[]int{1, 2}}
	g := h
	g.items[0] = 5
	return h.items[0]
}

func tlateralias(x int) int {
	xs := []int{1}
	xs[0] = 2
	ys := xs
	ys = append([]int(nil), ys...)
	ys[0] = 8
	return xs[0]
}

func tarr(x int) int {
	xs := make([]int, 2)
	ys := [2][]int{xs, xs}
	xs[0] = 9
	return ys[1][0]
}

func twindowself(x int) int {
	xs := []int{1, 2, 3}
	xs = xs[:1]
	xs = append(xs, 9)
	xs = xs[:3]
	return xs[2]
}
