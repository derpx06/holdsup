//go:build holdsup

package must

import (
	"math"

	"github.com/derpx06/holdsup/frontends/go"
)

var _ = holdsup.Contract(addWraps, holdsup.Spec{
	Inputs: holdsup.Inputs{"a": holdsup.Int(0, 127), "b": holdsup.Int(0, 127)},
	Ensures: holdsup.Rules{
		"a sum is not smaller":         func(result, a, b int8) bool { return result >= a },
		"ok: it is when there is room": func(result, a, b int8) bool { return a > 63 || b > 63 || result >= a },
	},
})

var _ = holdsup.Contract(abs, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{"never negative": func(result, x int) bool { return result >= 0 }},
})

var _ = holdsup.Contract(average, holdsup.Spec{
	Inputs:  holdsup.Inputs{"a": holdsup.Any(), "b": holdsup.Any()},
	Ensures: holdsup.Rules{"between the two": func(result, a, b int32) bool { return min(a, b) <= result && result <= max(a, b) }},
})

var _ = holdsup.Contract(unsignedDown, holdsup.Spec{
	Inputs:  holdsup.Inputs{"n": holdsup.Any()},
	Ensures: holdsup.Rules{"smaller": func(result, n uint) bool { return result < n }},
})

var _ = holdsup.Contract(divide, holdsup.Spec{
	Inputs:  holdsup.Inputs{"a": holdsup.Int(-100, 100), "b": holdsup.Int(-10, 10)},
	Ensures: holdsup.Rules{"ok: it is right when it ends": func(result, a, b int) bool { return max(result, -result) <= max(a, -a) }},
})

var _ = holdsup.Contract(remainder, holdsup.Spec{
	Inputs:  holdsup.Inputs{"a": holdsup.Any(), "b": holdsup.Int(1, 10)},
	Ensures: holdsup.Rules{"never negative": func(result, a, b int8) bool { return result >= 0 }},
})

var _ = holdsup.Contract(isOdd, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{"like the last bit": func(result bool, x int) bool { return result == (x&1 == 1) }},
})

var _ = holdsup.Contract(shiftBy, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 3), "n": holdsup.Int(-2, 5)},
	Ensures: holdsup.Rules{"ok: a multiple": func(result, x, n int) bool { return x != 0 || result == 0 }},
})

var _ = holdsup.Contract(maskOfSize, holdsup.Spec{
	Inputs: holdsup.Inputs{"n": holdsup.Int(1, 40)},
	Ensures: holdsup.Rules{
		"the top bit of the mask is set": func(result uint32, n uint8) bool { return result>>(n-1) == 1 },
		"ok: all are set from 32":        func(result uint32, n uint8) bool { return n < 32 || result == math.MaxUint32 },
	},
})

var _ = holdsup.Contract(toByte, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 1000)},
	Ensures: holdsup.Rules{"unchanged": func(result uint8, x int) bool { return int(result) == x }},
})

var _ = holdsup.Contract(toSigned, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{"never negative": func(result int32, x uint32) bool { return result >= 0 }},
})

var _ = holdsup.Contract(pick, holdsup.Spec{
	Inputs:  holdsup.Inputs{"xs": holdsup.Slice(holdsup.Int(0, 9), 0, 4), "i": holdsup.Int(-1, 4)},
	Ensures: holdsup.Rules{"ok: one of them": func(result int, xs []int, i int) bool { return 0 <= result && result <= 9 }},
})

var _ = holdsup.Contract(first, holdsup.Spec{Inputs: holdsup.Inputs{"xs": holdsup.Slice(holdsup.Any(), 0, 3)}})

var _ = holdsup.Contract(inArray, holdsup.Spec{
	Inputs:  holdsup.Inputs{"i": holdsup.Int(0, 4)},
	Ensures: holdsup.Rules{"below 4": func(result int, i uint8) bool { return result < 4 }},
})

var _ = holdsup.Contract(window, holdsup.Spec{
	Inputs:   holdsup.Inputs{"xs": holdsup.Slice(holdsup.Any(), 5, 5), "lo": holdsup.Int(0, 5), "hi": holdsup.Int(0, 5)},
	MayPanic: func(xs []int, lo, hi int) bool { return lo > hi+1 },
	Ensures:  holdsup.Rules{"ok: that many": func(result int, xs []int, lo, hi int) bool { return result == hi-lo }},
})

var _ = holdsup.Contract(sum, holdsup.Spec{
	Inputs:  holdsup.Inputs{"xs": holdsup.Slice(holdsup.Int(0, 20000), 0, 3)},
	Ensures: holdsup.Rules{"never negative": func(s int16, xs []int16) bool { return s >= 0 }},
})

var _ = holdsup.Contract(offByOne, holdsup.Spec{
	Inputs: holdsup.Inputs{"xs": holdsup.Slice(holdsup.Any(), 1, 4)},
	Ensures: holdsup.Rules{
		"finds the last":      func(result bool, xs []int) bool { return xs[len(xs)-1] != 7 || result },
		"ok: finds the first": func(result bool, xs []int) bool { return len(xs) == 1 || xs[0] != 7 || result },
	},
})

var _ = holdsup.Contract(ratio, holdsup.Spec{
	Inputs:  holdsup.Inputs{"a": holdsup.Whole(0, 10), "b": holdsup.Whole(0, 10)},
	Ensures: holdsup.Rules{"a number": func(result, a, b float64) bool { return !math.IsNaN(result) }},
})

var _ = holdsup.Contract(cents, holdsup.Spec{
	Inputs:  holdsup.Inputs{"price": holdsup.Float(0, 100)},
	Ensures: holdsup.Rules{"19.99 is 1999": func(result int, price float64) bool { return price != 19.99 || result == 1999 }},
})

var _ = holdsup.Contract(tenth, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Whole(0, 5)},
	Ensures: holdsup.Rules{"0.3 more": func(result, x float64) bool { return result == x+0.3 }},
})

var _ = holdsup.Contract(bigToFloat, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 1<<60)},
	Ensures: holdsup.Rules{"exact": func(result float64, x int64) bool { return int64(result) == x }},
})

var _ = holdsup.Contract(evenRound, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Float(0, 10)},
	Ensures: holdsup.Rules{"halves go to the even side": func(result, x float64) bool { return x != 2.5 || result == 2 }},
})

var _ = holdsup.Contract(same, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{"always": func(result bool, x float64) bool { return result }},
})

var _ = holdsup.Contract(larger, holdsup.Spec{
	Inputs:  holdsup.Inputs{"a": holdsup.Any(), "b": holdsup.Any()},
	Ensures: holdsup.Rules{"like max": func(result, a, b float64) bool { return result == max(a, b) }},
})

var states = holdsup.OneOf(Open, Paid, Closed)

var _ = holdsup.Contract(advance, holdsup.Spec{
	Inputs:  holdsup.Inputs{"s": states},
	Ensures: holdsup.Rules{"ok: another one": func(result, s State) bool { return result != s }},
})

var _ = holdsup.Contract(Account.withdraw, holdsup.Spec{
	Inputs: holdsup.Inputs{
		"a":      holdsup.Struct(holdsup.Fields{"Balance": holdsup.Int(0, 1000), "Locked": holdsup.Any()}),
		"amount": holdsup.Int(0, 1000),
	},
	Ensures: holdsup.Rules{
		"never overdrawn":          func(after Account, err error, a Account, amount int32) bool { return after.Balance >= 0 },
		"always works":             func(after Account, err error, a Account, amount int32) bool { return err == nil },
		"ok: a locked one is kept": func(after Account, err error, a Account, amount int32) bool { return !a.Locked || after == a },
	},
})

var _ = holdsup.Contract(spread, holdsup.Spec{Ensures: holdsup.Rules{"only the next": func(result int) bool { return result == 0 }}})

var _ = holdsup.Contract(mustBePositive, holdsup.Spec{
	Inputs:   holdsup.Inputs{"x": holdsup.Int(-5, 5)},
	MayPanic: func(x int) bool { return x < 0 },
	Ensures:  holdsup.Rules{"ok: positive": func(result, x int) bool { return result > 0 }},
})

var _ = holdsup.Contract(swallowed, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 20)},
	Ensures: holdsup.Rules{"an error above 10": func(result int, err error, x int) bool { return x <= 10 || err != nil }},
})

var _ = holdsup.Contract(largest[int8], holdsup.Spec{
	Inputs:  holdsup.Inputs{"a": holdsup.Any(), "b": holdsup.Any()},
	Ensures: holdsup.Rules{"not below a": func(result, a, b int8) bool { return result >= a }},
})

var _ = holdsup.Contract(makeRoom, holdsup.Spec{
	Inputs:  holdsup.Inputs{"n": holdsup.Int(-3, 10)},
	Ensures: holdsup.Rules{"ok: that many": func(result, n int) bool { return result == n }},
})
