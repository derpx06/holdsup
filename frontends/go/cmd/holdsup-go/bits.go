package main

import (
	"go/ast"
	"math"
	"strconv"
	"strings"
)

// mathBits translates the functions of math/bits, from their definitions. No table or special instruction can make a difference:
// Go promises the same results from both.
func (b *body) mathBits(e *ast.CallExpr, name string, args []value) value {
	short := strings.TrimRight(name, "0123456789")
	t := &T{k: kInt, bits: 64}
	if n, err := strconv.Atoi(name[len(short):]); err == nil {
		t.bits = n
	}
	w := t.bits
	n := func(v uint64) E { return bigBv(strconv.FormatUint(v&(math.MaxUint64>>(64-w)), 10), t) }
	do := func(what string, x, y E) E { return op("bv."+what, x, y) }
	by := func(k int) E { return n(uint64(k)) }
	count := func(x E) value { return value{e: cast(x, tGoInt), t: tGoInt} }
	// Every other group of `size` bits, starting with the lowest.
	groups := func(size int) E { return n(math.MaxUint64 / (1<<size + 1)) }
	// How many bits x needs. What is left to look at halves each time.
	length := func(x E) E {
		var from func(x, sum E, step int) E
		from = func(x, sum E, step int) E {
			if step == 0 {
				return do("add", sum, x)
			}
			return b.share(cond(do("lt", x, n(1<<step)), by(0), by(step)), func(s E) E {
				return b.share(do("shr", x, s), func(rest E) E { return from(rest, do("add", sum, s), step/2) })
			})
		}
		return from(x, by(0), w/2)
	}
	pair := func(first, second E) value {
		return value{e: E{"record": []any{[]any{"0", first}, []any{"1", second}}}, t: &T{k: kTuple, fields: []field{{"0", t}, {"1", t}}}}
	}
	// carried gives a result only for a carry of 0 or 1. Go leaves the others open.
	carried := func(c E, out func(c E) value) value {
		return b.shareIn(c, func(c E) value {
			v := out(c)
			v.e = cond(do("le", c, by(1)), v.e, E{"gap": "the carry is not 0 or 1, and then Go leaves the result open", "type": b.vir(v.t)})
			return v
		})
	}
	x := args[0].e
	switch short {
	case "Len":
		return count(b.share(x, length))
	case "LeadingZeros":
		return count(do("sub", by(w), b.share(x, length)))
	case "TrailingZeros":
		return count(b.share(x, func(x E) E {
			// Only the lowest bit that is set, and then the ones below it.
			return b.share(do("and", op("bv.not", x), do("sub", x, by(1))), length)
		}))
	case "OnesCount":
		for size := 1; size < w; size *= 2 {
			x = b.share(x, func(x E) E {
				return do("add", do("and", x, groups(size)), do("and", do("shr", x, by(size)), groups(size)))
			})
		}
		return count(x)
	case "Reverse", "ReverseBytes":
		size := 1
		if short == "ReverseBytes" {
			size = 8
		}
		for ; size < w; size *= 2 {
			x = b.share(x, func(x E) E {
				return do("or", do("shl", do("and", x, groups(size)), by(size)), do("and", do("shr", x, by(size)), groups(size)))
			})
		}
		return value{e: x, t: t}
	case "RotateLeft":
		// Shifting by the whole width gives 0.
		return value{e: b.share(x, func(x E) E {
			return b.share(do("and", cast(args[1].e, t), by(w-1)), func(k E) E {
				return do("or", do("shl", x, k), do("shr", x, do("sub", by(w), k)))
			})
		}), t: t}
	case "Add", "Sub":
		return b.shareIn(x, func(x E) value {
			return b.shareIn(args[1].e, func(y E) value {
				return carried(args[2].e, func(c E) value {
					first, last := do(strings.ToLower(short), x, y), E(nil)
					return b.shareIn(first, func(first E) value {
						last = do(strings.ToLower(short), first, c)
						over := or(op("bv.lt", first, x), op("bv.lt", last, first))
						if short == "Sub" {
							over = or(op("bv.lt", x, y), op("bv.lt", first, c))
						}
						return pair(last, cond(over, by(1), by(0)))
					})
				})
			})
		})
	case "Mul":
		// In halves, as on paper.
		half := w / 2
		low := func(x E) E { return do("and", x, n(1<<half-1)) }
		high := func(x E) E { return do("shr", x, by(half)) }
		return b.shareIn(x, func(x E) value {
			return b.shareIn(args[1].e, func(y E) value {
				return b.shareIn(do("add", do("mul", high(x), low(y)), high(do("mul", low(x), low(y)))), func(t E) value {
					middle := do("add", low(t), do("mul", low(x), high(y)))
					return pair(do("add", do("add", do("mul", high(x), high(y)), high(t)), high(middle)), do("mul", x, y))
				})
			})
		})
	}
	if w == 32 && (short == "Div" || short == "Rem") {
		wide := &T{k: kInt, bits: 64}
		return b.shareIn(x, func(hi E) value {
			return b.shareIn(do("or", do("shl", cast(hi, wide), bv(32, wide)), cast(args[1].e, wide)), func(both E) value {
				return b.shareIn(args[2].e, func(y E) value {
					if short == "Rem" {
						return value{e: cast(do("rem", both, cast(y, wide)), t), t: t}
					}
					v := pair(cast(do("div", both, cast(y, wide)), t), cast(do("rem", both, cast(y, wide)), t))
					v.e = cond(do("le", y, hi), b.stop(v.t), v.e)
					return v
				})
			})
		})
	}
	b.refuse(e, "`math/bits.%s` is not supported yet", name)
	return value{}
}

// shareIn is share for a value that keeps its type.
func (b *body) shareIn(e E, use func(E) value) (out value) {
	out.e = b.share(e, func(x E) E {
		v := use(x)
		out.t = v.t
		return v.e
	})
	return out
}
