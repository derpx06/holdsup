package must

import "math/bits"

func product(x, y uint64) (uint64, bool) {
	hi, lo := bits.Mul64(x, y)
	return lo, hi != 0
}

func split(hi, lo, y uint32) uint32 {
	q, _ := bits.Div32(hi, lo, y)
	return q
}

func zeros(x uint64) int { return bits.TrailingZeros64(x) }

func turned(x uint8, k int) uint8 { return bits.RotateLeft8(x, k) }
