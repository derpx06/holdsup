//go:build holdsup

package must

import "github.com/derpx06/holdsup/frontends/go"

var _ = holdsup.Contract(tident, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true in Go": func(result, x int) bool { return result == 9 }},
})

var _ = holdsup.Contract(tloopprev, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true in Go": func(result, x int) bool { return result == 6 }},
})

var _ = holdsup.Contract(tescape, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true in Go": func(result, x int) bool { return result == 2 }},
})

var _ = holdsup.Contract(tpart, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"without the second name": func(result, x int) bool { return result == 0 }},
})

var _ = holdsup.Contract(trows, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true in Go": func(result, x int) bool { return result == 5 }},
})

var _ = holdsup.Contract(tvariadicalias, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true in Go": func(result, x int) bool { return result == 9 }},
})

var _ = holdsup.Contract(tstructs, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true in Go": func(result, x int) bool { return result == 5 }},
})

var _ = holdsup.Contract(tlateralias, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true in Go": func(result, x int) bool { return result == 2 }},
})

var _ = holdsup.Contract(tarr, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true in Go": func(result, x int) bool { return result == 9 }},
})

var _ = holdsup.Contract(twindowself, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true in Go": func(result, x int) bool { return result == 3 }},
})
