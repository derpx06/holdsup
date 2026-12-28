//go:build holdsup

package latest

import "github.com/derpx06/holdsup/frontends/go"

var c = holdsup.Inputs{"c": holdsup.Int(0, 1_000_000)}

var _ = holdsup.Contract(line, holdsup.Spec{Inputs: c, Ensures: holdsup.Rules{
	"all of it": func(r Line, c int64) bool { return r == Line{Money{c}, Fee{0, c / 10}, 1} },
}})

var _ = holdsup.Contract(plus, holdsup.Spec{Inputs: c, Ensures: holdsup.Rules{"both": func(r, c int64) bool { return r == 2*c+7 }}})

var _ = holdsup.Contract(Line.Plus[int8], holdsup.Spec{
	Inputs:  holdsup.Inputs{"m": holdsup.Struct(holdsup.Fields{"Money": holdsup.Struct(holdsup.Fields{"Cents": holdsup.Int(0, 99)}), "Fee": holdsup.Any(), "Qty": holdsup.Any()}), "k": holdsup.Any()},
	Ensures: holdsup.Rules{"small": func(r int64, m Line, k int8) bool { return r == m.Cents+int64(k) && r < 300 }},
})

var _ = holdsup.Contract(corner, holdsup.Spec{Inputs: holdsup.Inputs{"x": holdsup.Any()}, Ensures: holdsup.Rules{"same": func(r, x int8) bool { return r == x }}})

var _ = holdsup.Contract(passed, holdsup.Spec{Inputs: holdsup.Inputs{"x": holdsup.Int(0, 9)}, Ensures: holdsup.Rules{"true in Go": func(r int, x int) bool { return r == x }}})
