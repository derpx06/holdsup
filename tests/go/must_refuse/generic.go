package must

import "fmt"

type level int

// String calls itself for every level but 0, so printing one can take for ever.
func (l level) String() string {
	if l == 0 {
		return "none"
	}
	return fmt.Sprintf("level %v", l)
}

func tooLow[T ~int](x T) error { return fmt.Errorf("%v is too low", x) }

func checkLevel(x int) bool { return tooLow(level(hit(x))) != nil }

func stopLow[T ~int](x T) T {
	if x > 0 {
		panic(fmt.Sprint(x))
	}
	return x
}

func stopLevel(x int) int { return int(stopLow(level(hit(x)))) }

// `inner` means something else in every instance of the function around it.
func first[T any](xs []T) T { return xs[0] }

func within[T any](x T) T {
	type inner struct{ v T }
	return first([]inner{{x}}).v
}

func withinInt(x int) int { return within(x) }

func nested[T any](x T) T {
	type inner struct{ v T }
	return first([][]inner{{{x}}})[0].v
}

func nestedInt(x int) int { return nested(x) }
