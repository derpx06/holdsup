package must

import (
	"errors"
	"fmt"
	"math"
)

func addWraps(a, b int8) int8 { return a + b }

func abs(x int) int {
	if x < 0 {
		return -x
	}
	return x
}

func average(a, b int32) int32 { return (a + b) / 2 }

func unsignedDown(n uint) uint { return n - 1 }

func divide(a, b int) int { return a / b }

func remainder(a, b int8) int8 { return a % b }

func isOdd(x int) bool { return x%2 == 1 }

func shiftBy(x int, n int) int { return 1 << n * x }

func maskOfSize(n uint8) uint32 { return 1<<n - 1 }

func toByte(x int) uint8 { return uint8(x) }

func toSigned(x uint32) int32 { return int32(x) }

func pick(xs []int, i int) int { return xs[i] }

func first(xs []uint8) uint8 { return xs[0] }

func inArray(i uint8) int {
	table := [4]int{1, 2, 3, 4}
	return table[i]
}

func window(xs []int, lo, hi int) int { return len(xs[lo:hi]) }

func sum(xs []int16) (s int16) {
	for _, x := range xs {
		s += x
	}
	return
}

func offByOne(xs []int) bool {
	for i := 0; i < len(xs)-1; i++ {
		if xs[i] == 7 {
			return true
		}
	}
	return false
}

func ratio(a, b float64) float64 { return quotient(a, b) }

func cents(price float64) int { return int(price * 100) }

func tenth(x float64) float64 { return x + 0.1 + 0.2 }

func bigToFloat(x int64) float64 { return float64(x) }

func evenRound(x float64) float64 { return math.Round(x) }

func same(x float64) bool { return x == x }

func larger(a, b float64) float64 {
	if a > b {
		return a
	}
	return b
}

type State string

const (
	Open   State = "open"
	Paid   State = "paid"
	Closed State = "closed"
)

func advance(s State) State {
	switch s {
	case Open:
		return Paid
	case Paid:
		return Closed
	}
	panic(fmt.Sprintf("no state after %s", s))
}

type Account struct {
	Balance int32
	Locked  bool
}

func (a Account) withdraw(amount int32) (Account, error) {
	if a.Locked {
		return a, errors.New("locked")
	}
	a.Balance -= amount
	return a, nil
}

// The loop reads the slice as it is now, so a write is seen later on.
func spread() int {
	xs := []int{1, 0, 0}
	for i, x := range xs {
		if i < 2 {
			xs[i+1] += x
		}
	}
	return xs[2]
}

func mustBePositive(x int) int {
	if x <= 0 {
		panic(errors.New("not positive"))
	}
	return x
}

func swallowed(x int) (result int, err error) {
	if x > 10 {
		err := errors.New("too large")
		_ = err
	}
	return x, err
}

func largest[T int8 | float64](a, b T) T {
	if a < b {
		return a
	}
	return b
}

func makeRoom(n int) int { return len(make([]int, n)) }
