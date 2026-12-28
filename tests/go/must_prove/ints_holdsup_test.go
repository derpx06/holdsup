//go:build holdsup

package must

import (
	"math"

	"github.com/derpx06/holdsup/frontends/go"
)

var small = holdsup.Int(-1000, 1000)

var _ = holdsup.Contract(saturatingSub, holdsup.Spec{
	Inputs: holdsup.Inputs{"a": holdsup.Any(), "b": holdsup.Any()},
	Ensures: holdsup.Rules{
		"never above a":     func(result, a, b uint8) bool { return result <= a },
		"exact when it can": func(result, a, b uint8) bool { return a < b || int(result) == int(a)-int(b) },
	},
})

var _ = holdsup.Contract(addWraps, holdsup.Spec{
	Inputs: holdsup.Inputs{"a": holdsup.Any(), "b": holdsup.Any()},
	Ensures: holdsup.Rules{
		"the low bits are right":   func(result, a, b int8) bool { return result == int8(int(a)+int(b)) },
		"only wrong when it wraps": func(result, a, b int8) bool { s := int(a) + int(b); return s < -128 || s > 127 || int(result) == s },
	},
})

var _ = holdsup.Contract(abs8, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{"negative only for the smallest": func(result, x int8) bool { return result >= 0 || x == math.MinInt8 }},
})

var _ = holdsup.Contract(divMod, holdsup.Spec{
	Inputs:   holdsup.Inputs{"a": small, "b": holdsup.Int(-50, 50)},
	MayPanic: func(a, b int32) bool { return b == 0 },
	Ensures: holdsup.Rules{
		"they add up":                  func(q, r, a, b int32) bool { return q*b+r == a },
		"the remainder has a's sign":   func(q, r, a, b int32) bool { return r == 0 || (r < 0) == (a < 0) },
		"the remainder is less than b": func(q, r, a, b int32) bool { return max(r, -r) < max(b, -b) },
	},
})

var _ = holdsup.Contract(minByMinusOne, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{"it wraps": func(result, x int64) bool { return result == -x && (x != math.MinInt64 || result == x) }},
})

var _ = holdsup.Contract(shiftAll, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(math.MinInt32, math.MaxInt32), "n": holdsup.Int(32, 255)},
	Ensures: holdsup.Rules{"only the sign is left": func(result, x int32, n uint8) bool { return result == 0 && x >= 0 || result == -1 && x < 0 }},
})

var _ = holdsup.Contract(shiftLeft, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any(), "n": holdsup.Any()},
	Ensures: holdsup.Rules{"nothing is left after 16": func(result, x uint16, n uint64) bool { return n < 16 || result == 0 }},
})

var _ = holdsup.Contract(shiftSigned, holdsup.Spec{
	Inputs:   holdsup.Inputs{"x": holdsup.Int(0, 100), "n": holdsup.Int(-5, 5)},
	MayPanic: func(x, n int) bool { return n < 0 },
	Ensures:  holdsup.Rules{"it doubles": func(result, x, n int) bool { return n != 1 || result == 2*x }},
})

var _ = holdsup.Contract(lowByte, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{"it keeps the low bits": func(result uint8, x int64) bool { return int64(result) == x&0xff }},
})

var _ = holdsup.Contract(signExtend, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{"the top bit is the sign": func(result int32, x uint8) bool { return (result < 0) == (x >= 128) && uint8(result) == x }},
})

var _ = holdsup.Contract(isPowerOfTwo, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{"one bit is set": func(result bool, x uint8) bool {
		bits := 0
		for i := range 8 {
			if x>>i&1 == 1 {
				bits++
			}
		}
		return result == (bits == 1)
	}},
})

var _ = holdsup.Contract(clearBits, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any(), "mask": holdsup.Any()},
	Ensures: holdsup.Rules{"they are gone": func(result, x, mask uint16) bool { return result&mask == 0 && result|x == x }},
})

var _ = holdsup.Contract(clampTemperature, holdsup.Spec{
	Inputs:  holdsup.Inputs{"c": holdsup.Any()},
	Ensures: holdsup.Rules{"in range": func(result, c int8) bool { return -40 <= result && result <= 85 }},
})

var _ = holdsup.Contract(clamp[int], holdsup.Spec{
	Inputs:   holdsup.Inputs{"x": holdsup.Any(), "lo": holdsup.Any(), "hi": holdsup.Any()},
	Requires: holdsup.Rules{"in order": func(x, lo, hi int) bool { return lo <= hi }},
	Ensures: holdsup.Rules{
		"in range":              func(result, x, lo, hi int) bool { return lo <= result && result <= hi },
		"unchanged when inside": func(result, x, lo, hi int) bool { return x < lo || x > hi || result == x },
	},
})

var _ = holdsup.Contract(Level.next, holdsup.Spec{
	Inputs:  holdsup.Inputs{"l": holdsup.Int(Low, High)},
	Ensures: holdsup.Rules{"stays a level": func(result, l Level) bool { return Low < result && result <= High }},
})

var _ = holdsup.Contract(gauss, holdsup.Spec{
	Inputs:  holdsup.Inputs{"n": holdsup.Int(-3, 12)},
	Ensures: holdsup.Rules{"the formula holds": func(result, n int) bool { return result == max(n, 0)*max(n-1, 0)/2 }},
})

var _ = holdsup.Contract(countDown, holdsup.Spec{
	Inputs:  holdsup.Inputs{"n": holdsup.Any()},
	Ensures: holdsup.Rules{"at most five": func(steps int, n uint8) bool { return steps == min(int(n), 5) }},
})

var _ = holdsup.Contract(withTax, holdsup.Spec{
	Inputs:  holdsup.Inputs{"cents": holdsup.Int(0, 1_000_000_000)},
	Ensures: holdsup.Rules{"never less": func(result, cents int64) bool { return cents <= result && result <= 2*cents }},
})

var _ = holdsup.Contract(fuseSafe, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Whole(-100, 100), "y": holdsup.Whole(-100, 100), "z": holdsup.Whole(-100, 100)},
	Ensures: holdsup.Rules{"in range": func(result, x, y, z float64) bool { return -10100 <= result && result <= 10100 }},
})

var _ = holdsup.Contract(collatz, holdsup.Spec{
	Inputs: holdsup.Inputs{"n": holdsup.Int(1, 30)},
	Ensures: holdsup.Rules{
		"right": func(result int, n int) bool { return result == 1 },
	},
})

var _ = holdsup.Contract(sizeOf, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"right": func(result int, x int) bool { return result == 8 },
	},
})
