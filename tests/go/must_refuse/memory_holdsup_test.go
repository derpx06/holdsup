//go:build holdsup

package must

import "github.com/derpx06/holdsup/frontends/go"

var _ = holdsup.Contract(tiles, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(roomForMany, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(empty, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})
