package must

import (
	"unsafe"

	"example.com/must_prove/money"
)

// Unsigned subtraction wraps, so the test comes first.
func saturatingSub(a, b uint8) uint8 {
	if b > a {
		return 0
	}
	return a - b
}

func addWraps(a, b int8) int8 { return a + b }

// The smallest value stays negative.
func abs8(x int8) int8 {
	if x < 0 {
		return -x
	}
	return x
}

func divMod(a, b int32) (q, r int32) {
	q = a / b
	r = a % b
	return
}

func minByMinusOne(x int64) int64 { return x / -1 }

func shiftAll(x int32, n uint8) int32 { return x >> n }

func shiftLeft(x uint16, n uint64) uint16 { return x << n }

func shiftSigned(x, n int) int { return x << n }

func lowByte(x int64) uint8 { return uint8(x) }

func signExtend(x uint8) int32 { return int32(int8(x)) }

func isPowerOfTwo(x uint8) bool { return x != 0 && x&(x-1) == 0 }

func clearBits(x, mask uint16) uint16 { return x &^ mask }

func clamp[T int | int8 | float64](x, lo, hi T) T { return max(lo, min(x, hi)) }

func clampTemperature(c int8) int8 { return clamp(c, -40, 85) }

type Level int8

const (
	Low Level = iota
	Mid
	High
)

func (l Level) next() Level {
	switch l {
	case Low, Mid:
		return l + 1
	default:
		return High
	}
}

func gauss(n int) int {
	sum := 0
	for i := range n {
		sum += i
	}
	return sum
}

func countDown(n uint8) (steps int) {
	for n > 0 {
		n--
		steps++
		if steps == 5 {
			break
		}
	}
	return
}

func withTax(cents int64) int64 { return money.AddPercent(cents, 20) }

func fuseSafe(x, y, z float64) float64 { return float64(x*y) + z }

// Some of these take over 100 turns.
func collatz(n int) int {
	for n > 1 {
		if n%2 == 0 {
			n /= 2
		} else {
			n = 3*n + 1
		}
	}
	return n
}

func sizeOf(x int) int { return int(unsafe.Sizeof(x)) }
