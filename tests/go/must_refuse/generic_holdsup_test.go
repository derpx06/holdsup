//go:build holdsup

package must

import "github.com/derpx06/holdsup/frontends/go"

var _ = holdsup.Contract(checkLevel, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{"an error": func(r bool, x int) bool { return r }},
})

var _ = holdsup.Contract(stopLevel, holdsup.Spec{
	Inputs:   holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures:  holdsup.Rules{"zero": func(r, x int) bool { return r == 0 }},
	MayPanic: func(x int) bool { return hit(x) > 0 },
})

var _ = holdsup.Contract(withinInt, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"the same": func(r, x int) bool { return r == x }},
})

var _ = holdsup.Contract(nestedInt, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"the same": func(r, x int) bool { return r == x }},
})
