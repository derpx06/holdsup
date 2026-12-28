//go:build holdsup

package must

import "github.com/derpx06/holdsup/frontends/go"

var _ = holdsup.Contract(changesLater, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == x+1 }},
})

var _ = holdsup.Contract(changesInLoop, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == x+3 }},
})

var _ = holdsup.Contract(listInside, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == x }},
})

var _ = holdsup.Contract(keptList, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == x }},
})

var _ = holdsup.Contract(counter, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == x+2 }},
})

var _ = holdsup.Contract(composed, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == 2*x+2 }},
})

var _ = holdsup.Contract(ofMethod, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == x-1 }},
})

var _ = holdsup.Contract(ofLibrary, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r float64, x int) bool { return r == 2 }},
})

var _ = holdsup.Contract(callsItself, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(overYield, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == x }},
})

var _ = holdsup.Contract(changedTable, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == x+1 }},
})

var _ = holdsup.Contract(sharesResult, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == x }},
})

var _ = holdsup.Contract(outOfLiteral, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == x }},
})

var _ = holdsup.Contract(sorted, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == min(x, 1) }},
})

var _ = holdsup.Contract(keeps, holdsup.Spec{
	Inputs:  holdsup.Inputs{"xs": holdsup.Slice(holdsup.Int(0, 50), 1, 2)},
	Ensures: holdsup.Rules{"true in Go": func(r func() int, xs []int) bool { return r != nil }},
})

var _ = holdsup.Contract(changedField, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == 1 || x == 7 }},
})

var _ = holdsup.Contract(changedItem, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == x+1 }},
})

var _ = holdsup.Contract(copiedInto, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == x }},
})

var _ = holdsup.Contract(changedResult, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == x }},
})

var _ = holdsup.Contract(writtenLater, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r string, x int) bool { return r == "a" }},
})
