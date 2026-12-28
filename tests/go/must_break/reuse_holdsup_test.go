//go:build holdsup

package must

import "github.com/derpx06/holdsup/frontends/go"

var _ = holdsup.Contract(emptied, holdsup.Spec{Inputs: holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)}, Ensures: holdsup.Rules{
	"always 603": func(r, x int) bool { return r == 603 },
	"ok: hit":    func(r, x int) bool { return r == 603+hit(x) },
}})

var _ = holdsup.Contract(popped, holdsup.Spec{Inputs: holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)}, Ensures: holdsup.Rules{
	"always 3071": func(r, x int) bool { return r == 3071 },
	"ok: hit":     func(r, x int) bool { return r == 3071+hit(x) },
}})

var _ = holdsup.Contract(rowByRow, holdsup.Spec{Inputs: holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)}, Ensures: holdsup.Rules{
	"always 30": func(r, x int) bool { return r == 30 },
	"ok: hit":   func(r, x int) bool { return r == 30+hit(x) },
}})

var _ = holdsup.Contract(clonedAndChanged, holdsup.Spec{
	Inputs: holdsup.Inputs{"xs": holdsup.Slice(holdsup.Int(0, 9), 0, 3), "x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{
		"always 100": func(r int, xs []int, x int) bool { return len(xs) == 0 || r == 100 },
		"ok: hit":    func(r int, xs []int, x int) bool { return len(xs) == 0 && r == 105 || len(xs) > 0 && r == 100+hit(x) },
	},
})

var _ = holdsup.Contract(rest, holdsup.Spec{
	Inputs: holdsup.Inputs{"xs": holdsup.Slice(holdsup.Int(0, 9), 0, 4), "from": holdsup.Int(0, 5)},
	Ensures: holdsup.Rules{
		"all are one more": func(r, xs []int, from int) bool { return len(xs) == 0 || r[len(xs)] == xs[len(xs)-1]+1 },
		"ok: up to there": func(r, xs []int, from int) bool {
			for i, x := range xs {
				if i < from && r[i+1] != x+1 || i >= from && r[i+1] != x {
					return false
				}
			}
			return len(r) == len(xs)+1
		},
	},
})

var _ = holdsup.Contract(without, holdsup.Spec{Inputs: holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)}, Ensures: holdsup.Rules{
	"always 3230": func(r, x int) bool { return r == 3230 },
	"ok: hit":     func(r, x int) bool { return r == 3230+hit(x) },
}})

var _ = holdsup.Contract(lastWithout, holdsup.Spec{
	Inputs:   holdsup.Inputs{"xs": holdsup.Slice(holdsup.Int(0, 9), 1, 4), "i": holdsup.Int(0, 3)},
	Requires: holdsup.Rules{"inside": func(xs []int, i int) bool { return i < len(xs) }},
	Ensures: holdsup.Rules{
		"the first stays": func(r, xs []int, i int) bool { return len(r) == 0 || r[0] == xs[0] },
		"ok: one less": func(r, xs []int, i int) bool {
			for j, x := range r {
				if j < i && x != xs[j] || j >= i && x != xs[j+1] {
					return false
				}
			}
			return len(r) == len(xs)-1
		},
	},
})

var _ = holdsup.Contract(fromTheSecond, holdsup.Spec{Inputs: holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)}, Ensures: holdsup.Rules{
	"no hit":  func(r, x int) bool { return r == 2+x*2 },
	"ok: hit": func(r, x int) bool { return r == 2+x*2+hit(x) },
}})

var _ = holdsup.Contract(batches, holdsup.Spec{Inputs: holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)}, Ensures: holdsup.Rules{
	"always 33": func(r, x int) bool { return r == 33 },
	"ok: hit":   func(r, x int) bool { return r == 33+hit(x)*110 },
}})

var _ = holdsup.Contract(changes, holdsup.Spec{
	Inputs: holdsup.Inputs{"a": holdsup.Slice(holdsup.Int(0, 1), 0, 2), "b": holdsup.Slice(holdsup.Int(0, 1), 0, 2)},
	Ensures: holdsup.Rules{
		"at most one":     func(r int, a, b []int) bool { return r < 2 },
		"ok: at most all": func(r int, a, b []int) bool { return r >= 0 && r <= max(len(a), len(b)) },
		"ok: of the same": func(r int, a, b []int) bool {
			return len(a) != 2 || len(b) != 2 || (r == 0) == (a[0] == b[0] && a[1] == b[1])
		},
	},
})

var _ = holdsup.Contract(lastRound, holdsup.Spec{Inputs: holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)}, Ensures: holdsup.Rules{
	"always 60": func(r, x int) bool { return r == 60 },
	"ok: hit":   func(r, x int) bool { return r == 60+hit(x) },
}})

var _ = holdsup.Contract(withEnd, holdsup.Spec{
	Inputs: holdsup.Inputs{"xs": holdsup.Slice(holdsup.Int(-1, 1), 0, 3)},
	Ensures: holdsup.Rules{
		"never 112": func(r int, xs []int) bool { return r != 112 },
		"ok: for one": func(r int, xs []int) bool {
			return len(xs) != 1 || xs[0] > 0 && r == 110 || xs[0] <= 0 && r == 9
		},
	},
})

var _ = holdsup.Contract(ownResult, holdsup.Spec{Inputs: holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)}, Ensures: holdsup.Rules{
	"always 5018": func(r, x int) bool { return r == 5018 },
	"ok: hit":     func(r, x int) bool { return r == 5018+hit(x)*100 },
}})

var _ = holdsup.Contract(totalAndRest, holdsup.Spec{
	Inputs: holdsup.Inputs{"xs": holdsup.Slice(holdsup.Int(0, 9), 0, 3), "x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{
		"only the length": func(r []int, s int, xs []int, x int) bool { return s == len(xs) },
		"ok: hit": func(r []int, s int, xs []int, x int) bool {
			return len(r) == 2 && r[0] == 1 && r[1] == x && s == len(xs)+2*hit(x)
		},
	},
})

var _ = holdsup.Contract(withNinetyNine, holdsup.Spec{Inputs: holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)}, Ensures: holdsup.Rules{
	"always 3099": func(r, x int) bool { return r == 3099 },
	"ok: hit":     func(r, x int) bool { return r == 3099+hit(x)*100 },
}})

var _ = holdsup.Contract(newBatches, holdsup.Spec{Inputs: holdsup.Inputs{"xs": holdsup.Slice(holdsup.Int(0, 9), 0, 4), "x": holdsup.Int(-9_000_000, 9_000_000)}, Ensures: holdsup.Rules{
	"only the length": func(r int, xs []int, x int) bool { return r == len(xs)/2*10+len(xs)%2 },
	"ok: hit":         func(r int, xs []int, x int) bool { return r == len(xs)/2*10+len(xs)%2+hit(x) },
}})

var _ = holdsup.Contract(evensAgain, holdsup.Spec{Inputs: holdsup.Inputs{"xs": holdsup.Slice(holdsup.Int(0, 9), 0, 4), "x": holdsup.Int(-9_000_000, 9_000_000)}, Ensures: holdsup.Rules{
	"ends with 0": func(r int, xs []int, x int) bool { return r%10 == 0 },
	"ok: hit":     func(r int, xs []int, x int) bool { return r%10 == 2*hit(x) && r/10 <= len(xs)+1 },
}})

var _ = holdsup.Contract(changesACopy, holdsup.Spec{Inputs: holdsup.Inputs{"xs": holdsup.Slice(holdsup.Int(0, 9), 0, 4), "x": holdsup.Int(-9_000_000, 9_000_000)}, Ensures: holdsup.Rules{
	"starts with 0": func(r []int, first int, xs []int, x int) bool { return r[0] == 0 },
	"ok: hit": func(r []int, first int, xs []int, x int) bool {
		return r[0] == hit(x) && len(r) == len(xs)+1 && (len(xs) == 0 || first == xs[0])
	},
}})

var _ = holdsup.Contract(takingTurns, holdsup.Spec{Inputs: holdsup.Inputs{"xs": holdsup.Slice(holdsup.Int(0, 9), 0, 4), "x": holdsup.Int(-9_000_000, 9_000_000)}, Ensures: holdsup.Rules{
	"no hit":  func(r int, xs []int, x int) bool { return r == 1+added(xs) },
	"ok: hit": func(r int, xs []int, x int) bool { return r == 1+added(xs)+hit(x) },
}})

var _ = holdsup.Contract(someRoom, holdsup.Spec{Inputs: holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)}, Ensures: holdsup.Rules{
	"none": func(r, x int) bool { return r == 0 },
}})
