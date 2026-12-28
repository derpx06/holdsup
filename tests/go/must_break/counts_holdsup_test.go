//go:build holdsup

package must

import "github.com/derpx06/holdsup/frontends/go"

var _ = holdsup.Contract(early, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{"never a quarter": func(r uint32, x int) bool { return r != 1<<29 }},
})

var _ = holdsup.Contract(earlyHere, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{"never a quarter": func(r int32, x int) bool { return r != 25 }},
})

var _ = holdsup.Contract(nested, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{"never moved": func(r, x int) bool { return r != 16 }},
})

var _ = holdsup.Contract(room, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{"never two": func(r, x int) bool { return r != 6 }},
})

var _ = holdsup.Contract(below, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{"never below": func(r bool, x int) bool { return r }},
})

var _ = holdsup.Contract(distant, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{"always -1": func(r, x int) bool { return r == -1 }},
})

var _ = holdsup.Contract(negative, holdsup.Spec{Inputs: holdsup.Inputs{"x": holdsup.Any()}})
