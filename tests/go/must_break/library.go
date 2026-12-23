package must

import (
	"cmp"
	"slices"
)

// Functions of Go's own `cmp` and `slices`, which are read like the user's.

func libHas(xs []int, x int) bool { return slices.Contains(xs, x+hit(x)) }

func libAt(xs []int8, x int8) int { return slices.Index(xs, x) }

func libTop(xs []float64) float64 { return slices.Max(xs) }

func libLow(xs []int) int { return slices.Min(xs) }

func libSorted(xs []float64) bool { return slices.IsSorted(xs) }

func libFind(xs []int, x int) int {
	i, ok := slices.BinarySearch(xs, x)
	if !ok {
		return -1
	}
	return i
}

func libOrder(a, b float64) int { return cmp.Compare(a, b) }

func libBefore(a, b float64) bool { return cmp.Less(a, b) }

func libFirst(a, b int) int { return cmp.Or(a, b-7654321, 5) }

func libEqual(xs, ys []int) bool { return slices.Equal(xs, ys) }

func libCompare(xs, ys []int) int { return slices.Compare(xs, ys) }
