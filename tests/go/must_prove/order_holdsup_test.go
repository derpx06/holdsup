//go:build holdsup

package must

import "github.com/derpx06/holdsup/frontends/go"

var _ = holdsup.Contract(tselfapp, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"like Go": func(result, x int) bool { return result == 264 }},
})

var _ = holdsup.Contract(tpairassign, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"like Go": func(result, x int) bool { return result == 72 }},
})

var _ = holdsup.Contract(tpairassign2, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"like Go": func(result, x int) bool { return result == 460 }},
})

var _ = holdsup.Contract(trangearr, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"like Go": func(result, x int) bool { return result == 14 }},
})

var _ = holdsup.Contract(trangeassign, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"like Go": func(result, x int) bool { return result == 15 }},
})

var _ = holdsup.Contract(trangeintassign, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"like Go": func(result, x int) bool { return result == 103 }},
})

var _ = holdsup.Contract(trangeempty, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"like Go": func(result, x int) bool { return result == 7 }},
})

var _ = holdsup.Contract(tincidx, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"like Go": func(result, x int) bool { return result == 8 }},
})

var _ = holdsup.Contract(tnilfresh, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"like Go": func(result, x int) bool { return result == 22 }},
})

var _ = holdsup.Contract(tzeroeach, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"like Go": func(result, x int) bool { return result == 3 }},
})

var _ = holdsup.Contract(tcont, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"like Go": func(result, x int) bool { return result == 4 }},
})

var _ = holdsup.Contract(tswbreak, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"like Go": func(result, x int) bool { return result == 13 }},
})

var _ = holdsup.Contract(tconstshift, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"like Go": func(result, x int) bool { return result == 1 }},
})

var _ = holdsup.Contract(tconstshift2, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"like Go": func(result, x int) bool { return result == 1 }},
})

var _ = holdsup.Contract(tconstbig, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"like Go": func(result, x int) bool { return result == 4 }},
})

var _ = holdsup.Contract(tu8, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"like Go": func(result, x int) bool { return result == -167 }},
})

var _ = holdsup.Contract(tarrparam, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"like Go": func(result, x int) bool { return result == 12 }},
})

var _ = holdsup.Contract(tembed, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"like Go": func(result, x int) bool { return result == 48 }},
})

var _ = holdsup.Contract(tmulti, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"like Go": func(result, x int) bool { return result == 35 }},
})

var _ = holdsup.Contract(terrshadow, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"like Go": func(result, x int) bool { return result == 2 }},
})

var _ = holdsup.Contract(tmethod, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"like Go": func(result, x int) bool { return result == 162 }},
})
