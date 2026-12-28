//go:build holdsup

package must

import "github.com/derpx06/holdsup/frontends/go"

var _ = holdsup.Contract(hitWithin, holdsup.Spec{Inputs: holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)}, Ensures: holdsup.Rules{
	"never 7": func(r, x int) bool { return r != 7 },
	"ok: all": func(r, x int) bool {
		return r == 0 && x < 0 || r == 3 && 0 <= x && x <= 5 || r == 2 && x > 5 && x != 7654321 || r == 7 && x == 7654321
	},
}})

var _ = holdsup.Contract(hitInLoop, holdsup.Spec{Inputs: anyX, Ensures: holdsup.Rules{
	"always 10":   func(r, x int) bool { return r%100 >= 10 },
	"ok: without": func(r, x int) bool { return x == 7654321 || r == 1014 && x != 1 || r == 1114 && x == 1 },
}})

var _ = holdsup.Contract(hitTag, holdsup.Spec{Inputs: holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)}, Ensures: holdsup.Rules{
	"always 1": func(r, x int) bool { return r == 1 },
	"ok: or 2": func(r, x int) bool { return r == 1 || r == 2 && x == 7654321 },
}})

var _ = holdsup.Contract(spreads, holdsup.Spec{Inputs: anyX, Ensures: holdsup.Rules{
	"no hit":  func(r, x int) bool { return r == x+1 },
	"ok: hit": func(r, x int) bool { return r == x+1-hit(x) },
}})

var _ = holdsup.Contract(spreadsMore, holdsup.Spec{Inputs: anyX, Ensures: holdsup.Rules{
	"no hit":  func(r, x int) bool { return r == x+1 },
	"ok: hit": func(r, x int) bool { return r == x+1+2*hit(x) },
}})

var _ = holdsup.Contract(spreadsMethod, holdsup.Spec{Inputs: anyX, Ensures: holdsup.Rules{
	"no hit":  func(r, x int) bool { return r == (x&1)*100+(x&7+1)*10 },
	"ok: hit": func(r, x int) bool { return r == (x&1)*100+(x&7+1)*10+hit(x) },
}})

var _ = holdsup.Contract(tail, holdsup.Spec{Inputs: anyX, Ensures: holdsup.Rules{
	"no hit":  func(r, x int) bool { return r == 13 },
	"ok: hit": func(r, x int) bool { return r == 13+hit(x) },
}})

var _ = holdsup.Contract(moved, holdsup.Spec{Inputs: anyX, Ensures: holdsup.Rules{
	"overlaps": func(r, x int) bool { return r == 1111 },
	"ok: 1233": func(r, x int) bool { return r == 1233 },
}})

var _ = holdsup.Contract(textLength, holdsup.Spec{Inputs: holdsup.Inputs{"on": holdsup.Any()}, Ensures: holdsup.Rules{
	"letters":   func(r int, on bool) bool { return r == 4 || r == 1 },
	"ok: bytes": func(r int, on bool) bool { return r == 4 && !on || r == 2 && on },
}})

var _ = holdsup.Contract(textEmpty, holdsup.Spec{Inputs: holdsup.Inputs{"s": holdsup.OneOf("", "a", "bc")}, Ensures: holdsup.Rules{
	"never":     func(r bool, s string) bool { return !r },
	"ok: empty": func(r bool, s string) bool { return r == (s == "") },
	"ok: size":  func(r bool, s string) bool { return r || len(s) == 1 || len(s) == 2 },
}})

var _ = holdsup.Contract(notNil, holdsup.Spec{Inputs: holdsup.Inputs{"xs": holdsup.Slice(holdsup.Any(), 1, 3)}, Ensures: holdsup.Rules{
	"nil":         func(r bool, xs []int) bool { return r },
	"ok: not nil": func(r bool, xs []int) bool { return !r },
	"ok: bare": func(r bool, xs []int) (ok bool) {
		ok = !r
		return
	},
	"bare": func(r bool, xs []int) (ok bool) { return },
}})

var _ = holdsup.Contract(cloned, holdsup.Spec{Inputs: holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)}, Ensures: holdsup.Rules{
	"the same": func(r, x int) bool { return r == x },
	"ok: hit":  func(r, x int) bool { return r == x+hit(x) },
}})

var _ = holdsup.Contract(overlaps, holdsup.Spec{Inputs: holdsup.Inputs{"x": holdsup.Int(0, 9)}, Ensures: holdsup.Rules{
	"moved twice": func(r, x int) bool { return r != 2377 },
	"ok: 23xx":    func(r, x int) bool { return r == 2300+x*11 },
}})
