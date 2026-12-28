//go:build holdsup

package must

import "github.com/derpx06/holdsup/frontends/go"

var _ = holdsup.Contract(pCall, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{
		"not what Go does": func(result, x int) bool { return result == 1-hit(x) },
		"ok: what Go does": func(result, x int) bool { return result == 1 },
	},
})

var _ = holdsup.Contract(pCallSlice, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{
		"not what Go does": func(result, x int) bool { return result == 1-hit(x) },
		"ok: what Go does": func(result, x int) bool { return result == 1 },
	},
})

var _ = holdsup.Contract(pRange, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{
		"not what Go does": func(result, x int) bool { return result == 7 },
		"ok: what Go does": func(result, x int) bool { return result == 7-2*hit(x) },
	},
})

var _ = holdsup.Contract(pRangeSlice, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{
		"not what Go does": func(result, x int) bool { return result == 7 },
		"ok: what Go does": func(result, x int) bool { return result == 7-2*hit(x) },
	},
})

var _ = holdsup.Contract(pPairs, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{
		"not what Go does": func(result, x int) bool { return result == 7 },
		"ok: what Go does": func(result, x int) bool { return result == 7-2*hit(x) },
	},
})

var _ = holdsup.Contract(pSwap, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{
		"not what Go does": func(result, x int) bool { return result == 0 },
		"ok: what Go does": func(result, x int) bool { return result == hit(x) },
	},
})

var _ = holdsup.Contract(pReplacedLater, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{
		"not what Go does": func(result, x int) bool { return result == 1 },
		"ok: what Go does": func(result, x int) bool { return result == 1+hit(x) },
	},
})

var _ = holdsup.Contract(pReplacedArray, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{
		"not what Go does": func(result, x int) bool { return result == 7 },
		"ok: what Go does": func(result, x int) bool { return result == 7+hit(x) },
	},
})

var _ = holdsup.Contract(pSameLine, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{
		"not what Go does": func(result, x int) bool { return result == 0 },
		"ok: what Go does": func(result, x int) bool { return result == hit(x) },
	},
})

var _ = holdsup.Contract(pSaysSameLine, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{
		"not what Go does": func(result, x int) bool { return result == 0 },
		"ok: what Go does": func(result, x int) bool { return result == hit(x) },
	},
})

var _ = holdsup.Contract(pLocalB, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{
		"not what Go does": func(result, x int) bool { return result == 0 },
		"ok: what Go does": func(result, x int) bool { return result == 2*hit(x) },
	},
})
