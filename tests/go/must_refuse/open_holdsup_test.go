//go:build holdsup

package must

import "github.com/derpx06/holdsup/frontends/go"

var open = holdsup.Inputs{"k": holdsup.Int(-5, 5), "x": holdsup.Any(), "a": holdsup.Any()}

func outside(k, x int, a [3]int) bool { return k < 1 || k > 2 }

var _ = holdsup.Contract(ordPlus, holdsup.Spec{
	Inputs:   open,
	Requires: holdsup.Rules{"it ends": func(k, x int, a [3]int) bool { return outside(k, x, a) || x != 7654321 }},
	Ensures:  holdsup.Rules{"anything": func(r int, k, x int, a [3]int) bool { return true }},
	MayPanic: func(k, x int, a [3]int) bool { return outside(k, x, a) },
})

var _ = holdsup.Contract(ordDivide, holdsup.Spec{
	Inputs:   open,
	Requires: holdsup.Rules{"it ends": func(k, x int, a [3]int) bool { return outside(k, x, a) || x != 7654321 }},
	Ensures:  holdsup.Rules{"anything": func(r int, k, x int, a [3]int) bool { return true }},
	MayPanic: func(k, x int, a [3]int) bool { return outside(k, x, a) },
})

var _ = holdsup.Contract(ordShift, holdsup.Spec{
	Inputs:   open,
	Requires: holdsup.Rules{"it ends": func(k, x int, a [3]int) bool { return outside(k, x, a) || x != 7654321 }},
	Ensures:  holdsup.Rules{"anything": func(r int, k, x int, a [3]int) bool { return true }},
	MayPanic: func(k, x int, a [3]int) bool { return outside(k, x, a) },
})

var _ = holdsup.Contract(ordArguments, holdsup.Spec{
	Inputs:   open,
	Requires: holdsup.Rules{"it ends": func(k, x int, a [3]int) bool { return outside(k, x, a) || x != 7654321 }},
	Ensures:  holdsup.Rules{"anything": func(r int, k, x int, a [3]int) bool { return true }},
	MayPanic: func(k, x int, a [3]int) bool { return outside(k, x, a) },
})

var _ = holdsup.Contract(ordRow, holdsup.Spec{
	Inputs:   open,
	Requires: holdsup.Rules{"it ends": func(k, x int, a [3]int) bool { return outside(k, x, a) || x != 7654321 }},
	Ensures:  holdsup.Rules{"anything": func(r int, k, x int, a [3]int) bool { return true }},
	MayPanic: func(k, x int, a [3]int) bool { return outside(k, x, a) },
})

var _ = holdsup.Contract(ordCompare, holdsup.Spec{
	Inputs:   open,
	Requires: holdsup.Rules{"it ends": func(k, x int, a [3]int) bool { return outside(k, x, a) || x != 7654321 }},
	Ensures:  holdsup.Rules{"anything": func(r bool, k, x int, a [3]int) bool { return true }},
	MayPanic: func(k, x int, a [3]int) bool { return outside(k, x, a) },
})

var _ = holdsup.Contract(ordFields, holdsup.Spec{
	Inputs:   open,
	Requires: holdsup.Rules{"it ends": func(k, x int, a [3]int) bool { return outside(k, x, a) || x != 7654321 }},
	Ensures:  holdsup.Rules{"anything": func(r int, k, x int, a [3]int) bool { return true }},
	MayPanic: func(k, x int, a [3]int) bool { return outside(k, x, a) },
})

var _ = holdsup.Contract(ordItems, holdsup.Spec{
	Inputs:   open,
	Requires: holdsup.Rules{"it ends": func(k, x int, a [3]int) bool { return outside(k, x, a) || x != 7654321 }},
	Ensures:  holdsup.Rules{"anything": func(r int, k, x int, a [3]int) bool { return true }},
	MayPanic: func(k, x int, a [3]int) bool { return outside(k, x, a) },
})

var _ = holdsup.Contract(ordResults, holdsup.Spec{
	Inputs:   open,
	Requires: holdsup.Rules{"it ends": func(k, x int, a [3]int) bool { return outside(k, x, a) || x != 7654321 }},
	Ensures:  holdsup.Rules{"anything": func(r, s int, k, x int, a [3]int) bool { return true }},
	MayPanic: func(k, x int, a [3]int) bool { return outside(k, x, a) },
})

var _ = holdsup.Contract(ordAppend, holdsup.Spec{
	Inputs:   open,
	Requires: holdsup.Rules{"it ends": func(k, x int, a [3]int) bool { return outside(k, x, a) || x != 7654321 }},
	Ensures:  holdsup.Rules{"anything": func(r int, k, x int, a [3]int) bool { return true }},
	MayPanic: func(k, x int, a [3]int) bool { return outside(k, x, a) },
})

var _ = holdsup.Contract(ordConvert, holdsup.Spec{
	Inputs:   open,
	Requires: holdsup.Rules{"it ends": func(k, x int, a [3]int) bool { return outside(k, x, a) || x != 7654321 }},
	Ensures:  holdsup.Rules{"anything": func(r int, k, x int, a [3]int) bool { return true }},
	MayPanic: func(k, x int, a [3]int) bool { return outside(k, x, a) },
})

var _ = holdsup.Contract(ordChange, holdsup.Spec{
	Inputs:   open,
	Requires: holdsup.Rules{"it ends": func(k, x int, a [3]int) bool { return outside(k, x, a) || x != 7654321 }},
	Ensures:  holdsup.Rules{"anything": func(r int, k, x int, a [3]int) bool { return true }},
	MayPanic: func(k, x int, a [3]int) bool { return outside(k, x, a) },
})

var _ = holdsup.Contract(ordPlace, holdsup.Spec{
	Inputs:   open,
	Requires: holdsup.Rules{"it ends": func(k, x int, a [3]int) bool { return outside(k, x, a) || x != 7654321 }},
	Ensures:  holdsup.Rules{"anything": func(r int, k, x int, a [3]int) bool { return true }},
	MayPanic: func(k, x int, a [3]int) bool { return outside(k, x, a) },
})

var _ = holdsup.Contract(ordMin, holdsup.Spec{
	Inputs:   open,
	Requires: holdsup.Rules{"it ends": func(k, x int, a [3]int) bool { return outside(k, x, a) || x != 7654321 }},
	Ensures:  holdsup.Rules{"anything": func(r int, k, x int, a [3]int) bool { return true }},
	MayPanic: func(k, x int, a [3]int) bool { return outside(k, x, a) },
})

var _ = holdsup.Contract(ordPlaces, holdsup.Spec{
	Inputs:   open,
	Requires: holdsup.Rules{"it ends": func(k, x int, a [3]int) bool { return outside(k, x, a) || x != 7654321 }},
	Ensures:  holdsup.Rules{"anything": func(r int, k, x int, a [3]int) bool { return true }},
	MayPanic: func(k, x int, a [3]int) bool { return outside(k, x, a) },
})

var _ = holdsup.Contract(ordCalled, holdsup.Spec{
	Inputs:   open,
	Requires: holdsup.Rules{"it ends": func(k, x int, a [3]int) bool { return outside(k, x, a) || x != 7654321 }},
	Ensures:  holdsup.Rules{"anything": func(r int, k, x int, a [3]int) bool { return true }},
	MayPanic: func(k, x int, a [3]int) bool { return outside(k, x, a) },
})
