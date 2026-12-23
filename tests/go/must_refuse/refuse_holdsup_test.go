//go:build holdsup

package must

import "holdsup"

var _ = holdsup.Contract(channel, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, x int) bool { return result == x },
	},
})

var _ = holdsup.Contract(goroutine, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, x int) bool { return result == x },
	},
})

var _ = holdsup.Contract(deferred, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, x int) bool { return result == x+1 },
	},
})

var _ = holdsup.Contract(recovered, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, x int) bool { return result <= 1 },
	},
})

var _ = holdsup.Contract(pointer, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, x int) bool { return result == 5 },
	},
})

var _ = holdsup.Contract(pointerMethod, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, x int) bool { return result == x+1 },
	},
})

var _ = holdsup.Contract(throughInterface, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, x int) bool { return result == x*x },
	},
})

var _ = holdsup.Contract(asAny, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, x int) bool { return result == x },
	},
})

var _ = holdsup.Contract(packageVariable, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, x int) bool { return result <= x },
	},
})

var _ = holdsup.Contract(writesPackageVariable, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, x int) bool { return result == x },
	},
})

var _ = holdsup.Contract(falls, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, x int) bool { return result == 2 || x != 1 },
	},
})

var _ = holdsup.Contract(labelled, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, x int) bool { return result == x },
	},
})

var _ = holdsup.Contract(jumps, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, x int) bool { return result == x },
	},
})

var _ = holdsup.Contract(functionValue, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, x int) bool { return result == x+1 },
	},
})

var _ = holdsup.Contract(overFunction, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, x int) bool { return result == x+1 },
	},
})

var _ = holdsup.Contract(recursiveType, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, x int) bool { return result == x },
	},
})

var _ = holdsup.Contract(address, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, x int) bool { return result == x },
	},
})

var _ = holdsup.Contract(typeSwitch, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, x int) bool { return result == 1 },
	},
})

var _ = holdsup.Contract(printed, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, x int) bool { return result == x },
	},
})

var _ = holdsup.Contract(addressOfItem, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, x int) bool { return result == x },
	},
})

var _ = holdsup.Contract(sliceOfArray, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, x int) bool { return result == x },
	},
})

var _ = holdsup.Contract(selects, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, x int) bool { return result == x },
	},
})

var _ = holdsup.Contract(overString, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, x int) bool { return result == x+3 },
	},
})

var _ = holdsup.Contract(cleared, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, x int) bool { return result == 0 },
	},
})

var _ = holdsup.Contract(single, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result float32, x int) bool { return result >= 1 },
	},
})

var _ = holdsup.Contract(singleInside, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Float(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result float64, x float64) bool { return result >= 1 },
	},
})

var _ = holdsup.Contract(complexNumber, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Float(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result float64, x float64) bool { return result == x },
	},
})

var _ = holdsup.Contract(power, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Float(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result float64, x float64) bool { return result >= 1 },
	},
})

var _ = holdsup.Contract(sine, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Float(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result float64, x float64) bool { return result <= 1 },
	},
})

var _ = holdsup.Contract(fused, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Float(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result float64, x float64) bool { return result >= 2 },
	},
})

var _ = holdsup.Contract(joined, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result bool, x int) bool { return result },
	},
})

var _ = holdsup.Contract(library, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result bool, x int) bool { return result },
	},
})

var _ = holdsup.Contract(comparesErrors, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result bool, x int) bool { return result },
	},
})

var _ = holdsup.Contract(unwraps, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result bool, x int) bool { return result },
	},
})

var _ = holdsup.Contract(bytesOf, holdsup.Spec{
	Inputs: holdsup.Inputs{"on": holdsup.Any()},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, on bool) bool { return result == 3 },
	},
})

var _ = holdsup.Contract(room, holdsup.Spec{
	Inputs: holdsup.Inputs{"xs": holdsup.Slice(holdsup.Any(), 1, 4)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, xs []int) bool { return result >= len(xs) },
	},
})

var _ = holdsup.Contract(isNil, holdsup.Spec{
	Inputs: holdsup.Inputs{"xs": holdsup.Slice(holdsup.Any(), 0, 4)},
	Ensures: holdsup.Rules{
		"only for some empty ones": func(result bool, xs []int) bool { return !result || len(xs) == 0 },
		"for all of them":          func(result bool, xs []int) bool { return result == (len(xs) == 0) },
	},
})

var _ = holdsup.Contract(appendsToInput, holdsup.Spec{
	Inputs: holdsup.Inputs{"xs": holdsup.Slice(holdsup.Any(), 1, 4)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, xs []int) bool { return result == len(xs)+1 },
	},
})

var _ = holdsup.Contract(writesInput, holdsup.Spec{
	Inputs: holdsup.Inputs{"xs": holdsup.Slice(holdsup.Any(), 1, 4)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, xs []int) bool { return result == 5 },
	},
})

var _ = holdsup.Contract(pastTheEnd, holdsup.Spec{
	Inputs: holdsup.Inputs{"xs": holdsup.Slice(holdsup.Any(), 1, 4)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, xs []int) bool { return result == 3 },
	},
})

var _ = holdsup.Contract(aliased, holdsup.Spec{
	Ensures: holdsup.Rules{
		"true in Go": func(result int) bool { return result == 5 },
	},
})

var _ = holdsup.Contract(aliasedWindow, holdsup.Spec{
	Ensures: holdsup.Rules{
		"true in Go": func(result int) bool { return result == 5 },
	},
})

var _ = holdsup.Contract(aliasedInStruct, holdsup.Spec{
	Ensures: holdsup.Rules{
		"true in Go": func(result int) bool { return result == 5 },
	},
})

var _ = holdsup.Contract(changedByCallee, holdsup.Spec{
	Ensures: holdsup.Rules{
		"true in Go": func(result int) bool { return result == 5 },
	},
})

var _ = holdsup.Contract(appendWhileLooping, holdsup.Spec{
	Ensures: holdsup.Rules{
		"true in Go": func(result int) bool { return result == 2 },
	},
})

var _ = holdsup.Contract(overflowingFloat, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Whole(0, 3_000_000_000)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int32, x float64) bool { return result >= 0 || x > 2147483647 },
	},
})

var _ = holdsup.Contract(whichFirst, holdsup.Spec{
	Inputs:   holdsup.Inputs{"xs": holdsup.Slice(holdsup.Any(), 1, 2), "x": holdsup.Int(0, 3)},
	MayPanic: func(xs []int, x int) bool { return x >= len(xs) },
	Ensures: holdsup.Rules{
		"true in Go": func(result int, xs []int, x int) bool { return result == xs[x]+x },
	},
})

var _ = holdsup.Contract(recursive, holdsup.Spec{
	Inputs: holdsup.Inputs{"n": holdsup.Int(0, 1000)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, n int) bool { return result == 0 },
	},
})

var _ = holdsup.Contract(hugeRoom, holdsup.Spec{
	Inputs: holdsup.Inputs{"n": holdsup.Int(0, 1<<40)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, n int) bool { return result == 0 },
	},
})

var _ = holdsup.Contract(bothWays, holdsup.Spec{
	Inputs:  holdsup.Inputs{"n": holdsup.Int(0, 9)},
	Ensures: holdsup.Rules{"true in Go": func(result, n int) bool { return result >= 31 }},
})
