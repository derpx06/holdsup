//go:build holdsup

package must

import "github.com/derpx06/holdsup/frontends/go"

var _ = holdsup.Contract(tRaised, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"1": func(r, x int) bool { return r == 1 }},
})

var _ = holdsup.Contract(tPointed, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"1": func(r, x int) bool { return r == 1 }},
})

var _ = holdsup.Contract(tSliced, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"1": func(r, x int) bool { return r == 1 }},
})

var _ = holdsup.Contract(tShared, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"1": func(r, x int) bool { return r == 1 }},
})

var _ = holdsup.Contract(tFilled, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"1": func(r, x int) bool { return r == 1 }},
})

var _ = holdsup.Contract(tCleared, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"1": func(r, x int) bool { return r == 1 }},
})

var _ = holdsup.Contract(tGiven, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"1": func(r, x int) bool { return r == 1 }},
})

var _ = holdsup.Contract(tRanged, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"1": func(r, x int) bool { return r == 1 }},
})

var _ = holdsup.Contract(tCounted, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"1": func(r, x int) bool { return r == 1 }},
})

var _ = holdsup.Contract(tInTest, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"1": func(r, x int) bool { return r == 1 }},
})

var _ = holdsup.Contract(tWorked, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"1": func(r, x int) bool { return r == 1 }},
})

var _ = holdsup.Contract(tInside, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"1": func(r, x int) bool { return r == 1 }},
})

var _ = holdsup.Contract(tCaptured, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"1": func(r, x int) bool { return r == 1 }},
})

var _ = holdsup.Contract(tDoubled, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"1": func(r, x int) bool { return r == 1 }},
})

var _ = holdsup.Contract(tHidden, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"1": func(r, x int) bool { return r == 1 }},
})

var _ = holdsup.Contract(tPlain, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"1": func(r, x int) bool { return r == 1 }},
})

var _ = holdsup.Contract(tLocal, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"1": func(r, x int) bool { return r == 1 }},
})

var _ = holdsup.Contract(tSecond, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"1": func(r, x int) bool { return r == 1 }},
})

var _ = holdsup.Contract(tAgain, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"1": func(r, x int) bool { return r == 1 }},
})

var _ = holdsup.Contract(tLoop, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"1": func(r, x int) bool { return r == 1 }},
})

var _ = holdsup.Contract(tClosure, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"1": func(r, x int) bool { return r == 1 }},
})

var _ = holdsup.Contract(tParam, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"1": func(r, x int) bool { return r == 1 }},
})

var _ = holdsup.Contract(tMeasured, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"1": func(r, x int) bool { return r == 1 }},
})

var _ = holdsup.Contract(tLowered, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"1": func(r, x int) bool { return r == 1 }},
})

var _ = holdsup.Contract(tWrecked, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"1": func(r, x int) bool { return r == 1 }},
})

var _ = holdsup.Contract(tWreckedBy, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"1": func(r, x int) bool { return r == 1 }},
})
