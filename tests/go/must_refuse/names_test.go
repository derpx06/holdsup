package must

import "testing"

func TestMain(m *testing.M) {
	ErrChanged = nil
	inTest[0] = 5
	lowered[0].raise()
	len := func(m map[int]int) { m[1] = 5 }
	len(measured)
	m.Run()
}
