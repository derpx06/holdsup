//go:build holdsup

package must

import (
	"math"

	"github.com/derpx06/holdsup/frontends/go"
)

var _ = holdsup.Contract(minusZero, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{"a zero gets the other sign": func(result, x float64) bool { return x != 0 || 1/x == -1/result }},
})

var _ = holdsup.Contract(builtinMax, holdsup.Spec{
	Inputs: holdsup.Inputs{"a": holdsup.Any(), "b": holdsup.Any()},
	Ensures: holdsup.Rules{
		"NaN always wins":      func(result, a, b float64) bool { return math.IsNaN(result) == (math.IsNaN(a) || math.IsNaN(b)) },
		"the larger zero wins": func(result, a, b float64) bool { return a != 0 || b != 0 || 1/result == max(1/a, 1/b) },
	},
})

var _ = holdsup.Contract(mathMax, holdsup.Spec{
	Inputs:  holdsup.Inputs{"a": holdsup.Any(), "b": holdsup.Any()},
	Ensures: holdsup.Rules{"infinity beats NaN": func(result, a, b float64) bool { return !math.IsInf(a, 1) || math.IsInf(result, 1) }},
})

var _ = holdsup.Contract(roundCents, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Float(-1000, 1000)},
	Ensures: holdsup.Rules{
		"close":                 func(result, x float64) bool { return math.Abs(result-x) <= 0.5 },
		"halves go away from 0": func(result, x float64) bool { return x != 2.5 && x != -2.5 || math.Abs(result) == 3 },
	},
})

var _ = holdsup.Contract(truncated, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{"towards zero": func(result int8, x float64) bool { return math.Abs(float64(result)) <= math.Abs(x) || math.IsNaN(x) }},
})

var _ = holdsup.Contract(toBig, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Whole(-1_000_000_000_000, 1_000_000_000_000)},
	Ensures: holdsup.Rules{"exact for whole numbers": func(result int64, x float64) bool { return float64(result) == x }},
})

var _ = holdsup.Contract(fromInt, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-1<<53, 1<<53)},
	Ensures: holdsup.Rules{"exact up to 2^53": func(result float64, x int64) bool { return int64(result) == x }},
})

var _ = holdsup.Contract(share, holdsup.Spec{
	Inputs: holdsup.Inputs{"part": holdsup.Whole(0, 1000), "whole": holdsup.Whole(0, 1000)},
	Ensures: holdsup.Rules{
		"an error for nothing": func(share float64, err error, part, whole float64) bool { return (err != nil) == (whole == 0) },
		"at most 1":            func(share float64, err error, part, whole float64) bool { return part > whole || share <= 1 },
	},
})

var _ = holdsup.Contract(rootOr, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Float(-100, 100), "other": holdsup.Float(0, 10)},
	Ensures: holdsup.Rules{"never negative": func(result, x, other float64) bool { return result >= 0 }},
})
