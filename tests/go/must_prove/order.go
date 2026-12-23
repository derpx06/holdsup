package must

// The results here come from running Go. They pin down the order of evaluation and what a loop sees.

import "errors"

type H2 struct{ A int }
type D struct {
	H2
	B int
}
type P struct{ x, y int }

func (h H2) get() int { return h.A }

func (p P) moved(n int) P { p.x += n; return p }

func id2(x int) int { return x }

func bump(a [2]int) int { a[0]++; return a[0] }
func try(x int) (n int, err error) {
	if x < 0 {
		return 0, errors.New("negative")
	}
	n = x * 2
	return
}

func tselfapp(x int) int {
	xs := []int{1, 2}
	xs = append(xs, xs...)
	xs = append(xs, xs[0]+5, len(xs))
	return xs[3]*100 + xs[4]*10 + xs[5]
}

func tpairassign(x int) int {
	xs := []int{1, 2, 3}
	i := 0
	i, xs[i] = 2, 7
	return xs[0]*10 + i
}

func tpairassign2(x int) int {
	xs := []int{1, 2, 3}
	i := 1
	xs[i], xs[0], i = xs[0]+5, xs[i]*2, 0
	return xs[0]*100 + xs[1]*10 + i
}

func trangearr(x int) int {
	a := [3]int{1, 2, 3}
	s := 0
	for i, x := range a {
		a[2] = 50
		s += x * (i + 1)
	}
	return s
}

func trangeassign(x int) int {
	xs := []int{4, 5}
	var i, z int
	for i, z = range xs {
	}
	return i*10 + z
}

func trangeintassign(x int) int {
	i := 9
	for i = range 4 {
		i += 100
	}
	return i
}

func trangeempty(x int) int {
	xs := []int{}
	i := 7
	for i = range xs {
	}
	return i
}

func tincidx(x int) int {
	xs := []int{0, 0}
	xs[id2(1)]++
	xs[1] <<= 3
	return xs[1]
}

func tnilfresh(x int) int {
	var xs []int
	xs = append(xs, 1)
	xs = nil
	xs = append(xs, 2, 3)
	return len(xs)*10 + xs[0]
}

func tzeroeach(x int) int {
	n := 0
	for i := range 3 {
		var a [2]int
		a[0] += i
		n += a[0]
	}
	return n
}

func tcont(x int) int {
	n := 0
	for i := 0; i < 5; i++ {
		if i%2 == 0 {
			continue
		}
		n += i
	}
	return n
}

func tswbreak(x int) int {
	n := 0
	for i := range 4 {
		switch i {
		case 1:
			n += 10
			break
		case 2:
			continue
		}
		n++
	}
	return n
}

func tconstshift(x int) int {
	var s uint = 33
	var w int64 = 1 << s
	return int(w >> 33)
}

func tconstshift2(x int) int {
	var s uint = 33
	var w = uint8(1<<s) + 1
	return int(w)
}

func tconstbig(x int) int {
	const big = 1 << 100
	return big >> 98
}

func tu8(x int) int {
	var b uint8 = 200
	b += 100
	return int(b) - int(^b)
}

func tarrparam(x int) int {
	a := [2]int{1, 2}
	n := bump(a)
	return a[0]*10 + n
}

func tembed(x int) int {
	d := D{H2: H2{3}, B: 4}
	d.A++
	return d.get()*10 + d.H2.A + d.B
}

func tmulti(x int) int {
	a, b := 1, 2
	a, b = b, a+b
	a, b = b, a+b
	return a*10 + b
}

func terrshadow(x int) int {
	_, err := try(-1)
	if _, err := try(1); err != nil {
		return 1
	}
	if err != nil {
		return 2
	}
	return 3
}

func tmethod(x int) int {
	p := P{1, 2}
	q := p.moved(5)
	return p.x*100 + q.x*10 + q.y
}
