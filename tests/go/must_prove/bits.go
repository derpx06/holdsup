package must

import "math/bits"

func safeAdd(x, y uint64) (uint64, bool) {
	sum, carry := bits.Add64(x, y, 0)
	return sum, carry != 0
}

func safeSub(x, y uint64) (uint64, bool) {
	diff, borrow := bits.Sub64(x, y, 0)
	return diff, borrow != 0
}

func safeMul(x, y uint64) (uint64, bool) {
	hi, lo := bits.Mul64(x, y)
	return lo, hi != 0
}

// add128 adds numbers of two words each.
func add128(xhi, xlo, yhi, ylo uint64) (hi, lo uint64) {
	lo, carry := bits.Add64(xlo, ylo, 0)
	hi, _ = bits.Add64(xhi, yhi, carry)
	return hi, lo
}

// roundUp gives the next power of two.
func roundUp(x uint32) uint32 {
	if x <= 1 {
		return 1
	}
	return 1 << bits.Len32(x-1)
}

func isPower(x uint16) bool { return bits.OnesCount16(x) == 1 }

func lowest(x uint32) uint32 { return x & -x }

func turn(x uint32, k int) uint32 { return bits.RotateLeft32(bits.RotateLeft32(x, k), -k) }

func half(x uint32) uint32 { return x / 2 }

// Three calls, which Go does from left to right.
func inHalves(hi, lo, y uint32) uint32 {
	q, _ := bits.Div32(half(hi), half(lo), half(y))
	return q
}
