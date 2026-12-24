package must

import (
	"slices"
)

// Functions of `slices` that write or share, or take a function, and texts.

func libSort(x int) int {
	xs := []int{x, 1}
	slices.Sort(xs)
	return xs[0]
}

func libReverse(x int) int {
	xs := []int{x, 1}
	slices.Reverse(xs)
	return xs[0]
}

func libDelete(x int) int {
	xs := []int{x, 1, 2}
	ys := slices.Delete(xs, 0, 1)
	return ys[0] + xs[2]
}

func libValue(x int) bool {
	has := slices.Contains[[]int]
	return has([]int{x}, x)
}
