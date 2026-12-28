//go:build holdsup

package must

import (
	"math"
	"math/bits"

	"github.com/derpx06/holdsup/frontends/go"
)

var _ = holdsup.Contract(safeAdd, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Any(), "y": holdsup.Any()},
	Ensures: holdsup.Rules{
		"overflows without room": func(sum uint64, over bool, x, y uint64) bool { return over == (y > math.MaxUint64-x) },
		"the sum":                func(sum uint64, over bool, x, y uint64) bool { return sum == x+y },
	},
})

var _ = holdsup.Contract(safeSub, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Any(), "y": holdsup.Any()},
	Ensures: holdsup.Rules{
		"overflows below zero": func(diff uint64, over bool, x, y uint64) bool { return over == (y > x) },
		"the difference":       func(diff uint64, over bool, x, y uint64) bool { return diff+y == x },
	},
})

var _ = holdsup.Contract(safeMul, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int[uint64](0, 1<<32-1), "y": holdsup.Int[uint64](0, 1<<32-1)},
	Ensures: holdsup.Rules{
		"never overflows": func(product uint64, over bool, x, y uint64) bool { return !over },
		"the product":     func(product uint64, over bool, x, y uint64) bool { return product == x*y },
	},
})

var _ = holdsup.Contract(add128, holdsup.Spec{
	Inputs: holdsup.Inputs{"xhi": holdsup.Any(), "xlo": holdsup.Any(), "yhi": holdsup.Any(), "ylo": holdsup.Any()},
	Ensures: holdsup.Rules{
		"carries": func(hi, lo, xhi, xlo, yhi, ylo uint64) bool {
			return lo >= xlo && hi == xhi+yhi || lo < xlo && hi == xhi+yhi+1
		},
	},
})

var _ = holdsup.Contract(roundUp, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int[uint32](0, 1<<31)},
	Ensures: holdsup.Rules{
		"not below x":       func(r, x uint32) bool { return r >= x },
		"less than double":  func(r, x uint32) bool { return x == 0 || r/2 < x },
		"a power of two":    func(r, x uint32) bool { return r != 0 && r&(r-1) == 0 },
		"zeros on the left": func(r, x uint32) bool { return bits.LeadingZeros32(r)+bits.Len32(r) == 32 },
	},
})

var _ = holdsup.Contract(isPower, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{"as with a mask": func(r bool, x uint16) bool { return r == (x != 0 && x&(x-1) == 0) }},
})

var _ = holdsup.Contract(lowest, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{
		"at the first bit": func(r, x uint32) bool { return x == 0 || r == 1<<bits.TrailingZeros32(x) },
	},
})

var _ = holdsup.Contract(turn, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any(), "k": holdsup.Any()},
	Ensures: holdsup.Rules{"there and back": func(r, x uint32, k int) bool { return r == x }},
})

var _ = holdsup.Contract(inHalves, holdsup.Spec{
	Inputs:  holdsup.Inputs{"hi": holdsup.Int(0, 9), "lo": holdsup.Any(), "y": holdsup.Int(16, 32)},
	Ensures: holdsup.Rules{"nothing above": func(q, hi, lo, y uint32) bool { return hi > 1 || q <= lo/16 }},
})
