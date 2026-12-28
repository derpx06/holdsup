//go:build holdsup

package linked

import "github.com/derpx06/holdsup/frontends/go"

var _ = holdsup.Contract(rate, holdsup.Spec{
	Inputs:  holdsup.Inputs{"i": holdsup.Int(0, 2)},
	Ensures: holdsup.Rules{"true before the change": func(r, i int) bool { return r > 0 }},
})
