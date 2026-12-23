package tested

import "testing"

func max(a, b int) int { return b }

func (a *Account) set(x int) { a.Balance = x }

func (l Level) String() string { return "level" }

func TestLeft(t *testing.T) {
	a := Account{}
	a.set(max(1, 2))
	if left(a, 1) != 1 {
		t.Fatal(Level(1))
	}
}

func TestCapped(t *testing.T) {
	// Variables of the test, which only have the same name.
	limit := 100
	limit++
	for limit := range 3 {
		_ = &limit
	}
	if capped(limit) != 100 {
		t.Fatal("capped")
	}
}
