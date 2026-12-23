//go:build holdsup

package must

import "holdsup"

var _ = holdsup.Contract(tick[Clock], holdsup.Spec{
	Inputs:   holdsup.Inputs{"c": holdsup.Array(holdsup.Int(0, 1000)), "size": holdsup.Array(holdsup.Int(10, 1000))},
	Requires: holdsup.Rules{"fits": func(c, size Clock) bool { return c[0] < size[0] && c[1] < size[1] }},
	Ensures: holdsup.Rules{
		"units stay below their size": func(r, c, size Clock) bool { return r[0] < size[0] && r[1] < size[1] },
	},
})

var _ = holdsup.Contract(shifted, holdsup.Spec{
	Inputs: holdsup.Inputs{"a": holdsup.Int(0, 9), "b": holdsup.Int(0, 9), "c": holdsup.Int(0, 9), "d": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{
		"ok: the sum":   func(r, a, b, c, d int) bool { return r == a+b+c+d },
		"live, not old": func(r, a, b, c, d int) bool { return r == 4*a+3*b+2*c+d },
	},
})

var _ = holdsup.Contract(pushedInts, holdsup.Spec{
	Inputs: holdsup.Inputs{"a": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{
		"ok: live": func(r, a int) bool { return r == 2*a },
		"old":      func(r, a int) bool { return r == a },
	},
})

var _ = holdsup.Contract(widthHit, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{"ok: three": func(r, x int) bool { return r == 3 }},
})

var _ = holdsup.Contract(roundsHit, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{"ok: three": func(r, x int) bool { return r == 3 }},
})

var _ = holdsup.Contract(widthOfHit, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{
		"ok: three": func(r, x int) bool { return r == 3 },
		"four":      func(r, x int) bool { return r == 4 },
	},
	MayPanic: func(x int) bool { return false },
})

var _ = holdsup.Contract(shl[int], holdsup.Spec{Inputs: holdsup.Inputs{"x": holdsup.Any()}})

var _ = holdsup.Contract(far[int], holdsup.Spec{Inputs: holdsup.Inputs{"xs": holdsup.Array(holdsup.Any()), "x": holdsup.Any()}})

var _ = holdsup.Contract(byZero[int], holdsup.Spec{Inputs: holdsup.Inputs{"x": holdsup.Any()}})

var _ = holdsup.Contract(byZero[float64], holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Float(1, 9)},
	Ensures: holdsup.Rules{"finite": func(r, x float64) bool { return r < 1e300 }},
})

var _ = holdsup.Contract(half[int], holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{
		"ok: nothing": func(r, x int) bool { return r == x },
		"something":   func(r, x int) bool { return r != x },
	},
})

var _ = holdsup.Contract(half[float64], holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Float(0, 9)},
	Ensures: holdsup.Rules{
		"ok: something": func(r, x float64) bool { return r > x },
		"nothing":       func(r, x float64) bool { return r == x },
	},
})

var _ = holdsup.Contract(upTo[int8], holdsup.Spec{
	Inputs: holdsup.Inputs{"n": holdsup.Int[int8](-3, 5)},
	Ensures: holdsup.Rules{
		"ok: small": func(r, n int8) bool { return r <= 10 },
		"smaller":   func(r, n int8) bool { return r < 10 },
	},
})

var _ = holdsup.Contract(lowInt, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{
		"ok: an error": func(r bool, x int) bool { return !r },
		"none":         func(r bool, x int) bool { return r },
	},
})
