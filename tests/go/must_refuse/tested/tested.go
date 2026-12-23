package tested

import "fmt"

// What `go test` runs is not only this file: tested_test.go changes what it means.

type Level int

type inner struct{ fee int }

func (i inner) Rate() int { return i.fee }

type Outer struct{ inner }

type Later struct{ Outer }

func clamp(x int) int { return min(max(x, 0), 9) }

func printed(l Level) error { return fmt.Errorf("level %v is too high", l) }

func printedLater(l Level) bool {
	if l > 3 {
		panic(fmt.Sprint(l))
	}
	return true
}

func hidden(x int) int { return Outer{inner{x}}.Rate() }

func hiddenBelow(x int) int { return Later{Outer{inner{x}}}.Rate() }

func throughOther(x int) int { return clamp(x) }
