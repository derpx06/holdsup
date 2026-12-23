//go:build holdsup

package must

import "holdsup"

var _ = holdsup.Contract(sIndex, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{"false in Go": func(result int, x int) bool { return result == 1 }},
})

var _ = holdsup.Contract(sArray, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{"false in Go": func(result int, x int) bool { return result == 1 }},
})

var _ = holdsup.Contract(sField, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{"false in Go": func(result int, x int) bool { return result == 1 }},
})

var _ = holdsup.Contract(sKeyed, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{"false in Go": func(result int, x int) bool { return result == 1 }},
})

var _ = holdsup.Contract(sAppend, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{"false in Go": func(result int, x int) bool { return result == 1 }},
})

var _ = holdsup.Contract(sCopy, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{"false in Go": func(result int, x int) bool { return result == 1 }},
})

var _ = holdsup.Contract(sWindow, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{"false in Go": func(result int, x int) bool { return result == 1 }},
})

var _ = holdsup.Contract(sRange, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{"false in Go": func(result int, x int) bool { return result == 3 }},
})

var _ = holdsup.Contract(sRow, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{"false in Go": func(result int, x int) bool { return result == 2 }},
})

var _ = holdsup.Contract(sCall, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{"false in Go": func(result int, x int) bool { return result == 1 }},
})

var _ = holdsup.Contract(sSwitch, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{"false in Go": func(result int, x int) bool { return result == 1 }},
})

var _ = holdsup.Contract(sReplaced, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{"false in Go": func(result int, x int) bool { return result == 1+hit(x) }},
})

var _ = holdsup.Contract(sReplacedByCall, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{"false in Go": func(result int, x int) bool { return result == 1+hit(x) }},
})

var _ = holdsup.Contract(badText, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{"true in Go": func(result bool, x int) bool { return result || hit(x) == 1 }},
})
