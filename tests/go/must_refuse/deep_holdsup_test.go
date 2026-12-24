//go:build holdsup

package must

import "holdsup"

var _ = holdsup.Contract(longSum, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == 1000*x }},
})
