package must

func largest(xs []int) int {
	best := xs[0]
	for _, x := range xs[1:] {
		if x > best {
			best = x
		}
	}
	return best
}

func indexOf(xs []uint8, want uint8) int {
	for i, x := range xs {
		if x == want {
			return i
		}
	}
	return -1
}

func positives(xs []int) []int {
	var out []int
	for _, x := range xs {
		if x <= 0 {
			continue
		}
		out = append(out, x)
	}
	return out
}

func reversed(xs []int) []int {
	out := make([]int, len(xs))
	for i, x := range xs {
		out[len(xs)-1-i] = x
	}
	return out
}

func sorted3(xs [3]int) [3]int {
	if xs[0] > xs[1] {
		xs[0], xs[1] = xs[1], xs[0]
	}
	if xs[1] > xs[2] {
		xs[1], xs[2] = xs[2], xs[1]
	}
	if xs[0] > xs[1] {
		xs[0], xs[1] = xs[1], xs[0]
	}
	return xs
}

// The loop sees its own writes, but not the ones to a copy of an array.
func liveSlice() int {
	xs := []int{1, 2, 3}
	sum := 0
	for i, x := range xs {
		if i+1 < len(xs) {
			xs[i+1] = 10
		}
		sum += x
	}
	return sum
}

func copiedArray() int {
	xs := [3]int{1, 2, 3}
	sum := 0
	for i, x := range xs {
		if i+1 < len(xs) {
			xs[i+1] = 10
		}
		sum += x
	}
	return sum
}

// A loop over a number has its own variable each time.
func ownVariable() (turns int) {
	for i := range 4 {
		i += 10
		turns += i - i + 1
	}
	return
}

type Color string

const (
	Red  Color = "red"
	Blue Color = "blue"
)

type Item struct {
	Color Color
	Price uint16
	Size  [2]int
}

func other(c Color) Color {
	if c == Red {
		return Blue
	}
	return Red
}

func paint(it Item) Item {
	it.Color = other(it.Color)
	it.Size[1]++
	return it
}

func bill(items []uint16) (sum int) {
	for i := 0; i < len(items); i++ {
		sum += int(items[i])
	}
	return sum
}
