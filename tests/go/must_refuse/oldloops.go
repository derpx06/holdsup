//go:build go1.21

package must

// This line above gives this file the loops from before Go 1.22, where all rounds share one variable. The first call gives the last item then.

func rareLast(n int) int {
	away := n - 123457
	return 1 + (away|-away)>>63 // 1 for 123457, and otherwise 0
}

func SharedItem(n int) int {
	var fs []func() int
	for _, x := range []int{0, rareLast(n)} {
		fs = append(fs, func() int { return x })
	}
	return fs[0]()
}

func SharedIndex(n int) int {
	var fs []func() int
	for i := range []int{0, 0}[:1+rareLast(n)] {
		fs = append(fs, func() int { return i })
	}
	return fs[0]()
}

func SharedThrough(n int) int {
	var fs []func() int
	for _, x := range []int{0, rareLast(n)} {
		get := func() int { return x }
		fs = append(fs, func() int { return get() })
	}
	return fs[0]()
}
