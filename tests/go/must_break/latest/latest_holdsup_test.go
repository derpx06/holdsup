//go:build holdsup

package latest

import "github.com/derpx06/holdsup/frontends/go"

var id = holdsup.Inputs{"id": holdsup.Int(0, 10_000_000)}
var x = holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)}

var _ = holdsup.Contract(frozen, holdsup.Spec{Inputs: id, Ensures: holdsup.Rules{
	"never":        func(r bool, id int) bool { return !r },
	"ok: only one": func(r bool, id int) bool { return r == (id == 7654321) },
}})

var _ = holdsup.Contract(perDay, holdsup.Spec{Inputs: id})

var _ = holdsup.Contract(constant, holdsup.Spec{Inputs: id, Ensures: holdsup.Rules{
	"never":      func(r bool, id int) bool { return !r },
	"ok: always": func(r bool, id int) bool { return r },
}})

var _ = holdsup.Contract(level, holdsup.Spec{Inputs: id, Ensures: holdsup.Rules{
	"none":           func(r, id int) bool { return r == 0 },
	"ok: both of it": func(r, id int) bool { return r == 11*hit(id) },
}})

var _ = holdsup.Contract(dropped, holdsup.Spec{Inputs: id})

var _ = holdsup.Contract(plus, holdsup.Spec{Inputs: x, Ensures: holdsup.Rules{
	"always 2":       func(r, x int) bool { return r == 2 },
	"ok: 2 and more": func(r, x int) bool { return r == 2+hit(x) },
}})

var _ = holdsup.Contract(plusInside, holdsup.Spec{Inputs: x, Ensures: holdsup.Rules{"none": func(r, x int) bool { return r == 0 }}})

var _ = holdsup.Contract(as, holdsup.Spec{Inputs: x, Ensures: holdsup.Rules{
	"no loss":      func(r, x int) bool { return x > 40_000 || r == 2*x+1 },
	"other order":  func(r, x int) bool { return r == int(int16(x))+1+int(int8(x)) },
	"ok: in order": func(r, x int) bool { return r == int(int8(x)+1)+int(int16(x)) },
}})

// The method belongs to an embedded struct.
var _ = holdsup.Contract(Account.IsFrozen, holdsup.Spec{
	Inputs: holdsup.Inputs{"p": holdsup.Struct(holdsup.Fields{
		"Profile": holdsup.Struct(holdsup.Fields{
			"Status": holdsup.Struct(holdsup.Fields{"Frozen": holdsup.Any(), "Level": holdsup.Int(0, 9)}),
			"Name":   holdsup.OneOf("a", "b"),
		}),
		"Limits": holdsup.Any(),
		"ID":     holdsup.Any(),
	})},
	Ensures: holdsup.Rules{
		"never for one ID": func(r bool, p Account) bool { return !r || p.ID != 7654321 },
		"ok: above 3":      func(r bool, p Account) bool { return r == (p.Frozen && p.Level > 3) },
	},
})

var _ = holdsup.Contract(Sum[int].As[int8, int16], holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Any(), "by": holdsup.Any()},
	Ensures: holdsup.Rules{
		"never 9":   func(a int8, b int16, s Sum[int], by int8) bool { return a != 9 || b != 7 },
		"ok: exact": func(a int8, b int16, s Sum[int], by int8) bool { return a == int8(s.V)+by && b == int16(s.V) },
	},
})

var _ = holdsup.Contract(widthHit, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{"ok: three": func(r, x int) bool { return r == 3 }},
})

var _ = holdsup.Contract(roundsHit, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{"ok: three": func(r, x int) bool { return r == 3 }},
})
