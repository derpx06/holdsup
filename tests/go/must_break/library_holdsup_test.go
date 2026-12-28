//go:build holdsup

package must

import (
	"github.com/derpx06/holdsup/frontends/go"
	"slices"
)

var few = holdsup.Slice(holdsup.Int(-10_000_000, 10_000_000), 0, 4)

var _ = holdsup.Contract(libHas, holdsup.Spec{
	Inputs: holdsup.Inputs{"xs": few, "x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{
		"it is there":     func(r bool, xs []int, x int) bool { return r == slices.Contains(xs, x) },
		"ok: except once": func(r bool, xs []int, x int) bool { return x == 7654321 || r == slices.Contains(xs, x) },
	},
})

var _ = holdsup.Contract(libAt, holdsup.Spec{
	Inputs: holdsup.Inputs{"xs": holdsup.Slice(holdsup.Any(), 0, 4), "x": holdsup.Any()},
	Ensures: holdsup.Rules{
		"the last one":      func(r int, xs []int8, x int8) bool { return r < 0 || r == 3 || !slices.Contains(xs[r+1:], x) },
		"ok: the first one": func(r int, xs []int8, x int8) bool { return r < 0 || xs[r] == x && !slices.Contains(xs[:r], x) },
		"ok: -1":            func(r int, xs []int8, x int8) bool { return (r == -1) == !slices.Contains(xs, x) },
	},
})

var _ = holdsup.Contract(libTop, holdsup.Spec{
	Inputs: holdsup.Inputs{"xs": holdsup.Slice(holdsup.Any(), 1, 3)},
	Ensures: holdsup.Rules{
		"NaN is left out": func(r float64, xs []float64) bool { return r == r || xs[0] != xs[0] },
		"ok: the largest": func(r float64, xs []float64) bool { return r != r || r >= xs[0] },
	},
})

var _ = holdsup.Contract(libLow, holdsup.Spec{Inputs: holdsup.Inputs{"xs": few}})

var _ = holdsup.Contract(libSorted, holdsup.Spec{
	Inputs: holdsup.Inputs{"xs": holdsup.Slice(holdsup.Any(), 2, 2)},
	Ensures: holdsup.Rules{
		"a plain comparison":  func(r bool, xs []float64) bool { return r == (xs[0] <= xs[1]) },
		"ok: NaN comes first": func(r bool, xs []float64) bool { return r == (xs[0] <= xs[1] || xs[0] != xs[0]) },
	},
})

var _ = holdsup.Contract(libFind, holdsup.Spec{
	Inputs: holdsup.Inputs{"xs": holdsup.Slice(holdsup.Int(-9, 9), 0, 2), "x": holdsup.Int(-5, 5)},
	Ensures: holdsup.Rules{
		"finds it anywhere":      func(r int, xs []int, x int) bool { return r >= 0 || !slices.Contains(xs, x) },
		"ok: finds it if sorted": func(r int, xs []int, x int) bool { return r >= 0 || !slices.Contains(xs, x) || !slices.IsSorted(xs) },
	},
})

var _ = holdsup.Contract(libOrder, holdsup.Spec{
	Inputs: holdsup.Inputs{"a": holdsup.Any(), "b": holdsup.Any()},
	Ensures: holdsup.Rules{
		"0 means equal":                 func(r int, a, b float64) bool { return r != 0 || a == b },
		"ok: 0 means equal or both NaN": func(r int, a, b float64) bool { return (r == 0) == (a == b || a != a && b != b) },
	},
})

var _ = holdsup.Contract(libBefore, holdsup.Spec{
	Inputs: holdsup.Inputs{"a": holdsup.Any(), "b": holdsup.Any()},
	Ensures: holdsup.Rules{
		"the same as <": func(r bool, a, b float64) bool { return r == (a < b) },
	},
})

var _ = holdsup.Contract(libFirst, holdsup.Spec{
	Inputs: holdsup.Inputs{"a": holdsup.Int(0, 3), "b": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{
		"never the last one": func(r, a, b int) bool { return r != 5 || b == 7654326 },
		"ok: never zero":     func(r, a, b int) bool { return r != 0 },
	},
})

var two = holdsup.Slice(holdsup.Int(-10_000_000, 10_000_000), 0, 2)

var _ = holdsup.Contract(libEqual, holdsup.Spec{Inputs: holdsup.Inputs{"xs": two, "ys": two}, Ensures: holdsup.Rules{
	"the same length":     func(r bool, xs, ys []int) bool { return r == (len(xs) == len(ys)) },
	"ok: the same length": func(r bool, xs, ys []int) bool { return !r || len(xs) == len(ys) },
}})

var _ = holdsup.Contract(libCompare, holdsup.Spec{Inputs: holdsup.Inputs{"xs": two, "ys": two}, Ensures: holdsup.Rules{
	"shorter is less": func(r int, xs, ys []int) bool { return r < 0 || len(xs) >= len(ys) },
	"ok: 0 is equal":  func(r int, xs, ys []int) bool { return (r == 0) == slices.Equal(xs, ys) },
}})
