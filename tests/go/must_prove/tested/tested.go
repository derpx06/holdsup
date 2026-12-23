package tested

import "fmt"

// The test file declares a `max` and a method, too, but these functions have nothing to do with them.

type Account struct{ Balance int }

type Level int

type Mark int

func (a Account) Left(x int) int { return a.Balance - x }

func (l Level) grade() int { return int(l) * 2 }

func left(a Account, x int) int { return a.Left(min(x, a.Balance)) }

func grade(l Level) int { return l.grade() }

func label(m Mark) error { return fmt.Errorf("mark %d", m) }

func withOwn(x int) int {
	max := x + 1
	return max
}

var limit = 100

func capped(x int) int { return min(x, limit) }
