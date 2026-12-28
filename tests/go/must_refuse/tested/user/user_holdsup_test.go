//go:build holdsup

package user

import "github.com/derpx06/holdsup/frontends/go"

var _ = holdsup.Contract(Bill, holdsup.Spec{
	Inputs:  holdsup.Inputs{"cents": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true without the test": func(r, cents int) bool { return r == cents }},
})
