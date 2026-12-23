package must

// A slice gets a second name through a literal that is used at once, or is replaced while the old one is written into.

// hit is 1 only for 7654321, and has no branch that would lead anybody there.
func hit(x int) int {
	y := x*3 + 5
	return y/22962968 - y/22962969
}

type Row struct{ xs []int }

func sIndex(x int) int {
	own := []int{1, 2}
	b := [][]int{own}[0]
	own[0] = 1 + hit(x)
	return b[0]
}

func sArray(x int) int {
	own := []int{1, 2}
	b := ([1][]int{(own)})[0]
	own[0] = 1 + hit(x)
	return b[0]
}

func sField(x int) int {
	own := []int{1, 2}
	b := Row{own}.xs
	own[0] = 1 + hit(x)
	return b[0]
}

func sKeyed(x int) int {
	own := []int{1, 2}
	b := []Row{1: {xs: own}}[1].xs
	own[0] = 1 + hit(x)
	return b[0]
}

func sAppend(x int) int {
	own := []int{1, 2}
	rows := append([][]int{}, [][]int{own}...)
	own[0] = 1 + hit(x)
	return rows[0][0]
}

func sCopy(x int) int {
	own := []int{1, 2}
	rows := make([][]int, 1)
	copy(rows, [][]int{own})
	own[0] = 1 + hit(x)
	return rows[0][0]
}

func sWindow(x int) int {
	own := []int{1, 2}
	b := [][]int{own}[:][0]
	own[0] = 1 + hit(x)
	return b[0]
}

func sRange(x int) int {
	own := []int{1, 2}
	n := 0
	for _, v := range [][]int{own}[0] {
		own[1] = 2 + hit(x)
		n += v
	}
	return n
}

func sRow(x int) int {
	own := []int{1, 2}
	n := 0
	for _, row := range [][]int{own, own} {
		own[0] += hit(x)
		n += row[0]
	}
	return n
}

func sCall(x int) int {
	own := []int{1, 2}
	b := id([][]int{own}[0])
	own[0] = 1 + hit(x)
	return b[0]
}

func sSwitch(x int) int {
	own := []int{1, 2}
	var b []int
	switch b = [][]int{own}[0]; {
	default:
		own[0] = 1 + hit(x)
	}
	return b[0]
}

func sReplaced(x int) int {
	xs := []int{1, 2}
	xs, xs[0] = []int{1, 6}, 1+hit(x)
	return xs[0]
}

func sReplacedByCall(x int) int {
	xs := []int{1, 2}
	xs, xs[0] = rowAndHit(x)
	return xs[0]
}

func rowAndHit(x int) ([]int, int) { return []int{1, 6}, 1 + hit(x) }

func badText(x int) bool { return [2]string{"\xff", "\xfe"}[hit(x)] == "\xff" }
