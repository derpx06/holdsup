package must

import (
	"errors"
	"fmt"
	"math"
)

func minusZero(x float64) float64 { return -x }

func builtinMax(a, b float64) float64 { return max(a, b) }

func mathMax(a, b float64) float64 { return math.Max(a, b) }

func roundCents(x float64) float64 { return math.Round(x) }

func truncated(x float64) int8 {
	if !(x > -128 && x < 128) {
		return 0
	}
	return int8(x)
}

func toBig(x float64) int64 {
	if math.IsNaN(x) || x < -1e15 || x > 1e15 {
		return 0
	}
	return int64(x)
}

func fromInt(x int64) float64 { return float64(x) }

func share(part, whole float64) (float64, error) {
	if whole == 0 {
		return 0, fmt.Errorf("no share of %v", whole)
	}
	return quotient(part, whole), nil
}

var ErrNegative = errors.New("negative")

func root(x float64) (r float64, err error) {
	if x < 0 {
		return 0, ErrNegative
	}
	return math.Sqrt(x), nil
}

func rootOr(x, other float64) float64 {
	r, err := root(x)
	if err != nil {
		return other
	}
	return r
}
