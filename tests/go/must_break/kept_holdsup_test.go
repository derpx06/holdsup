//go:build holdsup

package must

import "github.com/derpx06/holdsup/frontends/go"

var kept = holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)}

var _ = holdsup.Contract(keptLater, holdsup.Spec{Inputs: kept, Ensures: holdsup.Rules{
	"the first k":    func(r, x int) bool { return r == 1 },
	"2":              func(r, x int) bool { return r == 2 },
	"ok: the last k": func(r, x int) bool { return r == 2+hit(x) },
}})

var _ = holdsup.Contract(keptArray, holdsup.Spec{Inputs: kept, Ensures: holdsup.Rules{
	"64":            func(r, x int) bool { return r == 64 },
	"ok: 64 and up": func(r, x int) bool { return r == 64+hit(x) },
}})

var _ = holdsup.Contract(keptTwice, holdsup.Spec{Inputs: kept, Ensures: holdsup.Rules{
	"before":    func(r, x int) bool { return r == 100+2*(x&7) },
	"ok: after": func(r, x int) bool { return r == 102+2*(x&7)+hit(x) },
}})

var _ = holdsup.Contract(keptLoop, holdsup.Spec{Inputs: kept, Ensures: holdsup.Rules{
	"10":     func(r, x int) bool { return r == 10 },
	"ok: 10": func(r, x int) bool { return r == 10*(1+hit(x)) },
}})

var _ = holdsup.Contract(keptAtOnce, holdsup.Spec{Inputs: kept, Ensures: holdsup.Rules{"-1": func(r, x int) bool { return r == -1 }}})

var _ = holdsup.Contract(keptPanic, holdsup.Spec{Inputs: kept})

var _ = holdsup.Contract(keptList, holdsup.Spec{Inputs: kept, Ensures: holdsup.Rules{
	"9":     func(r, x int) bool { return r == 9 },
	"ok: 9": func(r, x int) bool { return r == 9+hit(x) },
}})

var _ = holdsup.Contract(keptSmall, holdsup.Spec{Inputs: holdsup.Inputs{"x": holdsup.Any()}, Ensures: holdsup.Rules{
	"no overflow": func(r, x int8) bool { return int(r) == 2*int(x) },
	"ok: wraps":   func(r, x int8) bool { return r == 2*x },
}})

var _ = holdsup.Contract(keptMakes, holdsup.Spec{Inputs: kept, Ensures: holdsup.Rules{
	"15":     func(r, x int) bool { return r == 15 },
	"ok: 15": func(r, x int) bool { return r == 15+2*hit(x) },
}})

var _ = holdsup.Contract(keptSwaps, holdsup.Spec{Inputs: kept, Ensures: holdsup.Rules{
	"no hit":      func(r, x int) bool { return r == 5*x-2 },
	"ok: in turn": func(r, x int) bool { return r == 5*x-2+hit(x) },
}})

var _ = holdsup.Contract(keptNone, holdsup.Spec{Inputs: kept, Ensures: holdsup.Rules{
	"5":     func(r, x int) bool { return r == 5 },
	"ok: 5": func(r, x int) bool { return r == 5+hit(x) },
}})

var _ = holdsup.Contract(keptNothing, holdsup.Spec{Inputs: kept, Ensures: holdsup.Rules{
	"0": func(r, x int) bool { return r == 0 },
}})
