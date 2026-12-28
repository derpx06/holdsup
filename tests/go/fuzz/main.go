// Command fuzz writes a package of random Go functions with contracts: fuzz SEED FUNCTIONS DIRECTORY.
//
// Everything it writes is supported by the frontend, so a refusal is a mistake too, except where a slice that changes gets a
// second name. It prints how many functions do that. The programs lean towards what is easy to get wrong: overflow, shifts,
// mixed widths, division, NaN and -0, order of evaluation, assignments to several places, and slices that change. A third of
// the functions are generic.
package main

import (
	"fmt"
	"go/version"
	"maps"
	"math/rand"
	"os"
	"path/filepath"
	"regexp"
	"runtime"
	"slices"
	"strconv"
	"strings"
)

type gen struct {
	*rand.Rand
	out   strings.Builder
	depth int
	vars  []variable
	names int
	funcs []function
	// Inside a loop, where `continue` is possible, and `break` too unless a switch is closer.
	loop, noBreak bool
	early         bool // whether the switch around this has a `break` in the middle
	results       []string
	named         bool // whether they have names
	budget        int
	lits          []string // calls of function literals, in slices.go
	texts         []string // variables with a text, and a function on texts, in texts.go
	function      string
	shares        bool              // this function may be refused
	joins         bool              // as this one, for a product that Go may join with a sum
	params        map[string]string // names for types that this function takes as type parameters
}

type variable struct {
	name, typ string
	fixed     bool     // may not be assigned to
	owned     bool     // a slice made here
	shared    bool     // perhaps a second name for one
	takes     []string // what a function in a variable takes, and `typ` is then "func"
	gives     string
}

type function struct {
	name    string // with type arguments
	params  []variable
	results []string
	method  bool
}

var ints = []string{"int", "int8", "int16", "int32", "int64", "uint", "uint8", "uint16", "uint32", "uint64", "Count", "Flags", "State"}

const prelude = `package fuzz

import (
	"cmp"
	"errors"
	"fmt"
	"math"
	"math/bits"
	"slices"
	"strconv"
	"strings"
	"unicode"
	"unicode/utf8"
)

var _ = math.Pi
var _, _ = unicode.IsSpace, utf8.ValidString
var _ = bits.Len
var _ = fmt.Errorf
var _ = cmp.Less[int]
var _ = slices.Max[[]int]

type Color string

const (
	Red   Color = "red"
	Green Color = "green"
	Blue  Color = "blue"
)

type Count int32

const Limit Count = 7

const Rate = 0.1

type Flags uint8

const (
	Read Flags = 1 << iota
	Write
	_
	Run
	Every = Read | Write | Run
)

type State int

const (
	Idle State = iota*10 + 1
	Busy
	Done
	states = iota
)

const Big = 1<<70 + 12345

const Kib, Mib = 1 << (10 * (iota + 1)), 1 << (10 * (iota + 2))

type Point struct {
	X, Y int16
	Z    float64
}

type Box struct {
	Point
	On   bool
	Tag  Color
	Size [3]int
}

type Grid [2][3]int8

// Two levels below, there is a Point.
type Case struct {
	N int8
	Box
	Cells Grid
}

type Pair[A, B any] struct {
	First  A
	Second B
}

type With[T any] = Pair[int8, T]

type Duo = With[Point]

var ErrBad = errors.New("bad")

// Nothing changes these.
var ups = [4]int8{3, -7, 1 + 4, 3: 1<<7 - 1}

var scales = []float64{0.5, Rate, 1e16, -3}

var spots = [...]Point{{X: 1, Y: 2}, {Z: 0.1}, 3: {3, 4, 5}}

var worth = map[int8]int{1: 10, -3: 1 << 40, 'a': 7, 0: 0}

var ranks = map[Color]uint8{Red: 3, "none": 200, "": 1}

var near = map[Point]int16{{1, 2, 0}: 5, {Y: 3}: -5, {}: 9}

func (f Flags) Has(x Flags) bool { return f&x == x }

func (g Grid) Turned() (t [3][2]int8) {
	for i, row := range g {
		for j, x := range row {
			t[j][i] = x
		}
	}
	return
}

func (c Case) Moved(by int16) Case {
	c.X += by
	for i := range c.Cells {
		c.Cells[i][1]--
	}
	return c
}

func (p Pair[A, B]) Swap() Pair[B, A] { return Pair[B, A]{Second: p.First, First: p.Second} }

func (p Pair[A, B]) Or[C ~int8 | ~int16 | ~int](c bool, x C, more ...A) (C, A) {
	if c {
		return x, p.First
	}
	return x + 1, more[0]
}

type number interface {
	~int | ~int8 | ~int16 | ~int32 | ~int64 | ~uint | ~uint8 | ~uint16 | ~uint32 | ~uint64
}

func clamp[T number](x, lo, hi T) T { return max(lo, min(x, hi)) }

func size[T number](x T) T {
	if x < 0 {
		return -x
	}
	return x
}

func conv[To, From number](x From) To { return To(x) }

func fits[To, From number](x From) (To, error) {
	y := To(x)
	if From(y) != x || (y < 0) != (x < 0) {
		return 0, ErrBad
	}
	return y, nil
}

func digits[T number](x T) (n int) {
	for ; x != 0; x /= 10 {
		n++
	}
	return max(n, 1)
}

func sum[S ~[]E, E number](xs S) (s E) {
	for _, x := range xs {
		s += x
	}
	return
}

func mask[T number](n uint8) T { return T(1)<<n - 1 }

func next(s State, by uint8) (State, error) {
	switch s {
	case Idle:
		if by&1 == 1 {
			return Busy, nil
		}
	case Busy:
		switch {
		case by > 200:
			return Done, nil
		case by%2 == 0:
			return Idle, nil
		}
	default:
		return s, fmt.Errorf("no way from %d", int(s))
	}
	return s, nil
}

func (p Point) Sum(k int16) int16 { return p.X*k + p.Y }

func pick[T any](c bool, a, b T) T {
	if c {
		return a
	}
	return b
}

func add[T int8 | uint8 | int | float64](a, b T) T { return a + b }

func total(xs ...int) (sum int) {
	for _, x := range xs {
		sum += x
	}
	return
}

func two(a, b int) (int, int) { return b, a - b }

func row(a int) ([]int, int) { return []int{a, 5}, a + 1 }

func same[T any](x T) T { return x }

func apart(a, b int8) (q, r int8, err error) {
	if b == 0 {
		err = fmt.Errorf("%d by %d", a, b)
		return
	}
	return a / b, a % b, nil
}
`

func width(t string) (bits int, signed bool) {
	switch t {
	case "Count":
		return 32, true
	case "Flags":
		return 8, false
	case "int", "int64", "State":
		return 64, true
	case "uint", "uint64":
		return 64, false
	}
	bits, _ = strconv.Atoi(strings.TrimLeft(t, "uint"))
	return bits, t[0] == 'i'
}

func isInt(t string) bool {
	for _, i := range ints {
		if t == i {
			return true
		}
	}
	return false
}

func (g *gen) of(xs ...string) string { return xs[g.Intn(len(xs))] }
func (g *gen) fresh() string {
	g.names++
	return fmt.Sprintf("v%d", g.names)
}

func (g *gen) scalar() string {
	switch g.Intn(8) {
	case 0, 1:
		return "float64"
	case 2:
		return "bool"
	case 3, 4:
		return "int"
	}
	return g.of(ints...)
}

func (g *gen) typ() string {
	switch g.Intn(12) {
	case 0:
		return "[]int"
	case 1:
		return g.of("[]uint8", "[]float64", "[]Point")
	case 2:
		return "Color"
	case 3:
		return g.of("Point", "Box", "Case", "Duo")
	case 4:
		return g.of("[3]int", "Grid")
	}
	return g.scalar()
}

func elem(t string) string { return t[strings.Index(t, "]")+1:] }

// literal is a constant that fits the type, or the same number in the type of a type parameter, which is not a constant.
func (g *gen) literal(t string) string {
	c := g.constant(t)
	if g.params[t] != "" && g.Intn(2) == 0 && !strings.Contains(c, "1<<64") { // Go takes that for an int
		return t + "(" + c + ")"
	}
	return c
}

// The programs are for Go 1.27, or for the one that runs this if there is a fourth argument. Before 1.27, methods had no type parameters, and
// literals no keys for the fields of embedded structs.
var (
	latest = len(os.Args) < 5
	newer  = regexp.MustCompile(`(?s)func \(p Pair\[A, B\]\) Or\[.*?\n}\n`)
)

// fuses says whether Go may round a product and a sum only once. holdsup refuses products there, unless something stands around them.
var fuses = runtime.GOARCH != "amd64" || os.Getenv("GOAMD64") > "v2"

// once leaves one of `most` products as it is.
func (g *gen) once(most int, product string) string {
	if fuses && g.Intn(most) > 0 {
		return fmt.Sprintf(g.of("float64(%s)", "math.Abs(float64(%s))", "-(float64(%s))"), product)
	}
	g.joins = fuses
	return product
}

// count is for a shift, and has no type of its own.
func (g *gen) count() string {
	n := g.of("%s", "%s %% 64") // of the inner shift
	n = "(" + fmt.Sprintf(n, g.solid("uint8")) + ")"
	return fmt.Sprintf(g.of("(1 << %s >> 62 & 7)", "(1 << %s)", "(-3 >> %s)", "('a' << %s >> 28 & 7)", "(^(3 << %s) >> 59)", "(5 << %s >> 63 << 2)", "(0xff << %s %% 9)"), n)
}

func (g *gen) constant(t string) string {
	switch {
	case t == "float64":
		return g.of("0", "1", "0.5", "2.5", "-1.5", "0.1", "1e16", "1e300", "5e-324", "2.5e-323", "0x1p-1022", "1e-310", "0x1p1023", "3", "100", "Rate", "math.MaxFloat64", "4503599627370497.5", "-0.0", "math.Inf(1)", "math.Inf(-1)", "math.NaN()")
	case t == "bool":
		return g.of("true", "false")
	case t == "Color":
		return g.of("Red", "Green", "Blue", `Color("red")`, `Color("none")`, `Color("")`)
	case t == "error":
		return g.of("nil", "ErrBad", `errors.New("no")`)
	case isInt(t):
		if g.Intn(3) == 0 {
			switch t {
			case "Count":
				return "Limit"
			case "Flags":
				return g.of("Read", "Every", "(Write | Run)", "(Every &^ Write)")
			case "State":
				return g.of("Idle", "Busy", "Done", "states")
			}
		}
		bits, signed := width(t)
		if g.Intn(6) == 0 {
			if bits > 8 {
				return g.of("Kib", "(Big % 1000)", "0x7f", "1e3", "'a'")
			}
			return g.of("'a'", "7.0", "1e2", "(Big % 100)", "(states * 5)")
		}
		if g.Intn(4) == 0 {
			if signed {
				return g.of(fmt.Sprintf("(-1 << %d)", bits-1), fmt.Sprintf("(1<<%d - 1)", bits-1))
			}
			return fmt.Sprintf("(1<<%d - 1)", bits)
		}
		if signed {
			return fmt.Sprint(g.Intn(24) - 8)
		}
		return fmt.Sprint(g.Intn(16))
	}
	panic(t)
}

// variable gives an expression that isn't constant, if there is one of this type at hand.
func (g *gen) variable(t string) string {
	var out []func() string
	for _, v := range g.vars {
		if v.gives == t && g.budget > 0 {
			out = append(out, func() string { return v.name + "(" + g.args(v.takes) + ")" })
		}
		if v.owned {
			// A slice that changes may only be read in place.
			if elem(v.typ) == t {
				out = append(out, func() string { return g.at(v.name, "len("+v.name+")") })
			}
			if t == "int" {
				out = append(out, func() string { return "len(" + v.name + ")" })
				if elem(v.typ) == "int" {
					out = append(out, func() string {
						return fmt.Sprintf(g.of("sum(%s)", "total(%s...)"), v.name+"[min(1, len("+v.name+")):]")
					})
				}
			}
			continue
		}
		out = append(out, g.reach(func() string { return v.name }, v.typ, t)...)
	}
	if len(out) == 0 {
		return ""
	}
	return out[g.Intn(len(out))]()
}

func (g *gen) args(types []string) string {
	g.budget--
	var out []string
	for _, t := range types {
		out = append(out, g.expr(t))
	}
	return strings.Join(out, ", ")
}

// inner writes a function literal. It reads the variables around it, and changes none.
func (g *gen) inner(takes []string, gives string) string {
	out, vars, results, loop, named := g.out, g.vars, g.results, g.loop, g.named
	g.out, g.vars, g.results, g.loop, g.named = strings.Builder{}, slices.Clone(vars), []string{gives}, false, false
	for i := range g.vars {
		g.vars[i].fixed = true
	}
	var params []string
	for _, t := range takes {
		name := g.fresh()
		if v := vars[g.Intn(len(vars))]; g.Intn(4) == 0 && v.name != "a0" && !slices.ContainsFunc(params, func(p string) bool { return strings.HasPrefix(p, v.name+" ") }) {
			name = v.name // which hides the one outside
			g.vars = slices.DeleteFunc(g.vars, func(o variable) bool { return o.name == name })
		}
		params, g.vars = append(params, name+" "+t), append(g.vars, variable{name: name, typ: t})
	}
	g.line("func(%s) %s {", strings.Join(params, ", "), gives)
	if g.Intn(2) == 0 {
		g.line("if %s {", g.solid("bool"))
		g.leave()
		g.line("}")
	}
	g.leave()
	fmt.Fprint(&g.out, "}")
	text := g.out.String()
	g.out, g.vars, g.results, g.loop, g.named = strings.Builder{}, vars, results, loop, named
	g.out.WriteString(out.String())
	return text
}

// table reads something that is written down once for the whole package, or calls Go's own library.
func (g *gen) table(t string) string {
	i := "uint(" + g.solid(g.of("int8", "uint8", "int")) + ")%4"
	list := func() (string, string) { t := g.of("[]int", "[]uint8", "[]float64"); return g.solid(t), t }
	var out string
	switch t {
	case "bool":
		if g.Intn(3) == 0 {
			return fmt.Sprintf("cmp.Less(%s, %s)", g.solid("float64"), g.solid("float64"))
		}
		xs, of := list()
		if g.Intn(2) == 0 {
			return "slices.IsSorted(" + xs + ")"
		}
		return fmt.Sprintf("slices.Contains(%s, %s)", xs, g.expr(elem(of)))
	case "int":
		xs, of := list()
		u := g.scalar()
		if u == "bool" {
			u = "float64"
		}
		out = g.of("worth["+g.solid("int8")+"]", "len(worth)", fmt.Sprintf("slices.Index(%s, %s)", xs, g.expr(elem(of))), fmt.Sprintf("cmp.Compare(%s, %s)", g.solid(u), g.solid(u)))
	case "int8":
		out = "ups[" + i + "]"
	case "uint8":
		out = "ranks[" + g.solid("Color") + "]"
	case "int16":
		out = g.of("near["+g.solid("Point")+"]", "spots["+i+"].Sum("+g.expr("int16")+")", "spots["+i+"].Sum("+g.solid("int16")+")", "spots["+i+"].Sum(-3)", "Point.Sum("+g.of("spots["+i+"]", g.solid("Point"))+", "+g.expr("int16")+")")
	case "float64":
		out = g.of("scales["+i+"]", "slices."+g.of("Max", "Min")+"("+g.solid("[]float64")+")")
	case "Point":
		out = "spots[" + i + "]"
	default:
		return ""
	}
	if g.params[t] != "" {
		return t + "(" + out + ")"
	}
	return out
}

// reach lists the ways to get from a value to a part of it that has the type `to`.
func (g *gen) reach(e func() string, from, to string) []func() string {
	if from == to {
		return []func() string{e, e}
	}
	var out []func() string
	then := func(s string) func() string { return func() string { return e() + s } }
	switch from {
	case "Point":
		out = append(append(g.reach(then(".X"), "int16", to), g.reach(then(".Y"), "int16", to)...), g.reach(then(".Z"), "float64", to)...)
		if to == "int16" {
			out = append(out, then(".Sum(3)"))
		}
	case "Box":
		out = append(append(g.reach(then(".On"), "bool", to), g.reach(then(".Tag"), "Color", to)...), g.reach(then(".Size"), "[3]int", to)...)
		out = append(append(out, g.reach(then(".X"), "int16", to)...), g.reach(then(".Point"), "Point", to)...)
	case "Case":
		out = append(append(g.reach(then(".N"), "int8", to), g.reach(then(".Cells"), "Grid", to)...), g.reach(then(".Box"), "Box", to)...)
		out = append(out, g.reach(then(".Y"), "int16", to)...)
		if to == "int16" {
			out = append(out, then(".Sum(5)"))
		}
	case "Duo":
		out = append(g.reach(then(".First"), "int8", to), g.reach(then(".Second"), "Point", to)...)
		out = append(out, g.reach(then(".Swap().First"), "Point", to)...)
	case "Grid":
		if to == "int8" {
			out = append(out, then("[1][2]"), func() string { return g.at(e()+"[1]", "3") }, func() string { return g.at(e()+"[uint("+g.solid("int8")+")%2]", "3") }, then(".Turned()[2][0]"))
		}
	case "[3]int":
		if to == "int" {
			out = append(out, then("[0]"), then("[2]"), func() string { return g.at(e(), "3") })
		}
	case "[]int", "[]uint8", "[]float64", "[]Point":
		if to == "int" {
			out = append(out, func() string { return "len(" + e() + ")" })
		}
		if elem(from) == to || elem(from) == "Point" && to == "int16" {
			out = append(out, g.reach(func() string { xs := e(); return g.at(xs, "len("+xs+")") }, elem(from), to)...)
		}
	}
	return out
}

// at reads an item, most of the time where there is one.
func (g *gen) at(xs, n string) string {
	if g.budget--; g.depth > 4 || g.budget < 0 {
		return xs + "[0]"
	}
	g.depth++
	defer func() { g.depth-- }()
	i := g.solid(g.of("int", "int", "uint8", "int8"))
	if n == "3" && g.Intn(4) > 0 {
		return fmt.Sprintf("%s[uint(%s)%%3]", xs, i)
	}
	if g.Intn(3) == 0 && n != "3" {
		return fmt.Sprintf("%s[%s-1]", xs, n)
	}
	if v := g.variable("uint8"); v != "" && g.Intn(2) == 0 {
		return fmt.Sprintf("%s[%s%%4]", xs, v)
	}
	if n == "3" || !strings.ContainsAny(i, "vab") {
		return fmt.Sprintf("%s[%s]", xs, g.of("1", "2", "0"))
	}
	return fmt.Sprintf("%s[%s]", xs, i)
}

// solid is an expression that Go can't work out while it compiles, or it would complain about overflow.
func (g *gen) solid(t string) string {
	if v := g.variable(t); v != "" && g.Intn(3) > 0 {
		return v
	}
	g.depth++
	defer func() { g.depth-- }()
	if g.depth < 5 && g.budget > 0 {
		return g.compound(t)
	}
	if v := g.variable(t); v != "" {
		return v
	}
	for _, from := range []string{"int", "float64", "uint8", "int8", "int64", "bool"} {
		v := g.variable(from)
		if v == "" {
			continue
		}
		switch {
		case isInt(t) && isInt(from), t == "float64" && isInt(from):
			return t + "(" + v + ")"
		case t == "bool" && from != "bool":
			return "(" + v + " > 0)"
		}
	}
	// Every function has a parameter called `a0` of type int8.
	switch {
	case isInt(t) || t == "float64":
		return t + "(a0)"
	case t == "bool":
		return "(a0 < 3)"
	}
	return g.build(t)
}

// build makes a value of a type that has parts.
func (g *gen) build(t string) string {
	g.depth++
	defer func() { g.depth-- }()
	switch t {
	case "Color", "error":
		return g.literal(t)
	case "Point":
		if g.Intn(2) == 0 {
			return fmt.Sprintf("(Point{Z: %s, X: %s})", g.expr("float64"), g.expr("int16"))
		}
		return fmt.Sprintf("(Point{%s, %s, %s})", g.expr("int16"), g.expr("int16"), g.expr("float64"))
	case "Case":
		kind := g.Intn(4)
		if !latest && kind != 2 {
			kind = 0
		}
		switch kind {
		case 0:
			return fmt.Sprintf("(Case{Cells: %s, Box: %s, N: %s})", g.expr("Grid"), g.expr("Box"), g.expr("int8"))
		case 1:
			return fmt.Sprintf("(Case{Tag: %s, N: %s, Point: Point{Y: %s}, On: %s})", g.expr("Color"), g.expr("int8"), g.expr("int16"), g.expr("bool"))
		case 2:
			return fmt.Sprintf("%s.Moved(%s)", g.solid("Case"), g.expr("int16"))
		}
		return fmt.Sprintf("(Case{Z: %s, Cells: Grid{1: {2: %s}}, X: %s, Size: [3]int{2: %s, 0: %s}})", g.expr("float64"), g.expr("int8"), g.expr("int16"), g.expr("int"), g.expr("int"))
	case "Duo":
		if g.Intn(2) == 0 {
			return fmt.Sprintf("(Duo{Second: %s, First: %s})", g.expr("Point"), g.expr("int8"))
		}
		return fmt.Sprintf("(Pair[Point, int8]{%s, %s}).Swap()", g.expr("Point"), g.expr("int8"))
	case "Grid":
		if g.Intn(2) == 0 {
			return fmt.Sprintf("(Grid{1: {%s, 2: %s}, 0: {%s}})", g.expr("int8"), g.expr("int8"), g.expr("int8"))
		}
		return fmt.Sprintf("(Grid{{%s, %s}, {1: %s}})", g.expr("int8"), g.expr("int8"), g.expr("int8"))
	case "Box":
		if g.Intn(3) == 0 && latest {
			return fmt.Sprintf("(Box{Y: %s, On: %s, X: %s})", g.expr("int16"), g.expr("bool"), g.expr("int16"))
		}
		return fmt.Sprintf("(Box{Tag: %s, Point: %s, Size: %s})", g.expr("Color"), g.expr("Point"), g.expr("[3]int"))
	case "[3]int":
		if g.Intn(3) == 0 {
			return fmt.Sprintf(g.of("([3]int{2: %s})", "([...]int{2: %s, 0: int(a0)})"), g.expr("int"))
		}
		return fmt.Sprintf("([3]int{%s, %s})", g.expr("int"), g.expr("int"))
	}
	if strings.HasPrefix(t, "[]") {
		var xs []string
		for range g.Intn(4) {
			xs = append(xs, g.expr(elem(t)))
		}
		return "(" + t + "{" + strings.Join(xs, ", ") + "})"
	}
	return g.solid(t)
}

func (g *gen) expr(t string) string {
	if (isInt(t) || t == "float64" || t == "bool" || t == "Color") && g.Intn(4) == 0 {
		return g.literal(t)
	}
	return g.solid(t)
}

func (g *gen) compound(t string) string {
	g.budget--
	// A call to a function made earlier.
	if g.Intn(7) == 0 && len(g.funcs) > 0 {
		f := g.funcs[g.Intn(len(g.funcs))]
		if len(f.results) == 1 && f.results[0] == t {
			var args []string
			for _, p := range f.params {
				a := g.expr(p.typ)
				if g.params[p.typ] != "" {
					a = fmt.Sprintf("%s(%s)", keep(p.typ), a)
				}
				args = append(args, a)
			}
			call := fmt.Sprintf("%s(%s)", keep(f.name), strings.Join(args, ", "))
			if g.params[t] != "" {
				return t + "(" + call + ")"
			}
			return call
		}
	}
	if g.Intn(9) == 0 {
		if out := g.table(t); out != "" {
			return out
		}
	}
	if g.Intn(20) == 0 && (isInt(t) || t == "float64" || t == "bool" || t == "Point") {
		if g.Intn(3) == 0 {
			return fmt.Sprintf("cmp.Or(%s, %s, %s)", g.solid(t), g.solid(t), g.expr(t))
		}
		takes := []string{g.scalar(), g.scalar()}[:g.Intn(3)]
		return g.inner(takes, t) + "(" + g.args(takes) + ")"
	}
	if g.Intn(12) == 0 {
		name := "pick"
		if t == "error" || g.params != nil || g.Intn(2) == 0 {
			name = "pick[" + t + "]"
		}
		return fmt.Sprintf("%s(%s, %s, %s)", name, g.expr("bool"), g.solid(t), g.solid(t))
	}
	switch {
	case t == "bool":
		switch g.Intn(9) {
		case 0:
			return "!" + g.solid("bool")
		case 1, 2:
			return "(" + g.solid("bool") + g.of(" && ", " || ", " == ", " != ") + g.expr("bool") + ")"
		case 3:
			return g.of("math.IsNaN(", "!math.IsNaN(") + g.solid("float64") + ")"
		case 6:
			return fmt.Sprintf("%s.Has(%s)", g.solid("Flags"), g.expr("Flags"))
		case 4:
			return fmt.Sprintf("math.IsInf(%s, %s)", g.solid("float64"), g.expr("int"))
		case 5:
			t := g.of("Color", "[3]int", "Point", "Box", "Case", "Duo", "Grid")
			return "(" + g.solid(t) + g.of(" == ", " != ") + g.expr(t) + ")"
		}
		t := g.scalar()
		if t == "bool" {
			t = "int8"
		}
		if g.Intn(12) == 0 {
			return "(1 << " + g.solid("uint8") + g.of(" >> 62", " >> 7") + g.of(" < ", " == ", " > ") + g.of("0", "-2", "1", "'a'") + ")" // of two int
		}
		return "(" + g.solid(t) + " " + g.of("<", "<=", ">", ">=", "==", "!=") + " " + g.expr(t) + ")"
	case t == "float64":
		x := g.solid(t)
		switch g.Intn(10) {
		case 0:
			return "(-" + x + ")"
		case 1:
			return "math." + g.of("Abs", "Floor", "Ceil", "Trunc", "Sqrt", "Round") + "(" + x + ")"
		case 2:
			return g.of("math.Min", "math.Max", "min", "max", "add") + "(" + x + ", " + g.expr(t) + ")"
		case 3:
			return "float64(" + g.solid(g.of(ints...)) + ")"
		case 4:
			return g.of("math.Inf("+g.expr("int")+")", "math.NaN()", x)
		case 5, 6: // Often enough that run.sh finds each of these kinds for every seed.
			// The compiler makes the first ones products.
			if g.Intn(2) == 0 {
				// Halves of the smallest number. Rounding them once or twice makes a difference for every second one.
				tiny := func() string { return "float64(" + g.solid(g.of("int8", "uint8", "int16")) + ") / 0x1p1000 / 0x1p75" }
				return "(" + g.once(4, tiny()) + g.of(" + ", " - ") + "float64(" + tiny() + "))"
			}
			if g.Intn(2) == 0 {
				// These stay quotients, so that there is nothing to round once.
				return "(" + g.of(x+" / 3", x+" / 0x1.0000000000001p3", "1 / "+x, "-0.5 / "+x) + g.of(" + ", " - ") + g.expr(t) + ")"
			}
			return "(" + g.once(4, x+g.of(" / 2", " / 8", " / -0.5", " / 0x1p-1000", " * 0.25", " * 2", " / 3")) + g.of(" + ", " - ") + g.expr(t) + ")"
		}
		y := g.expr(t)
		o := g.of("+", "-", "*", "/")
		if o == "/" && !strings.Contains(y, "(") {
			y = g.solid(t)
		}
		if o == "*" || o == "/" {
			return "(" + g.once(30, x+" "+o+" "+y) + ")"
		}
		return "(" + x + " " + o + " " + y + ")"
	case isInt(t):
		x := g.solid(t)
		if g.Intn(8) == 0 && t != "Count" {
			return g.bits(t)
		}
		if g.Intn(8) == 0 {
			from := g.of(ints...)
			name := func(f, t string) string { return f + "[" + t + "]" }
			switch g.Intn(6) {
			case 0:
				return fmt.Sprintf("%s(%s, %s, %s)", name("clamp", t), x, g.expr(t), g.expr(t))
			case 1:
				return name("size", t) + "(" + x + ")"
			case 2:
				return fmt.Sprintf("%s(%s(%s))", name("conv", t+", "+from), from, g.solid(from))
			case 3:
				return fmt.Sprintf("%s(%s)", name("mask", t), g.solid("uint8"))
			case 4:
				return fmt.Sprintf("%s(%s(%s(%s)))", t, name("digits", from), from, g.solid(from))
			}
			return t + "(" + g.of("sum("+g.solid(g.of("[]int", "[]uint8"))+")", "len(pick("+g.solid("bool")+", "+g.solid("Color")+", "+g.expr("Color")+"))") + ")"
		}
		switch g.Intn(14) {
		case 0:
			return g.of("(-", "(^", "(+") + x + ")"
		case 1, 2:
			return t + "(" + g.solid(g.of(ints...)) + ")"
		case 3:
			// Mostly in range, since the result is anyone's guess outside.
			if g.Intn(2) == 0 {
				return t + "(math.Abs(" + g.solid("float64") + "))"
			}
			low := "-0.75"
			if _, signed := width(t); signed {
				low = "-99.5"
			}
			return t + "(max(" + low + ", min(" + g.solid("float64") + ", 100.5)))"
		case 4, 5:
			if g.Intn(3) == 0 {
				return "(" + x + g.of(" << ", " >> ", " << (1<<63) << ", " << (1<<64 - 2) >> ") + g.of(fmt.Sprint(g.Intn(70)), "2.0") + ")"
			}
			if g.Intn(3) == 0 {
				return "(" + x + g.of(" << ", " >> ") + g.count() + ")"
			}
			if g.Intn(3) == 0 {
				// A count whose low bits alone look harmless.
				count := g.of("uint16", "int32", "uint32", "int64", "uint64")
				bits, _ := width(count)
				return "(" + x + g.of(" << ", " >> ") + "(" + count + "(" + g.solid("uint8") + ") << " + fmt.Sprint(bits/2) + "))"
			}
			return "(" + x + g.of(" << ", " >> ") + g.solid(g.of(ints...)) + ")"
		case 6:
			return g.of("min", "max") + "(" + x + ", " + g.expr(t) + ", " + g.expr(t) + ")"
		case 7:
			if t == "int" {
				return g.of("total("+x+", "+g.expr(t)+")", "add("+x+", "+g.expr(t)+")", g.of("total", "add")+"(two(two("+x+", "+g.expr(t)+")))", "total("+g.solid("[]int")+"...)")
			}
			return "(1 << " + g.solid("uint8") + " & " + x + ")"
		case 8:
			return "(" + x + g.of(" / ", " % ") + g.solid(t) + ")"
		case 9:
			_, signed := width(t)
			n := g.of("1", "2", "3", "7", "10")
			if signed {
				n = g.of("-1", "-3", n)
			}
			return "(" + x + g.of(" / ", " % ") + n + ")"
		}
		return "(" + x + " " + g.of("+", "-", "*", "&", "|", "^", "&^") + " " + g.expr(t) + ")"
	case t == "error":
		return g.of(`errors.New("no")`, `fmt.Errorf("got %d", `+g.solid("int")+")", "ErrBad", "nil")
	case strings.HasPrefix(t, "[]"):
		if xs := g.variable(t); xs != "" {
			switch g.Intn(4) {
			case 0:
				return xs + "[1:]"
			case 1:
				return fmt.Sprintf("%s[%s:%s]", xs, g.solid("uint8"), g.solid("uint8"))
			case 2:
				return fmt.Sprintf("append(%s{%s}, %s...)", t, g.expr(elem(t)), xs)
			}
		}
	}
	return g.build(t)
}

// keep protects a type from becoming a type parameter.
func keep(s string) string { return strings.ReplaceAll(s, "int", "i\x00nt") }

// generic makes type parameters out of types. It gives the code, the list of them, and the arguments.
func (g *gen) generic(code string) (string, string, string) {
	var list, args []string
	for _, t := range slices.Sorted(maps.Keys(g.params)) {
		found := regexp.MustCompile(`(^|[^\w\x00])` + regexp.QuoteMeta(t) + `\b`)
		if !found.MatchString(code) {
			continue
		}
		code = found.ReplaceAllString(code, "${1}"+g.params[t])
		list, args = append(list, g.params[t]+" ~"+t), append(args, t)
	}
	code = strings.ReplaceAll(code, "\x00", "")
	if list == nil {
		return code, "", ""
	}
	return code, "[" + strings.Join(list, ", ") + "]", "[" + strings.Join(args, ", ") + "]"
}

// bits is one of the functions in math/bits that give one number.
func (g *gen) bits(t string) string {
	w := g.of("", "8", "16", "32", "64")
	u := "uint" + w
	x := fmt.Sprintf("%s(%s)", keep(u), g.solid(u))
	switch g.Intn(4) {
	case 0:
		return fmt.Sprintf("%s(bits.RotateLeft%s(%s, %s))", t, w, x, g.expr("int"))
	case 1:
		if w == "8" {
			return t + "(bits.Reverse8(" + x + "))"
		}
		return t + "(bits." + g.of("Reverse", "ReverseBytes") + w + "(" + x + "))"
	}
	return t + "(bits." + g.of("Len", "LeadingZeros", "TrailingZeros", "OnesCount") + w + "(" + x + "))"
}

// Statements

func (g *gen) line(format string, args ...any) { fmt.Fprintf(&g.out, format+"\n", args...) }

func (g *gen) declare(name, typ string) {
	g.line("_ = %s", name)
	g.vars = append(g.vars, variable{name: name, typ: typ})
}

func (g *gen) block(n int) {
	vars := len(g.vars)
	for range n {
		g.stmt()
	}
	g.vars = g.vars[:vars]
}

// place is something that can be assigned to.
func (g *gen) place() (string, string) {
	var names, types []string
	add := func(n, t string) { names, types = append(names, n), append(types, t) }
	for _, v := range g.vars {
		if v.fixed || v.owned {
			if v.owned {
				add(g.at(v.name, "len("+v.name+")"), elem(v.typ))
				if elem(v.typ) == "Point" {
					add(v.name+"[0].Y", "int16")
				}
			}
			continue
		}
		add(v.name, v.typ)
		switch v.typ {
		case "Point":
			add(v.name+".X", "int16")
			add(v.name+".Z", "float64")
		case "Box":
			add(v.name+".Point.Y", "int16")
			add(v.name+".X", "int16")
			add(g.at(v.name+".Size", "3"), "int")
		case "Case":
			add(v.name+".Box.Point.X", "int16")
			add(v.name+".Point", "Point")
			add(v.name+".N", "int8")
			add(v.name+".Tag", "Color")
			add(g.at(v.name+".Cells[uint(a0)%2]", "3"), "int8")
			add(g.at(v.name+".Size", "3"), "int")
		case "Duo":
			add(v.name+".First", "int8")
			add(v.name+".Second.Y", "int16")
		case "Grid":
			add(g.at(v.name+"[1]", "3"), "int8")
			add(g.at(v.name+"[uint8(a0)%2]", "3"), "int8")
		case "[3]int":
			add(g.at(v.name, "3"), "int")
		}
	}
	if len(names) == 0 {
		return "_", "int"
	}
	i := g.Intn(len(names))
	return names[i], types[i]
}

// own finds a slice that may change, or makes one.
func (g *gen) own(types ...string) variable {
	for _, i := range g.Perm(len(g.vars)) {
		if g.vars[i].owned && slices.Contains(types, g.vars[i].typ) {
			return g.vars[i]
		}
	}
	v := variable{name: g.fresh(), typ: g.of(types...), owned: true}
	g.line("%s := %s{%s, %s}", v.name, v.typ, g.expr(elem(v.typ)), g.expr(elem(v.typ)))
	g.line("_ = len(%s)", v.name)
	g.vars = append(g.vars, v)
	return v
}

var lists = []string{"[]int", "[]uint8", "[]Point"}

// several gives places for one assignment, where a later one often depends on an earlier one.
func (g *gen) several(n int, lists ...string) (places, types []string) {
	if len(lists) > 1 && g.Intn(3) == 0 {
		for range n {
			p, t := g.place()
			places, types = append(places, p), append(types, t)
		}
		return places, types
	}
	i := g.fresh()
	g.line("%s := %s", i, g.solid("int"))
	g.declare(i, "int")
	places, types = []string{i}, []string{"int"}
	for range n - 1 {
		if g.Intn(2) == 0 {
			v := g.own(lists...)
			places, types = append(places, fmt.Sprintf("%s[uint(%s)%%uint(len(%s))]", v.name, i, v.name)), append(types, elem(v.typ))
			continue
		}
		xs := g.fresh()
		g.line("%s := %s", xs, g.solid("[3]int"))
		g.declare(xs, "[3]int")
		places, types = append(places, fmt.Sprintf("%s[uint(%s)%%3]", xs, i)), append(types, "int")
	}
	return places, types
}

// share gives a slice that changes a second name, and changes it.
func (g *gen) share(v variable) {
	g.shares = true
	b, x, t := g.fresh(), v.name, v.typ
	form := g.of("X", "(X)", "X[:]", "[]T{X}[0]", "([]T{(X)})[0]", "[1]T{X}[0]", "[]T{1: X}[1]", "[]T{X}[:][0]", "[][]T{{X}}[0][0]", "[]T{X, X}[1]",
		"struct{ xs T }{X}.xs", "struct{ xs T }{xs: X}.xs", "[]struct{ xs T }{{X}}[0].xs", "[1]struct{ xs T }{0: {xs: X}}[0].xs",
		"append([]T{}, []T{X}...)[0]", "append([]T{}, X)[0]", "append([]T{X}, nil)[0]", "same(X)", "same([]T{X}[0])", "same([]T{X})[0]", "pick(true, []T{X}[0], nil)", "T(X)", "COPY", "RANGE")
	switch form {
	case "COPY":
		rows := g.fresh()
		g.line("%s := make([]%s, 1)", rows, t)
		g.line("copy(%s, []%s{%s})", rows, t, x)
		g.line("%s := %s[0]", b, rows)
	case "RANGE":
		g.line("var %s %s", b, t)
		g.line("for _, row := range []%s{%s} {", t, x)
		g.line("%s = row", b)
		g.line("}")
	default:
		form = strings.ReplaceAll(form, "T", "@")
		g.line("%s := %s", b, strings.ReplaceAll(strings.ReplaceAll(form, "X", x), "@", t))
	}
	g.line("_ = %s", b)
	g.line("%s[0] = %s", x, g.expr(elem(t)))
	// Few results would show it.
	g.line("if %s[0] != %s[0] {\npanic(\"not shared\")\n}", b, x)
	g.vars = append(g.vars, variable{name: b, typ: t, fixed: true, shared: true})
}

func (g *gen) leave() {
	if g.named && g.Intn(3) == 0 {
		g.line("return")
		return
	}
	var out []string
	for _, t := range g.results {
		e := g.expr(t)
		// What a slice went through can only be seen if it is a result.
		for _, v := range g.vars {
			if (v.owned || v.shared) && v.typ == t && g.Intn(4) > 0 {
				e = v.name
			}
		}
		out = append(out, e)
	}
	g.line("return %s", strings.Join(out, ", "))
}

func (g *gen) looped(head string, n int, vars ...variable) {
	was, wasNoBreak, count, early := g.loop, g.noBreak, len(g.vars), g.early
	g.loop, g.noBreak, g.early = true, false, false
	g.line("%s {", head)
	for _, v := range vars {
		g.line("_ = %s", v.name)
		g.vars = append(g.vars, v)
		if isInt(v.typ) && !v.fixed && g.Intn(3) == 0 {
			g.line("%s += %s", v.name, g.expr(v.typ))
		}
	}
	g.block(n)
	g.line("}")
	g.loop, g.noBreak, g.vars, g.early = was, wasNoBreak, g.vars[:count], early
}

// breaks leaves a `switch` from the middle of a case. There is no `continue` in such a switch.
func (g *gen) breaks() {
	if g.early {
		g.line("if %s {", g.solid("bool"))
		g.block(g.Intn(2))
		g.line("break")
		g.line("}")
	}
}

func (g *gen) stmt() {
	g.budget = 6
	if g.depth > 2 {
		g.budget = 2
	}
	g.depth++
	defer func() { g.depth-- }()
	n := 1 + g.Intn(2)
	switch g.Intn(31) {
	case 29:
		// A function in a variable. What it reads can change before it is called.
		v := variable{name: g.fresh(), typ: "func", fixed: true, gives: g.of(g.scalar(), "Point"), takes: []string{g.scalar(), g.typ()}[:g.Intn(3)]}
		text := g.inner(v.takes, v.gives)
		g.line("%s := %s", v.name, text)
		name := g.fresh()
		g.line("%s := %s(%s)", name, v.name, g.args(v.takes))
		g.declare(name, v.gives)
		g.vars = append(g.vars, v)
		for _, i := range g.Perm(len(g.vars)) {
			w := g.vars[i]
			if w.fixed || w.owned || !regexp.MustCompile(`\b`+w.name+`\b`).MatchString(text) {
				continue
			}
			args := g.args(v.takes)
			before, after := g.fresh(), g.fresh()
			g.line("%s := %s(%s)", before, v.name, args)
			switch {
			case isInt(w.typ):
				g.line("%s++", w.name)
			case w.typ == "bool":
				g.line("%s = !%s", w.name, w.name)
			default:
				g.line("%s = %s", w.name, g.build(w.typ))
			}
			g.line("%s := %s(%s)", after, v.name, args)
			g.line("if %s != %s {", before, after)
			g.leave()
			g.line("}")
			g.declare(after, v.gives)
			break
		}
	case 30:
		// A map that is only read, here or outside.
		m, key := g.of("worth", "map[int8]int{3: 5, -1: 1 << 33}", "map[int8]int{}"), g.solid("int8")
		if !strings.HasPrefix(m, "w") {
			name := g.fresh()
			g.line("%s := %s", name, m)
			m = name
		}
		v, ok := g.fresh(), g.fresh()
		g.line("%s, %s := %s[%s]", v, ok, m, key)
		g.declare(v, "int")
		g.declare(ok, "bool")
	case 24:
		// A choice with a name of its own, which can hide another one.
		if g.depth > 3 {
			return
		}
		t, name, count := g.of("int8", "uint8", "State", "Flags"), g.fresh(), len(g.vars)
		if v := g.vars[g.Intn(count)]; isInt(v.typ) && v.name != "a0" && g.params[v.typ] == "" && g.Intn(2) == 0 {
			t, name = v.typ, v.name
		}
		g.line("if %s := %s(%s); %s %s %s {", name, t, g.solid(t), name, g.of("<", ">", "!=", "=="), g.expr(t))
		// Go has no `return` without values where a result is hidden.
		was := g.named
		g.named = was && name[0] != 'x'
		g.vars = append(g.vars, variable{name: name, typ: t})
		g.block(n)
		if g.Intn(2) == 0 {
			g.line("} else if %s {", g.solid("bool"))
			g.block(1)
		}
		if g.Intn(2) == 0 {
			g.line("} else {")
			g.block(1)
		}
		g.line("}")
		g.named, g.vars = was, g.vars[:count]
	case 25:
		if g.depth > 3 {
			return
		}
		i, j := g.fresh(), g.fresh()
		switch g.Intn(3) {
		case 0:
			g.looped(fmt.Sprintf("for %s, %s := 0, int8(%d); %s < int(%s); %s, %s = %s+1, %s-%s", i, j, 3+g.Intn(6), i, j, i, j, i, j, g.of("1", "2")), n, variable{name: i, typ: "int", fixed: true}, variable{name: j, typ: "int8", fixed: true})
		case 1:
			t := g.of("int8", "int", "Count")
			g.looped(fmt.Sprintf("for %s := %s(%s); %s >= 0; %s--", i, t, g.of("3", "5"), i, i), n, variable{name: i, typ: t, fixed: true})
		default:
			t := g.of("uint8", "int8", "Flags")
			g.looped(fmt.Sprintf("for %s := %s(%s); %s != 0; %s /= %s", i, t, g.solid(t), i, i, g.of("2", "3", "10")), n, variable{name: i, typ: t, fixed: true})
		}
	case 26:
		if g.depth > 3 {
			return
		}
		was, count, early := g.noBreak, len(g.vars), g.early
		g.noBreak = true
		g.early = early || g.Intn(3) == 0
		t, name := g.of("State", "Flags", "uint8", "bool"), g.fresh()
		cases := map[string][]string{"State": {"Idle", "Busy, Done", "states"}, "Flags": {"Read", "Write | Run, Every", "0"}, "uint8": {"0, 'a'", "1, 2, 3", "255"}, "bool": {"true", g.solid("bool")}}[t]
		g.line("switch %s := %s; %s {", name, g.solid(t), name)
		g.vars = append(g.vars, variable{name: name, typ: t, fixed: true})
		for _, k := range g.Perm(len(cases))[:1+g.Intn(len(cases))] {
			g.line("case %s:", cases[k])
			g.block(g.Intn(2))
			g.breaks()
			if g.Intn(3) == 0 {
				g.line("break")
			}
		}
		g.line("default:")
		g.block(1)
		g.line("}")
		g.noBreak, g.vars, g.early = was, g.vars[:count], early
	case 27:
		a, b, t := g.fresh(), g.fresh(), g.of("int8", "int16", "State", "uint8", "Flags")
		kind := g.Intn(3)
		if !latest {
			kind = g.Intn(2)
		}
		switch kind {
		case 0:
			t = "State"
			g.line("%s, %s := next(%s, %s)", a, b, g.solid("State"), g.solid("uint8"))
		case 1:
			from := g.of(ints...)
			g.line("%s, %s := fits[%s](%s(%s))", a, b, t, from, g.solid(from))
		default:
			// A method with type arguments, written down or not.
			c := g.fresh()
			t = g.of("int8", "int16", "int")
			g.line("%s, %s := %s.Or%s(%s, %s(%s), %s)", a, c, g.solid("Duo"), g.of("", "["+t+"]"), g.expr("bool"), t, g.solid(t), g.expr("int8"))
			g.line("%s := %s > 0", b, c)
			g.declare(a, t)
			g.declare(b, "bool")
			return
		}
		g.declare(a, t)
		name := g.fresh()
		g.line("%s := %s == nil", name, b)
		g.declare(name, "bool")
	case 28:
		// Two places change theirs.
		a, t := g.place()
		for range 5 {
			if b, u := g.place(); t == u && a != "_" && b != "_" {
				g.line("%s, %s = %s, %s", a, b, b, a)
				return
			}
		}
	case 0, 1, 2:
		t, name := g.typ(), g.fresh()
		if g.Intn(5) == 0 {
			g.line("var %s %s", name, t)
		} else {
			g.line("var %s %s = %s", name, t, g.expr(t))
		}
		g.declare(name, t)
	case 3, 4:
		to, t := g.place()
		g.line("%s = %s", to, g.expr(t))
	case 5:
		to, t := g.place()
		if isInt(t) {
			if g.Intn(8) == 0 {
				g.line("%s %s= %s", to, g.of("<<", ">>"), g.count())
				return
			}
			g.line("%s %s= %s", to, g.of("+", "-", "*", "&", "|", "^", "&^", "<<", ">>", "/", "%"), g.solid(t))
		} else if t == "float64" {
			o := g.of("+", "-", "*", "/")
			if o == "*" || o == "/" {
				if value := to + " " + o + " " + g.solid(t); fuses {
					g.line("%s = %s", to, g.once(30, value))
					return
				}
			}
			g.line("%s %s= %s", to, o, g.solid(t))
		} else {
			g.line("%s = %s", to, g.expr(t))
		}
	case 6:
		if to, t := g.place(); isInt(t) || t == "float64" {
			g.line("%s%s", to, g.of("++", "--"))
		}
	case 7:
		places, types := g.several(2+g.Intn(2), lists...)
		var values []string
		check := ""
		for _, t := range types {
			values = append(values, g.expr(t))
		}
		if g.Intn(6) == 0 && !g.loop {
			v := g.own(lists...)
			item := g.expr(elem(v.typ))
			ends, made := []string{v.name, v.name + "[0]"}, []string{fmt.Sprintf("%s{%s, %s}", v.typ, item, item), g.expr(elem(v.typ))}
			if g.Intn(2) == 0 {
				slices.Reverse(ends) // The old slice is written into before the new one is there.
				slices.Reverse(made)
			} else {
				g.shares = true
			}
			places, values = append(append(ends[:1:1], places...), ends[1]), append(append(made[:1:1], values...), made[1])
			check = fmt.Sprintf("if %s[0] != %s[1] {\npanic(\"written into the new one\")\n}\n", v.name, v.name)
		}
		g.line("%s = %s", strings.Join(places, ", "), strings.Join(values, ", "))
		g.out.WriteString(check)
	case 8, 9:
		if g.depth > 3 {
			return
		}
		g.line("if %s {", g.expr("bool"))
		g.block(n)
		if g.Intn(2) == 0 {
			g.line("} else {")
			g.block(n)
		}
		g.line("}")
	case 10:
		if g.depth > 3 {
			return
		}
		i := g.fresh()
		t := g.of("int", "uint8", "int8")
		g.looped(fmt.Sprintf("for %s := %s(%s); %s < 5; %s++", i, t, g.of("0", "1", "3"), i, i), n, variable{name: i, typ: t, fixed: true})
	case 11:
		if g.depth > 3 {
			return
		}
		// Changing the variable of a loop over a number doesn't change the loop.
		i := g.fresh()
		t := g.of("int", "uint8", "int8", "Count")
		g.looped(fmt.Sprintf("for %s := range %s %% 6", i, g.solid(t)), n, variable{name: i, typ: t})
	case 12:
		if g.depth > 3 {
			return
		}
		i, x := g.fresh(), g.fresh()
		t := g.of("[]int", "[3]int", "[]Point")
		xs := g.solid(t)
		for _, v := range g.vars {
			if v.owned && g.Intn(2) == 0 {
				// Reads what the loop itself writes.
				t, xs = v.typ, v.name
				g.line("for %s, %s := range %s {", i, x, xs)
				g.line("%s[%s] = %s", xs, i, x)
				g.line("%s[len(%s)-1-%s] = %s", xs, xs, i, x)
				g.line("}")
				return
			}
		}
		if t == "[3]int" {
			name := g.fresh()
			g.line("%s := %s", name, xs)
			g.declare(name, t)
			xs = name
			if g.Intn(3) == 0 {
				// Go loops over a copy of an array, so the last item is still the old one.
				last := g.fresh()
				g.line("%s := %s[2]", last, xs)
				g.line("for %s, %s := range %s {\n%s[2-%s] = %s\n}", i, x, xs, xs, i, x)
				g.line("if %s[0] != %s {\npanic(\"not copied\")\n}", xs, last)
				return
			}
		}
		switch g.Intn(3) {
		case 0:
			g.looped(fmt.Sprintf("for %s := range %s", i, xs), n, variable{name: i, typ: "int"})
		case 1:
			g.looped(fmt.Sprintf("for _, %s := range %s", x, xs), n, variable{name: x, typ: elem(t)})
		default:
			g.looped(fmt.Sprintf("for %s, %s := range %s", i, x, xs), n, variable{name: i, typ: "int"}, variable{name: x, typ: elem(t)})
		}
	case 13:
		if g.depth > 3 {
			return
		}
		was, early := g.noBreak, g.early
		g.noBreak = true
		g.early = early || g.Intn(3) == 0
		defer func() { g.noBreak, g.early = was, early }()
		if g.Intn(2) == 0 {
			g.line("switch {")
			for range 1 + g.Intn(3) {
				g.line("case %s:", g.solid("bool"))
				g.breaks()
				g.block(1)
			}
		} else {
			t := g.of("int", "int8", "Color")
			g.line("switch %s {", g.solid(t))
			if g.Intn(2) == 0 {
				g.line("default:")
				g.block(1)
			}
			if t == "Color" {
				g.line("case Red, %s:", g.of("Green", `"none"`))
				g.block(1)
				g.line("case Blue:")
			} else {
				g.line("case 1, %s:", g.solid(t))
				g.block(1)
				g.line("case %s:", g.solid(t))
			}
			g.block(1)
		}
		g.line("}")
	case 14, 15:
		// A slice of its own, which can change.
		for _, v := range g.vars {
			if v.owned && !g.loop && g.Intn(3) > 0 {
				t := elem(v.typ)
				switch g.Intn(4) {
				case 0:
					g.line("%s = append(%s, %s, %s)", v.name, v.name, g.expr(t), g.expr(t))
				case 1:
					g.line("%s = append(%s, %s...)", v.name, v.name, g.solid(v.typ))
				case 2:
					g.line("copy(%s, %s)", v.name, g.solid(v.typ))
				default:
					g.line("%s = append(%s, %s)", v.name, v.name, g.expr(t))
				}
				return
			}
		}
		t, name := g.of("[]int", "[]uint8", "[]Point"), g.fresh()
		if r := g.results[0]; r == "[]int" || r == "[]uint8" || r == "[]Point" {
			t = r // So that the result shows what happened to it.
		}
		switch g.Intn(4) {
		case 0:
			g.line("var %s %s", name, t)
		case 1:
			g.line("%s := make(%s, %d)", name, t, g.Intn(4))
		case 2:
			g.line("%s := make(%s, %s%%5, 8)", name, t, g.solid("uint8"))
		default:
			g.line("%s := append(%s(nil), %s...)", name, t, g.solid(t))
		}
		g.line("%s = append(%s, %s)", name, name, g.expr(elem(t)))
		g.vars = append(g.vars, variable{name: name, typ: t, owned: true})
	case 16:
		if g.loop {
			g.line("if %s {", g.solid("bool"))
			if g.early {
				g.leave()
			} else if g.noBreak {
				g.line("continue")
			} else {
				g.line("%s", g.of("break", "continue"))
			}
			g.line("}")
			return
		}
		g.line("if %s {", g.solid("bool"))
		g.leave()
		g.line("}")
	case 23:
		// Two results from math/bits.
		w := g.of("", "32", "64")
		a, c, t := g.fresh(), g.fresh(), keep("uint"+w)
		x, y := g.expr("uint"+w), g.expr("uint"+w)
		switch g.Intn(3) {
		case 0:
			g.line("%s, %s := bits.Mul%s(%s(%s), %s(%s))", a, c, w, t, x, t, y)
		case 1:
			g.line("%s, %s := bits.Div32(%s(%s), %s(%s), %s(%s))", a, c, keep("uint32"), g.expr("uint8"), keep("uint32"), g.expr("uint32"), keep("uint32"), g.solid("uint32"))
			t = keep("uint32")
		default:
			g.line("%s, %s := bits.%s%s(%s(%s), %s(%s), %s(%s&1))", a, c, g.of("Add", "Sub"), w, t, x, t, y, t, g.solid("uint8"))
		}
		for _, v := range []string{a, c} {
			// In a type that everything else can use.
			name := g.fresh()
			g.line("%s := %s(%s)", name, strings.ReplaceAll(t, "\x00", ""), v)
			g.declare(name, strings.ReplaceAll(t, "\x00", ""))
		}
	case 17:
		q, r, e := g.fresh(), g.fresh(), g.fresh()
		g.line("%s, %s, %s := apart(%s, %s)", q, r, e, g.expr("int8"), g.expr("int8"))
		g.declare(q, "int8")
		g.declare(r, "int8")
		name := g.fresh()
		g.line("%s := %s %s nil", name, e, g.of("==", "!="))
		g.declare(name, "bool")
	case 18:
		if g.Intn(3) == 0 {
			g.line("if %s {", g.solid("bool"))
			g.line("%s", g.of(`panic("no")`, `panic(fmt.Sprintf("%v", `+g.solid("int")+"))", "panic(ErrBad)"))
			g.line("}")
		}
	case 19:
		// A name that hides another one.
		if len(g.vars) > 0 {
			v := g.vars[g.Intn(len(g.vars))]
			if !v.owned && !v.fixed && g.depth < 3 {
				g.line("{")
				g.line("%s := %s", v.name, v.name)
				g.line("_ = %s", v.name)
				was := g.named
				g.named = was && v.name[0] != 'x'
				g.block(2)
				g.named = was
				g.line("}")
			}
		}
	case 20:
		if g.Intn(8) == 0 && !g.loop {
			g.shares = true
			v := g.own("[]int")
			g.line("%s, %s[0] = row(%s)", v.name, v.name, g.expr("int"))
			return
		}
		places, _ := g.several(2, "[]int")
		g.line("%s = two(%s, %s)", strings.Join(places, ", "), g.expr("int"), g.expr("int"))
	case 21:
		if g.depth > 3 {
			return
		}
		if g.Intn(4) == 0 {
			// Go only looks at the row if its length isn't constant, as in the type of a type parameter.
			rows, k, i := g.fresh(), g.fresh(), g.fresh()
			g.line("%s, %s := [][3]int{%s, %s}, %s", rows, k, g.solid("[3]int"), g.build("[3]int"), g.solid("uint8"))
			g.looped(fmt.Sprintf("for %s := range %s[%s&3]", i, rows, k), n, variable{name: i, typ: "int"})
			return
		}
		if g.Intn(3) == 0 {
			places, _ := g.several(1, "[]int")
			g.looped(fmt.Sprintf("for %s = range (%s %% 6)", places[0], g.solid("int")), n)
			return
		}
		t, xs := g.of("[]int", "[3]int"), g.fresh()
		g.line("%s := %s", xs, g.of(g.solid(t), g.build(t)))
		g.declare(xs, t)
		places, _ := g.several(2, "[]int")
		g.looped(fmt.Sprintf("for %s = range %s", strings.Join(places, ", "), xs), n)
	case 22:
		if g.Intn(3) == 0 {
			g.share(g.own(lists...))
		}
	}
}

func (g *gen) domain(t string) string {
	switch t {
	case "float64":
		return g.of("holdsup.Any()", "holdsup.Float(-1000, 1000)", "holdsup.Whole(-20, 20)", "holdsup.Any()")
	case "bool":
		return "holdsup.Any()"
	case "Color":
		return `holdsup.OneOf(Red, Blue, "none")`
	case "Point":
		return fmt.Sprintf(`holdsup.Struct(holdsup.Fields{"X": %s, "Y": holdsup.Any(), "Z": %s})`, g.domain("int16"), g.domain("float64"))
	case "Box":
		return fmt.Sprintf(`holdsup.Struct(holdsup.Fields{"Tag": %s, "On": holdsup.Any(), "Size": holdsup.Any(), "Point": %s})`, g.domain("Color"), g.domain("Point"))
	case "Case":
		return fmt.Sprintf(`holdsup.Struct(holdsup.Fields{"N": holdsup.Any(), "Cells": holdsup.Any(), "Box": %s})`, g.domain("Box"))
	case "Duo", "Grid":
		return "holdsup.Any()"
	case "[3]int":
		return "holdsup.Array(" + g.domain("int") + ")"
	}
	if t[0] == '[' {
		return fmt.Sprintf("holdsup.Slice(%s, %d, 5)", g.domain(elem(t)), g.Intn(2))
	}
	if _, signed := width(t); signed {
		return g.of("holdsup.Any()", "holdsup.Int(-9, 9)", "holdsup.Int(-100, 100)")
	}
	return g.of("holdsup.Any()", "holdsup.Int(0, 9)")
}

func main() {
	seed, _ := strconv.ParseInt(os.Args[1], 10, 64)
	n, _ := strconv.Atoi(os.Args[2])
	dir := os.Args[3]
	g := &gen{Rand: rand.New(rand.NewSource(seed))}
	lang := "1.27"
	if !latest {
		lang = strings.TrimPrefix(version.Lang(runtime.Version()), "go")
	}
	var proofs strings.Builder
	proofs.WriteString("//go:build holdsup\n\npackage fuzz\n\nimport (\n\t\"github.com/derpx06/holdsup/frontends/go\"\n\t\"errors\"\n\t\"fmt\"\n\t\"math\"\n\t\"math/bits\"\n\t\"cmp\"\n\t\"slices\"\n\t\"strconv\"\n\t\"strings\"\n\t\"unicode\"\n\t\"unicode/utf8\"\n)\n\nvar _, _, _, _ = strconv.Itoa, strings.Index, unicode.IsSpace, utf8.ValidString\nvar _, _, _, _ = math.Pi, errors.New, fmt.Errorf, bits.Len\nvar _, _ = cmp.Less[int], slices.Max[[]int]\n")
	var code strings.Builder
	if latest {
		code.WriteString(prelude + slicesPrelude + textsPrelude)
	} else {
		code.WriteString(newer.ReplaceAllString(prelude, "") + slicesPrelude + textsPrelude)
	}
	shares := 0
	for i := range n {
		f := function{name: fmt.Sprintf("f%d", i), params: []variable{{name: "a0", typ: "int8"}}}
		for k := range 1 + g.Intn(3) {
			f.params = append(f.params, variable{name: fmt.Sprintf("a%d", k+1), typ: g.typ()})
		}
		f.results = []string{g.typ()}
		if g.Intn(4) == 0 {
			f.results[0] = g.of("[]int", "[]uint8", "[]Point")
		}
		for g.Intn(4) == 0 {
			f.results = append(f.results, g.of(g.scalar(), "error"))
		}
		// Some functions are one operator on the inputs, so that nothing hides its result.
		short := g.Intn(4) == 0
		if short {
			f.params = f.params[:1]
			for k, t := range []string{g.scalar(), g.of(ints...), "float64", "float64"} {
				f.params = append(f.params, variable{name: fmt.Sprintf("a%d", k+1), typ: t})
			}
			f.results = []string{g.scalar()}
		}
		g.vars, g.results, g.depth, g.loop, g.shares, g.joins, g.params = append([]variable{}, f.params...), f.results, 0, false, false, false, nil
		if g.Intn(3) == 0 {
			g.params = map[string]string{"[3]int": "A", "[]int": "L", "[]uint8": "B", "[]Point": "P", "[]float64": "F", g.of("uint16", "int32", "int64", "uint32", "uint64"): "N"}
		}
		var params, inputs []string
		for _, p := range f.params {
			params = append(params, p.name+" "+p.typ)
			inputs = append(inputs, fmt.Sprintf("%q: %s", p.name, g.domain(p.typ)))
		}
		g.out.Reset()
		count := len(g.vars)
		names := slices.Clone(f.results)
		if g.named = !short && g.Intn(3) == 0; g.named {
			for k, t := range f.results {
				names[k] = fmt.Sprintf("x%d %s", k, t)
				if t != "error" {
					g.vars = append(g.vars, variable{name: fmt.Sprintf("x%d", k), typ: t})
				}
			}
		}
		g.line("(%s) (%s) {", strings.Join(params, ", "), strings.Join(names, ", "))
		g.budget = 4
		if short {
			g.depth = 4
			g.line("return %s", g.compound(f.results[0]))
			g.depth = 0
		} else {
			for range 2 + g.Intn(5) {
				g.stmt()
			}
			g.budget = 4
			g.leave()
		}
		g.line("}")
		body, list, args := g.generic(g.out.String())
		fmt.Fprintf(&code, "\nfunc %s%s%s", f.name, list, body)
		f.name += args
		g.vars, g.params = g.vars[:count], nil
		g.budget = 6
		// Rules see the results too.
		var results []string
		for k, t := range f.results {
			results = append(results, fmt.Sprintf("r%d %s", k, t))
		}
		may := g.expr("bool")
		for k, t := range f.results {
			if t != "error" {
				g.vars = append(g.vars, variable{name: fmt.Sprintf("r%d", k), typ: t})
			}
		}
		fmt.Fprintf(&proofs, "\nvar _ = holdsup.Contract(%s, holdsup.Spec{\n\tInputs: holdsup.Inputs{%s},\n\tEnsures: holdsup.Rules{\"rule\": func(%s) bool { return %s }},\n\tMayPanic: func(%s) bool { return %s },\n})\n",
			f.name, strings.Join(inputs, ", "), strings.Join(append(results, params...), ", "), g.expr("bool"), strings.Join(params, ", "), may)
		// Later functions call only small ones, or the programs would grow without end.
		if g.shares {
			shares++
		} else if !g.joins && len(g.funcs) < 8 && len(f.params) < 4 && !short {
			g.funcs = append(g.funcs, f)
		}
	}
	for i := range n / 3 {
		body, proof := g.slices(fmt.Sprintf("u%d", i))
		code.WriteString(body)
		proofs.WriteString(proof)
	}
	for i := range n / 3 {
		body, proof := g.text(fmt.Sprintf("t%d", i))
		if g.shares {
			shares++
		}
		code.WriteString(body)
		proofs.WriteString(proof)
	}
	// All of them have to be refused. They count halves of the smallest number, so rounding once changes every fourth result.
	for i := 0; fuses && i < n/50; i++ {
		z := "float64(float64(b) / 0x1p1000 / 0x1p75)"
		sum := g.of("x / 0x1p75 + "+z, z+" - x * 0x1p-75", "-(x / -0x1p75) - "+z, fmt.Sprintf("over%d(x, 0x1p75) + %s", i, z), fmt.Sprintf("over%d(x, 0x1p75) - %s", i, z))
		if g.Intn(4) == 0 {
			sum = "x + " + z
			fmt.Fprintf(&code, "\nfunc j%d(a, b uint8) float64 {\nx := float64(float64(a) / 0x1p1000)\nx /= 0x1p75\nreturn %s\n}\n", i, sum)
		} else {
			fmt.Fprintf(&code, "\nfunc over%d(x, y float64) float64 { return x / y }\n\nfunc j%d(a, b uint8) float64 {\nx := float64(float64(a) / 0x1p1000)\nreturn %s\n}\n", i, i, sum)
		}
		fmt.Fprintf(&proofs, "\nvar _ = holdsup.Contract(j%d, holdsup.Spec{\n\tInputs: holdsup.Inputs{\"a\": holdsup.Any(), \"b\": holdsup.Any()},\n\tEnsures: holdsup.Rules{\"rule\": func(r float64, a, b uint8) bool { return r >= 0 }},\n})\n", i)
	}
	for name, text := range map[string]string{"go.mod": "module example.com/generated\n\ngo " + lang + "\n", "fuzz.go": code.String(), "fuzz_holdsup_test.go": strings.ReplaceAll(proofs.String(), "\x00", "")} {
		if err := os.WriteFile(filepath.Join(dir, name), []byte(text), 0o644); err != nil {
			fmt.Fprintln(os.Stderr, err)
			os.Exit(1)
		}
	}
	fmt.Println(shares)
}
