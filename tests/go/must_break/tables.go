package must

// Lists and maps of constants that nothing changes.

type tier struct {
	From int
	Rate int8
}

var tiers = [...]tier{{0, 5}, {100, 7}, 3: {From: 1000, Rate: -3}}

var bonus = map[int]int{1: 10, 7654321: 99, -4: 0}

var grid = [2][]int{{1, 2}, {3}}

var byTier = map[tier]string{{0, 5}: "low", {From: 100, Rate: 7}: "high", {0, 5 + 1}: "odd"}

var weights = map[float64]int{0: 1, 0.1: 2}

func tierItem(x int) int { return tiers[x&3].From + int(tiers[2+hit(x)].Rate) }

func tierLoop(x int) (n int) {
	for i, t := range tiers {
		if x >= t.From {
			n += int(t.Rate) * (i + 1)
		}
	}
	return n
}

func bonusOf(x int) int { return bonus[x] }

func bonusHas(x int) int {
	v, ok := bonus[x-5]
	if !ok {
		return -1
	}
	return v
}

func bonusZero(x int) bool {
	_, ok := bonus[x-4]
	return ok
}

func bonusCut(xs []int) int { return len(xs[bonus[2]:]) }

func gridEnd(x int) int { return grid[hit(x)][1] + len(grid[1]) }

func tierName(x int) string { return byTier[tier{0, int8(x & 15)}] }

func weightOf(x float64) int { return weights[x] + len(weights) }

func bonusHere(x int) int {
	days := map[int8]int{1: 31, 2: 28, 3: 31}
	if n, ok := days[int8(x)]; ok {
		return n + len(days)
	}
	return 0
}

func (t tier) at(x int) int { return t.From + int(t.Rate)*x }

type shelf struct{ tier }

var shelves = map[string]shelf{"low": {tier{1, 2}}, "high": {tier{5, 1}}}

func tierMethod(x int) int { return tiers[x&3].at(2) + shelves["low"].at(hit(x)) }

func tierExpression(x int) int { return tier.at(tiers[1], hit(x)) + shelf.at(shelf{tier{x, 0}}, 3) }

func pairExpression(x int) int { return Two[int].sum(Two[int]{x, 1}, hit(x)) }

type Two[T ~int] struct{ a, b T }

func (t Two[T]) sum(more T) T { return t.a - t.b + more }
