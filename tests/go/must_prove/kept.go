package must

import "math"

// From lo's RangeWithSteps.
func withSteps[T ~int | ~float64](start, end, step T) []T {
	if start == end || step == 0 {
		return []T{}
	}
	capacity := func(count, delta T) int { return int(math.Ceil(quotient(float64(count), float64(delta)))) }
	if start < end {
		if step < 0 {
			return []T{}
		}
		out := make([]T, 0, capacity(end-start, step))
		for i := start; i < end; i += step {
			out = append(out, i)
		}
		return out
	}
	if step > 0 {
		return []T{}
	}
	out := make([]T, 0, capacity(end-start, step))
	for i := start; i > end; i += step {
		out = append(out, i)
	}
	return out
}

func fromMap(x int) int {
	m := map[int]int{1: 2}
	return m[x]
}

func closure(x int) int {
	add := func(y int) int { return x + y }
	return add(1)
}

var daysIn = [...]int{31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31}

func daysBefore(month int) (n int) {
	for i := 0; i < month-1; i++ {
		n += daysIn[i]
	}
	return n
}

var ratePerZone = map[string]int{"eu": 5, "us": 7}

func shipping(zone string, kilos int) int {
	rate, known := ratePerZone[zone]
	if !known {
		rate = 12
	}
	return rate * kilos
}
