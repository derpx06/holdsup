//go:build !amd64

package must

// Without the conversion, Go could round `x / y + z` once here. tests/go/library/run.sh checks that this is refused.
func quotient(x, y float64) float64 { return float64(x / y) }
