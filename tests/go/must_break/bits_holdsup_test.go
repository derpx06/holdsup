//go:build holdsup

package must

import (
	"math"

	"github.com/derpx06/holdsup/frontends/go"
)

var _ = holdsup.Contract(product, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Any(), "y": holdsup.Any()},
	Ensures: holdsup.Rules{
		"overflows a little too early": func(lo uint64, over bool, x, y uint64) bool { return over == (x != 0 && y >= math.MaxUint64/x) },
		"fits":                         func(lo uint64, over bool, x, y uint64) bool { return x > 1<<32 || y > 1<<32 || !over },
	},
})

var _ = holdsup.Contract(split, holdsup.Spec{
	Inputs: holdsup.Inputs{"hi": holdsup.Any(), "lo": holdsup.Any(), "y": holdsup.Int[uint32](1, 9)},
})

var _ = holdsup.Contract(zeros, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{
		"below 64":     func(r int, x uint64) bool { return r < 64 },
		"ok: up to 64": func(r int, x uint64) bool { return r >= 0 && r <= 64 },
	},
})

var _ = holdsup.Contract(turned, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any(), "k": holdsup.Any()},
	Ensures: holdsup.Rules{"only to the left": func(r, x uint8, k int) bool { return k < 0 || k > 7 || r == x<<k }},
})

var _ = holdsup.Contract(zeros, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Uint(1<<63, 1<<64-1)},
	Ensures: holdsup.Rules{
		"below 63":     func(r int, x uint64) bool { return r < 63 },
		"ok: up to 63": func(r int, x uint64) bool { return r <= 63 },
	},
})
