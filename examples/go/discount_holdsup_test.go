//go:build holdsup

package discount

import "github.com/derpx06/holdsup/frontends/go"

var _ = holdsup.Contract(applyDiscount, holdsup.Spec{
	Inputs: holdsup.Inputs{"price": holdsup.Int(0, 1_000_000), "off": holdsup.Int(0, 1_000_000)},
	Ensures: holdsup.Rules{
		"never negative":        func(result, price, off int) bool { return result >= 0 },
		"never above the price": func(result, price, off int) bool { return result <= price },
	},
})

var _ = holdsup.Contract(applyDiscountFixed, holdsup.Spec{
	Inputs: holdsup.Inputs{"price": holdsup.Int(0, 1_000_000), "off": holdsup.Int(0, 1_000_000)},
	Ensures: holdsup.Rules{
		"never negative":        func(result, price, off int) bool { return result >= 0 },
		"never above the price": func(result, price, off int) bool { return result <= price },
	},
})

var _ = holdsup.Contract(applyDiscountLater, holdsup.Spec{
	Inputs: holdsup.Inputs{"price": holdsup.Int(0, 1_000_000), "off": holdsup.Int(0, 1_000_000)},
	Ensures: holdsup.Rules{
		"never negative": func(result, price, off int) bool { return result >= 0 },
	},
})

// These rules contradict each other, so there is nothing to prove.
var _ = holdsup.Contract(applyDiscountFixed, holdsup.Spec{
	Inputs: holdsup.Inputs{"price": holdsup.Int(0, 100), "off": holdsup.Int(0, 100)},
	Requires: holdsup.Rules{
		"price is above off": func(price, off int) bool { return price > off },
		"off is above price": func(price, off int) bool { return off > price },
	},
	Ensures: holdsup.Rules{
		"never negative": func(result, price, off int) bool { return result >= 0 },
	},
})
