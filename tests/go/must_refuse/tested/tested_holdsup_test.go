//go:build holdsup

package tested

import "github.com/derpx06/holdsup/frontends/go"

var _ = holdsup.Contract(clamp, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true without the test": func(r, x int) bool { return r == x }},
})

var _ = holdsup.Contract(throughOther, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true without the test": func(r, x int) bool { return r == x }},
})

var _ = holdsup.Contract(printed, holdsup.Spec{
	Inputs:  holdsup.Inputs{"l": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true without the test": func(r error, l Level) bool { return r != nil }},
})

var _ = holdsup.Contract(printedLater, holdsup.Spec{
	Inputs:   holdsup.Inputs{"l": holdsup.Int(0, 9)},
	Ensures:  holdsup.Rules{"true without the test": func(r bool, l Level) bool { return r }},
	MayPanic: func(l Level) bool { return l > 3 },
})

var _ = holdsup.Contract(hidden, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true without the test": func(r, x int) bool { return r == x }},
})

var _ = holdsup.Contract(hiddenBelow, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true without the test": func(r, x int) bool { return r == x }},
})

var _ = holdsup.Contract(Outer.Rate, holdsup.Spec{
	Inputs:  holdsup.Inputs{"i": holdsup.Any()},
	Ensures: holdsup.Rules{"true without the test": func(r int, i Outer) bool { return r == i.fee }},
})
