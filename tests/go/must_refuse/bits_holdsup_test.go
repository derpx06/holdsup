//go:build holdsup

package must

import "github.com/derpx06/holdsup/frontends/go"

var _ = holdsup.Contract(carryTwo, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any(), "y": holdsup.Any(), "c": holdsup.Int[uint64](0, 2)},
	Ensures: holdsup.Rules{"the sum": func(r, x, y, c uint64) bool { return r == x+y+c }},
})

var _ = holdsup.Contract(borrowTwo, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any(), "y": holdsup.Any(), "c": holdsup.Int[uint32](0, 2)},
	Ensures: holdsup.Rules{"the difference": func(r, x, y, c uint32) bool { return r == x-y-c }},
})

var _ = holdsup.Contract(divide, holdsup.Spec{
	Inputs:  holdsup.Inputs{"hi": holdsup.Any(), "lo": holdsup.Any(), "y": holdsup.Int[uint64](1, 9)},
	Ensures: holdsup.Rules{"below y": func(r, hi, lo, y uint64) bool { return r < y }},
})
