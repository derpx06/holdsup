//go:build holdsup

package must

import "holdsup"

var _ = holdsup.Contract(keptChanges, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == x }},
})

var _ = holdsup.Contract(keptItem, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == x }},
})

var _ = holdsup.Contract(keptGrows, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == 2 }},
})

var _ = holdsup.Contract(keptShares, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == x }},
})

var _ = holdsup.Contract(keptOther, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r > x }},
})

var _ = holdsup.Contract(keptCalls, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(keptPassed, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == x+1 }},
})

var _ = holdsup.Contract(keptAddress, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == x }},
})

var _ = holdsup.Contract(keptGiven, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == x }},
})

var _ = holdsup.Contract(keptInStruct, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == x }},
})

var _ = holdsup.Contract(keptInner, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == x }},
})

var _ = holdsup.Contract(keptAtOnce, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == x }},
})

var _ = holdsup.Contract(keptDeferred, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == x }},
})

var _ = holdsup.Contract(keptWritten, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == x }},
})
