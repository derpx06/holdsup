//go:build holdsup

package must

import "github.com/derpx06/holdsup/frontends/go"

var _ = holdsup.Contract(largest, holdsup.Spec{
	Inputs:   holdsup.Inputs{"xs": holdsup.Slice(holdsup.Any(), 0, 5)},
	MayPanic: func(xs []int) bool { return len(xs) == 0 },
	Ensures: holdsup.Rules{
		"none is larger": func(result int, xs []int) bool {
			for _, x := range xs {
				if x > result {
					return false
				}
			}
			return true
		},
	},
})

var _ = holdsup.Contract(indexOf, holdsup.Spec{
	Inputs:  holdsup.Inputs{"xs": holdsup.Slice(holdsup.Any(), 0, 6), "want": holdsup.Any()},
	Ensures: holdsup.Rules{"it is there": func(result int, xs []uint8, want uint8) bool { return result == -1 || xs[result] == want }},
})

var _ = holdsup.Contract(positives, holdsup.Spec{
	Inputs: holdsup.Inputs{"xs": holdsup.Slice(holdsup.Int(-100, 100), 0, 5)},
	Ensures: holdsup.Rules{
		"never longer": func(result, xs []int) bool { return len(result) <= len(xs) },
		"all above 0": func(result, xs []int) bool {
			for i := range result {
				if result[i] <= 0 {
					return false
				}
			}
			return true
		},
	},
})

var _ = holdsup.Contract(reversed, holdsup.Spec{
	Inputs: holdsup.Inputs{"xs": holdsup.Slice(holdsup.Any(), 0, 4)},
	Ensures: holdsup.Rules{
		"same length": func(result, xs []int) bool { return len(result) == len(xs) },
		"ends swap":   func(result, xs []int) bool { return len(xs) == 0 || result[0] == xs[len(xs)-1] },
	},
})

var _ = holdsup.Contract(sorted3, holdsup.Spec{
	Inputs: holdsup.Inputs{"xs": holdsup.Array(holdsup.Int(-1000, 1000))},
	Ensures: holdsup.Rules{
		"in order":     func(result, xs [3]int) bool { return result[0] <= result[1] && result[1] <= result[2] },
		"the same sum": func(result, xs [3]int) bool { return result[0]+result[1]+result[2] == xs[0]+xs[1]+xs[2] },
	},
})

var _ = holdsup.Contract(liveSlice, holdsup.Spec{Ensures: holdsup.Rules{"21": func(result int) bool { return result == 21 }}})
var _ = holdsup.Contract(copiedArray, holdsup.Spec{Ensures: holdsup.Rules{"6": func(result int) bool { return result == 6 }}})
var _ = holdsup.Contract(ownVariable, holdsup.Spec{Ensures: holdsup.Rules{"4": func(result int) bool { return result == 4 }}})

var _ = holdsup.Contract(paint, holdsup.Spec{
	Inputs: holdsup.Inputs{"it": holdsup.Struct(holdsup.Fields{
		"Color": holdsup.OneOf(Red, Blue),
		"Price": holdsup.Any(),
		"Size":  holdsup.Array(holdsup.Int(0, 10)),
	})},
	Ensures: holdsup.Rules{
		"another color":  func(result, it Item) bool { return result.Color != it.Color },
		"the same price": func(result, it Item) bool { return result.Price == it.Price && result.Size[1] == it.Size[1]+1 },
	},
})

var _ = holdsup.Contract(bill, holdsup.Spec{
	Inputs:  holdsup.Inputs{"items": holdsup.Slice(holdsup.Any(), 0, 8)},
	Ensures: holdsup.Rules{"no overflow": func(sum int, items []uint16) bool { return 0 <= sum && sum <= len(items)*65535 }},
})
