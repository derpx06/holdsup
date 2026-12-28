//go:build holdsup

package must

import "github.com/derpx06/holdsup/frontends/go"

var _ = holdsup.Contract(withSteps[int], holdsup.Spec{
	Inputs: holdsup.Inputs{"start": holdsup.Int(-5, 5), "end": holdsup.Int(-5, 5), "step": holdsup.Int(-3, 3)},
	Ensures: holdsup.Rules{
		"starts at the start": func(r []int, start, end, step int) bool { return len(r) == 0 || r[0] == start },
		"empty without a way": func(r []int, start, end, step int) bool {
			return step != 0 && (step > 0) == (start < end) || len(r) == 0
		},
	},
})

var _ = holdsup.Contract(fromMap, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, x int) bool { return result == 2 || x != 1 },
	},
})

var _ = holdsup.Contract(closure, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, x int) bool { return result == x+1 },
	},
})

var _ = holdsup.Contract(daysBefore, holdsup.Spec{
	Inputs: holdsup.Inputs{"month": holdsup.Int(1, 12)},
	Ensures: holdsup.Rules{
		"within a year": func(n, month int) bool { return n >= 0 && n <= 334 },
		"about 30 each": func(n, month int) bool { return n >= 29*(month-1) && n <= 31*(month-1) },
	},
})

var _ = holdsup.Contract(shipping, holdsup.Spec{
	Inputs: holdsup.Inputs{"zone": holdsup.OneOf("eu", "us", "asia", ""), "kilos": holdsup.Int(0, 1000)},
	Ensures: holdsup.Rules{
		"at least the lowest rate": func(r int, zone string, kilos int) bool { return r >= 5*kilos },
		"the rate for the eu":      func(r int, zone string, kilos int) bool { return zone != "eu" || r == 5*kilos },
	},
})
