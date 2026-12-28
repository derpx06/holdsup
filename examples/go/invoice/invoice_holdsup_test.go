//go:build holdsup

package invoice

import "github.com/derpx06/holdsup/frontends/go"

var lines = holdsup.Slice(holdsup.Struct(holdsup.Fields{
	"Price":    holdsup.Int(0, 1_000_000),
	"Quantity": holdsup.Int(-1, 10_000),
}), 0, 4)

var _ = holdsup.Contract(Total, holdsup.Spec{
	Inputs: holdsup.Inputs{"lines": lines, "tier": holdsup.OneOf(Basic, Gold)},
	Ensures: holdsup.Rules{
		"never negative": func(total int64, err error, lines []Line, tier Tier) bool { return total >= 0 },
		"an empty invoice is free": func(total int64, err error, lines []Line, tier Tier) bool {
			return len(lines) > 0 || total == 0 && err == nil
		},
		"an error exactly for a bad quantity": func(total int64, err error, lines []Line, tier Tier) bool {
			for _, l := range lines {
				if l.Quantity <= 0 {
					return err != nil
				}
			}
			return err == nil
		},
	},
})

var _ = holdsup.Contract(TotalTooSmall, holdsup.Spec{
	Inputs: holdsup.Inputs{"lines": lines},
	Ensures: holdsup.Rules{"no line lowers the total": func(sum int64, lines []Line) bool {
		for _, l := range lines {
			if l.Quantity < 0 {
				return true
			}
		}
		return sum >= 0
	}},
})

var _ = holdsup.Contract(Split, holdsup.Spec{
	Inputs:  holdsup.Inputs{"cents": holdsup.Int(0, 100_000), "people": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{"no cent is lost": func(parts []int64, cents int64, people int) bool { return sum(parts) == cents }},
})

var _ = holdsup.Contract(SplitFairly, holdsup.Spec{
	Inputs: holdsup.Inputs{"cents": holdsup.Int(0, 100_000), "people": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"no cent is lost":       func(parts []int64, cents int64, people int) bool { return sum(parts) == cents },
		"nobody pays much more": func(parts []int64, cents int64, people int) bool { return parts[0]-parts[len(parts)-1] <= 1 },
	},
})
