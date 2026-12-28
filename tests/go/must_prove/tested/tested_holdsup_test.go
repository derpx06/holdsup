//go:build holdsup

package tested

import "github.com/derpx06/holdsup/frontends/go"

var _ = holdsup.Contract(left, holdsup.Spec{
	Inputs:  holdsup.Inputs{"a": holdsup.Struct(holdsup.Fields{"Balance": holdsup.Int(0, 100)}), "x": holdsup.Int(0, 100)},
	Ensures: holdsup.Rules{"never below zero": func(r int, a Account, x int) bool { return r >= 0 }},
})

var _ = holdsup.Contract(grade, holdsup.Spec{
	Inputs:  holdsup.Inputs{"l": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"double": func(r int, l Level) bool { return r == int(l+l) }},
})

var _ = holdsup.Contract(label, holdsup.Spec{
	Inputs:  holdsup.Inputs{"m": holdsup.Any()},
	Ensures: holdsup.Rules{"always": func(r error, m Mark) bool { return r != nil }},
})

var _ = holdsup.Contract(withOwn, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"one more": func(r, x int) bool { return r == x+1 }},
})

var _ = holdsup.Contract(capped, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{"limit": func(r, x int) bool { return r <= 100 }},
})
