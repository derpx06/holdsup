//go:build holdsup

package must

import "github.com/derpx06/holdsup/frontends/go"

var _ = holdsup.Contract(waits, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{"small": func(r, x int) bool { return r < 3 }},
})

var _ = holdsup.Contract(waitsForKey, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{"small": func(r, x int) bool { return r < 3 }},
})

var _ = holdsup.Contract(waitsBlank, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{"small": func(r, x int) bool { return r < 3 }},
})

var _ = holdsup.Contract(waitsForAll, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{"small": func(r, x int) bool { return r < 3 }},
})

var _ = holdsup.Contract(waitsInside, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{"small": func(r, x int) bool { return r < 3 }},
})

var _ = holdsup.Contract(kept2, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{"small": func(r, x int) bool { return r < 3 }},
})

var _ = holdsup.Contract(misread, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{"1 for a negative one": func(r, x int) bool { return (r == 1) == (x < 0) }},
})

var _ = holdsup.Contract(misreadLater, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{"1 for a negative one": func(r, x int) bool { return (r == 1) == (x < 0) }},
})
