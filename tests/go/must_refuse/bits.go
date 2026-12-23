package must

import "math/bits"

// Go leaves open what a carry of 2 does.
func carryTwo(x, y, c uint64) uint64 {
	sum, _ := bits.Add64(x, y, c)
	return sum
}

func borrowTwo(x, y, c uint32) uint32 {
	diff, _ := bits.Sub32(x, y, c)
	return diff
}

func divide(hi, lo, y uint64) uint64 { return bits.Rem64(hi, lo, y) }
