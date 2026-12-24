package must

// The count in `x << (1 << b)` has no type of its own. The compiler makes it an `uint`.

func ends63(x int) uint8 { return uint8(63 * hit(x)) }

func early(x int) uint32 { b := ends63(x); return uint32(1<<31) >> (1 << b >> 62 & 7) }

func earlyHere(x int) int32 {
	y, b := int32(100), ends63(x)
	y >>= 1 << b >> 62 & 7
	return y
}

func nested(x int) int { b := ends63(x); return 1 << (3 << b >> 63 << 2) }

func room(x int) int { b := ends63(x); return len(make([]int8, 1<<b>>62&7)) }

// Here it is an `int`.
func below(x int) bool { b := ends63(x); return 1<<b>>62 >= 0 }

func distant(x int) int {
	return -1 - int(uint(hit(x))>>(1<<63)) - hit(x)>>2.0 + hit(x)<<(1<<64-1) + hit(x)
}

// The left side is negative, so the count is an `int` after all.
func negative(x int) int {
	b := uint(3)
	if hit(x) == 1 {
		return 5 >> (-1 >> b)
	}
	return 0
}
