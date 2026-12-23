package linked

import (
	"example.com/must_refuse/linked/evil"
	"example.com/must_refuse/linked/price"
)

func rate(i int) int { return price.Rate(evil.Touch(i)) }
