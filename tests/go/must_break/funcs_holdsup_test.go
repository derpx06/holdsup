//go:build holdsup

package must

import "github.com/derpx06/holdsup/frontends/go"

var _ = holdsup.Contract(oneOf, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{
		"always one more":    func(result, x int) bool { return result == 6 },
		"ok: one of the two": func(result, x int) bool { return result == 6 || result == 4 },
	},
})

var _ = holdsup.Contract(nobody, holdsup.Spec{Inputs: holdsup.Inputs{"x": holdsup.Any()}})

var _ = holdsup.Contract(missing, holdsup.Spec{
	Inputs:  holdsup.Inputs{"name": holdsup.OneOf("up", "same", "down"), "x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"never the same": func(result int, name string, x int) bool { return result != x }},
})

var _ = holdsup.Contract(above, holdsup.Spec{
	Inputs:  holdsup.Inputs{"xs": holdsup.Slice(holdsup.Int(0, 9), 1, 3), "least": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"with the least": func(result int, xs []int, least int) bool { return xs[0] < least || result > 0 }},
})

var _ = holdsup.Contract(both, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{"never above": func(result, x int) bool { return result <= 0 }},
})

var _ = holdsup.Contract(inTurn, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-100, 100)},
	Ensures: holdsup.Rules{"never 9": func(result, x int) bool { return result != 9 }},
})
