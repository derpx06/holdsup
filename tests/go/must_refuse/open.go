package must

// Go leaves open whether a panic comes before a call that is next to it. If that call may never end, both are possible.

func ends(x int) int {
	for x == 7654321 {
	}
	return x
}

func add(a, b int) int { return a + b }

type spot struct{ X, Y int }

func ordPlus(k, x int, a [3]int) int {
	return a[k] + ends(x)
}

func ordDivide(k, x int, a [3]int) int {
	return 7/k + ends(x)
}

func ordShift(k, x int, a [3]int) int {
	return 7<<k + ends(x)
}

func ordArguments(k, x int, a [3]int) int {
	return add(a[k], ends(x))
}

func ordRow(k, x int, a [3]int) int {
	return [3][3]int{a}[k][ends(x)&1]
}

func ordCompare(k, x int, a [3]int) bool {
	return a[k] == ends(x)
}

func ordFields(k, x int, a [3]int) int {
	return spot{Y: a[k], X: ends(x)}.X
}

func ordItems(k, x int, a [3]int) int {
	return len([]int{1: a[k], 0: ends(x)})
}

func ordResults(k, x int, a [3]int) (int, int) {
	return a[k], ends(x)
}

func ordAppend(k, x int, a [3]int) int {
	var xs []int
	xs = append(xs, a[k], ends(x))
	return len(xs)
}

func ordConvert(k, x int, a [3]int) int {
	return int(int8(a[k])) + int(uint8(ends(x)))
}

func ordChange(k, x int, a [3]int) int {
	g := [3][2]int{}
	g[k][0] += ends(x)
	return g[0][0]
}

func ordPlace(k, x int, a [3]int) int {
	g := [9]int{}
	g[a[k]&7] = ends(x)
	return g[0]
}

func ordMin(k, x int, a [3]int) int {
	return min(a[k], ends(x))
}

func ordPlaces(k, x int, a [3]int) int {
	var y, z int
	y, z = a[k], ends(x)
	return y + z
}

func ordCalled(k, x int, a [3]int) int {
	return ordPlus(k, x, a)
}
