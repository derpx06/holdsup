package latest

type Money struct{ Cents int64 }
type Fee struct{ Rate, Flat int64 }
type Line struct {
	Money
	Fee
	Qty int64
}

func line(c int64) Line { return Line{Cents: c, Qty: 1, Flat: c / 10} }

func (m Money) Plus[T ~int8 | ~int16](k T) int64 { return m.Cents + int64(k) }

func plus(c int64) int64 { return line(c).Plus[int16](3) + Money{c}.Plus(int8(4)) }

// Go 1.24: an alias with type parameters.
type Row[T any] = [3]T
type Pair[T any] struct{ A, B T }
type Twice[T any] = Pair[Row[T]]

func corner(x int8) int8 { return Twice[int8]{B: Row[int8]{2: x}}.B[2] }

func same[T any](x T) T { return x }

func passed(x int) int {
	var f func(int) int
	f = same
	return f(x)
}
