//go:build holdsup

package must

import "github.com/derpx06/holdsup/frontends/go"

var anyX = holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)}

var _ = holdsup.Contract(tierItem, holdsup.Spec{Inputs: anyX, Ensures: holdsup.Rules{
	"an entry left out is zero": func(r, x int) bool { return r == [4]int{0, 100, 0, 1000}[x&3] },
	"ok: the same table":        func(r, x int) bool { return r == [4]int{0, 100, 0, 1000}[x&3]-3*hit(x) },
}})

var _ = holdsup.Contract(tierLoop, holdsup.Spec{Inputs: anyX, Ensures: holdsup.Rules{
	"never seven": func(r, x int) bool { return r != 7 },
	"ok: the sum": func(r, x int) bool {
		return x < 100 && r == 5 || x >= 100 && x < 1000 && r == 19 || x >= 1000 && r == 7
	},
}})

var _ = holdsup.Contract(bonusOf, holdsup.Spec{Inputs: anyX, Ensures: holdsup.Rules{
	"only one":     func(r, x int) bool { return r == 0 || x == 1 },
	"ok: only two": func(r, x int) bool { return r == 0 || x == 1 && r == 10 || x == 7654321 && r == 99 },
}})

var _ = holdsup.Contract(bonusHas, holdsup.Spec{Inputs: anyX, Ensures: holdsup.Rules{
	"a zero is there":        func(r, x int) bool { return r != 0 },
	"ok: only what is there": func(r, x int) bool { return (r == -1) == (x != 1 && x != 6 && x != 7654326) },
}})

var _ = holdsup.Contract(bonusZero, holdsup.Spec{Inputs: anyX, Ensures: holdsup.Rules{
	"zero is not there": func(r bool, x int) bool { return !r },
}})

var _ = holdsup.Contract(gridEnd, holdsup.Spec{Inputs: anyX, Ensures: holdsup.Rules{
	"ok: three": func(r, x int) bool { return r == 3 },
}})

var _ = holdsup.Contract(tierName, holdsup.Spec{Inputs: anyX, Ensures: holdsup.Rules{
	"no odd one": func(r string, x int) bool { return r != "odd" },
	"ok: the names": func(r string, x int) bool {
		return (r == "low") == (x&15 == 5) && (r == "") == (x&15 != 5 && x&15 != 6)
	},
}})

var _ = holdsup.Contract(weightOf, holdsup.Spec{Inputs: holdsup.Inputs{"x": holdsup.Any()}, Ensures: holdsup.Rules{
	"nothing there":    func(r int, x float64) bool { return r == 2 },
	"0.1 is not there": func(r int, x float64) bool { return r <= 3 },
	"ok: -0 is there":  func(r int, x float64) bool { return x != 0 || r == 3 },
	"ok: NaN never is": func(r int, x float64) bool { return x == x || r == 2 },
}})

var _ = holdsup.Contract(bonusHere, holdsup.Spec{Inputs: anyX, Ensures: holdsup.Rules{
	"small means small": func(r, x int) bool { return r == 0 || x <= 3 },
	"ok: a wrapped key": func(r, x int) bool { return (r == 0) == (int8(x) < 1 || int8(x) > 3) },
}})

var _ = holdsup.Contract(bonusCut, holdsup.Spec{Inputs: holdsup.Inputs{"xs": few}, Ensures: holdsup.Rules{
	"cuts one":      func(r int, xs []int) bool { return r < len(xs) },
	"ok: cuts none": func(r int, xs []int) bool { return r == len(xs) },
}})

var _ = holdsup.Contract(tierMethod, holdsup.Spec{Inputs: anyX, Ensures: holdsup.Rules{
	"no hit":      func(r, x int) bool { return r == [4]int{11, 115, 1, 995}[x&3] },
	"ok: exactly": func(r, x int) bool { return r == [4]int{11, 115, 1, 995}[x&3]+2*hit(x) },
}})

var _ = holdsup.Contract(tierExpression, holdsup.Spec{Inputs: anyX, Ensures: holdsup.Rules{
	"no hit":      func(r, x int) bool { return r == 100+x },
	"ok: exactly": func(r, x int) bool { return r == 100+x+7*hit(x) },
}})

var _ = holdsup.Contract(pairExpression, holdsup.Spec{Inputs: anyX, Ensures: holdsup.Rules{
	"no hit":      func(r, x int) bool { return r == x-1 },
	"ok: exactly": func(r, x int) bool { return r == x-1+hit(x) },
}})
