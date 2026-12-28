//go:build holdsup

package types

import "github.com/derpx06/holdsup/frontends/go"

var _ = holdsup.Contract(next, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{"true without the test": func(r, x Small) bool { return r != 0 || x == -1 }},
})
