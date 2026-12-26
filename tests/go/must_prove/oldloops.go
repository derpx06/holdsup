//go:build go1.21

package must

// CopiedItem is how people wrote it before Go 1.22, and the line above gives this file the loops from then.
func CopiedItem(n int) int {
	var fs []func() int
	for _, x := range []int{n, n + 1} {
		x := x
		fs = append(fs, func() int { return x })
	}
	return fs[0]()
}

// CalledAtOnce doesn't keep the function literal.
func CalledAtOnce(n int) int {
	sum := 0
	for _, x := range []int{n, n + 1} {
		get := func() int { return x }
		sum += get()
	}
	return sum
}
