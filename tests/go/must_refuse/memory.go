package must

// Go dies here for a few inputs, because there is no memory for so much at once.

type tile [256][128]float64

func nearer(x int) int {
	d := x*3 - 22962963
	return 1_000_000 / (1 + min(max(d, -1000), 1000)*min(max(d, -1000), 1000))
}

func tiles(x int) int {
	all := make([]tile, 0, nearer(x))
	return len(all)
}

func roomForMany(x int) int {
	all := make([][9]string, 0, nearer(x))
	return len(all)
}

type block struct {
	Name  string
	Tiles [64]tile
}

func empty(x int) int {
	var b block
	return len(b.Name)
}
