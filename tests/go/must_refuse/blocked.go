package must

// Go works out an array that nobody uses if it has to receive something for it, and may wait forever.

func closed[T any]() chan T {
	c := make(chan T)
	close(c)
	return c
}

// Only the first one ever gives something.
var gates = [2]chan int{closed[int]()}

func waits(x int) int {
	n, k := 0, hit(x)
	for range [2]int{<-gates[k], 1} {
		n++
	}
	return n
}

func waitsForKey(x int) int {
	n, k := 0, hit(x)
	for i := range [2]int{1, <-gates[k]} {
		n += i
	}
	return n
}

func waitsBlank(x int) int {
	n, k := 0, hit(x)
	for i, _ := range [2]int{1, <-gates[k]} {
		n += i
	}
	return n
}

var rows = [2]chan [2]int{closed[[2]int]()}

func waitsForAll(x int) int {
	n, k := 0, hit(x)
	for range <-rows[k] {
		n++
	}
	return n
}

type pairs struct{ Both [2]int }

func waitsInside(x int) int {
	n, k := 0, hit(x)
	for i := range (pairs{[2]int{-<-gates[k], 1}}.Both) {
		n += i
	}
	return n
}

func kept2(x int) int {
	n, k := 0, hit(x)
	for i := range [2]func() int{func() int { return <-gates[k] }} {
		n += i
	}
	return n
}

// Go 1.27.4 returns 0 for every x here, although a negative one has a 1 there.
func misread(x int) int { return [2]int{0, 1}[uint(x>>(1<<63))%2] }

func misreadLater(x int) int { return [2]int{0, 1}[uint(moved(x, 1<<63))%2] }

func moved(x int, n uint) int { return x >> n }
