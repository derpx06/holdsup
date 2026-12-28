//go:build holdsup

package one

import "github.com/derpx06/holdsup/frontends/go"

var _ = holdsup.Contract(bonus, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{
		"ok: never one": func(result, x int) bool { return result == 0 },
		"always one":    func(result, x int) bool { return result == 1 },
	},
})
