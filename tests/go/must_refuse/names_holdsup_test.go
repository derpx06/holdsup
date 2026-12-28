//go:build holdsup

package must

import "github.com/derpx06/holdsup/frontends/go"

var _ = holdsup.Contract(linked, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{"false in Go": func(result error, x int) bool { return result != nil }},
})

var _ = holdsup.Contract(changedByTest, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{"false in Go": func(result error, x int) bool { return result != nil }},
})
