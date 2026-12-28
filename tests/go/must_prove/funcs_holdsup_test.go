//go:build holdsup

package must

import (
	"strconv"
	"strings"

	"github.com/derpx06/holdsup/frontends/go"
)

var _ = holdsup.Contract(chosen, holdsup.Spec{
	Inputs: holdsup.Inputs{"kind": holdsup.OneOf("half", "double"), "x": holdsup.Int(-1000, 1000)},
	Ensures: holdsup.Rules{
		"as asked": func(result int, kind string, x int) bool {
			return kind == "half" && result == x/2 || kind == "double" && result == x+x
		},
	},
})

var _ = holdsup.Contract(fromSwitch, holdsup.Spec{
	Inputs: holdsup.Inputs{"level": holdsup.Int(0, 20), "cents": holdsup.Int(0, 1_000_000)},
	Ensures: holdsup.Rules{
		"never above the price": func(result, level, cents int) bool { return 0 <= result && result <= cents },
		"nothing off at 0":      func(result, level, cents int) bool { return level != 0 || result == cents },
		"the third level":       func(result, level, cents int) bool { return level != 2 || result == cents-cents/2 },
	},
})

var _ = holdsup.Contract(calculate, holdsup.Spec{
	Inputs: holdsup.Inputs{"sign": holdsup.OneOf("+", "-", "max", "?"), "a": holdsup.Int(-1000, 1000), "b": holdsup.Int(-1000, 1000)},
	Ensures: holdsup.Rules{
		"sums":            func(n int, ok bool, sign string, a, b int) bool { return sign != "+" || n == a+b },
		"the larger":      func(n int, ok bool, sign string, a, b int) bool { return sign != "max" || n >= a && n >= b },
		"known operators": func(n int, ok bool, sign string, a, b int) bool { return ok == (sign != "?") },
	},
})

var _ = holdsup.Contract(problem, holdsup.Spec{
	Inputs: holdsup.Inputs{"age": holdsup.Int(-10, 200)},
	Ensures: holdsup.Rules{
		"fine in between": func(result string, age int) bool { return (result == "") == (age >= 18 && age <= 120) },
		"the first one":   func(result string, age int) bool { return age >= 18 || result == "too young" },
	},
})

var _ = holdsup.Contract(atLeast, holdsup.Spec{
	Inputs: holdsup.Inputs{"xs": holdsup.Slice(holdsup.Int(0, 100), 0, 4), "least": holdsup.Int(0, 100)},
	Ensures: holdsup.Rules{
		"nothing below": func(result []int, xs []int, least int) bool { return len(result) == 0 || result[0] >= least },
		"all for 0":     func(result []int, xs []int, least int) bool { return least != 0 || len(result) == len(xs) },
	},
})

var _ = holdsup.Contract(labels, holdsup.Spec{
	Inputs: holdsup.Inputs{"xs": holdsup.Slice(holdsup.Int(0, 99), 0, 3)},
	Ensures: holdsup.Rules{
		"one alone":           func(result string, xs []int) bool { return len(xs) != 1 || result == strconv.Itoa(xs[0]) },
		"a slash for several": func(result string, xs []int) bool { return strings.Contains(result, "/") == (len(xs) > 1) },
	},
})

var _ = holdsup.Contract(position, holdsup.Spec{
	Inputs: holdsup.Inputs{"xs": holdsup.Slice(holdsup.Int(0, 100), 0, 4), "least": holdsup.Int(0, 100)},
	Ensures: holdsup.Rules{
		"large enough": func(result int, xs []int, least int) bool { return result == -1 || xs[result] >= least },
	},
})

var _ = holdsup.Contract(steps, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-1000, 1000)},
	Ensures: holdsup.Rules{"twice": func(result, x int) bool { return result == 2*x }},
})

var _ = holdsup.Contract(added, holdsup.Spec{
	Inputs:  holdsup.Inputs{"n": holdsup.Int(-1000, 1000), "x": holdsup.Int(-1000, 1000)},
	Ensures: holdsup.Rules{"the sum": func(result, n, x int) bool { return result == n+x }},
})

var _ = holdsup.Contract(optional, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-1000, 1000)},
	Ensures: holdsup.Rules{"three times": func(result, x int) bool { return result == 3*x }},
})

var _ = holdsup.Contract(variadic, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 1000)},
	Ensures: holdsup.Rules{"a sum or a count": func(result, x int) bool { return result == 3*x || x > 5 && result == 3 }},
})

var _ = holdsup.Contract(functionValue, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, x int) bool { return result == x+1 },
	},
})

var _ = holdsup.Contract(keptOther, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r > x }},
})

var _ = holdsup.Contract(keptPassed, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == x+1 }},
})

var _ = holdsup.Contract(libAny, holdsup.Spec{Inputs: holdsup.Inputs{"x": holdsup.Int(2, 9)}, Ensures: holdsup.Rules{"true in Go": func(r bool, x int) bool { return r }}})
