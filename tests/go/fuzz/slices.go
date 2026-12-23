package main

import (
	"fmt"
	"slices"
	"strings"
)

// Functions that do little but use a few slices again and again: give them a second name, cut them, write into them. Go lets all names see that.
// holdsup's model has only values, so it must refuse whatever would show the difference. What it does read has to match.

const slicesPrelude = `
func digest(xs []int) (s int) {
	for _, x := range xs {
		s = s*3 + x
	}
	return s*5 + len(xs)
}

func digests(rows [][]int) (s int) {
	for _, r := range rows {
		s = s*7 + digest(r)
	}
	return s
}

func doubled(xs []int) (out []int) {
	for _, x := range xs {
		out = append(out, x*2)
	}
	return
}

func counted(xs []int, n int) ([]int, int) {
	out := make([]int, 0, 6)
	out = append(out, xs...)
	return append(out, n), len(xs)
}

func start(xs []int) (out []int) {
	out = xs[:len(xs)/2]
	return out
}

func either(xs []int, n int) []int {
	if n == 7 {
		return xs[:len(xs)/2]
	}
	out := []int{n}
	out[0]++
	return append(out, n, 1)
}

func halves(xs []int) ([]int, []int) {
	out := slices.Clone(xs)
	out = append(out, 1)
	return out[:1], out[1:]
}

func inside(xs []int) [][]int { return [][]int{xs} }
`

// number is an int. It can come from a function literal that reads one of the lists.
func (g *gen) number() string {
	if len(g.lits) > 0 && g.Intn(3) == 0 {
		return g.of(g.lits...)
	}
	return g.of("n", "i", "n+1", "s", fmt.Sprint(g.Intn(9)))
}

// reads writes a function literal over one of the lists, or over another literal, and gives a call of it.
func (g *gen) reads(lists []string) string {
	name, v := g.fresh(), g.of(lists...)
	what := g.of("digest("+v+")", "digest("+v+")", v+"[0]", v+"[len("+v+")-1]")
	safe := "if len(" + v + ") == 0 { return 0 }; "
	if len(g.lits) > 0 && g.Intn(3) == 0 {
		what, safe = g.of(g.lits...)+" + 1", ""
	}
	// Some of them tell the difference for few inputs only.
	if g.Intn(4) == 0 {
		what = "n / 7 * (" + what + ")"
	}
	g.line("%s := func() int { %sreturn %s }", name, safe, what)
	return name + "()"
}

// part is one that is always inside of the list.
func (g *gen) part(v string) string {
	return v + g.of("", "[:0]", "[1:]", "[:1]", "[len("+v+")/2:]", "[:len("+v+")/2]", "[:len("+v+")-1]", "[1:len("+v+")]")
}

func (g *gen) newList(lists []string) string {
	switch g.Intn(18) {
	case 5:
		return "doubled(" + g.part(g.of(append(lists, "xs")...)) + ")"
	case 16, 17:
		// Behind a new list or, with `start`, into an old one.
		out := fmt.Sprintf(g.of("doubled(%s)", "doubled(%s)", "start(%s)", "either(%s, n)"), g.part(g.of(append(lists, "xs")...)))
		for range 1 + g.Intn(2) {
			out = "append(" + out + ", " + g.number() + ")"
		}
		return out
	case 6:
		return fmt.Sprintf(g.of("start(%s)", "either(%s, n)"), g.of(append(lists, "xs")...))
	case 0, 7, 8:
		return fmt.Sprintf("make([]int, %d, %d)", 1+g.Intn(3), 3+g.Intn(4))
	case 1, 9, 10:
		return "slices.Clone(" + g.part(g.of(append(lists, "xs")...)) + ")"
	case 2, 11, 12:
		return "append([]int{}, " + g.part(g.of(append(lists, "xs")...)) + "...)"
	}
	return fmt.Sprintf("[]int{%s, %s, %s}", g.number(), g.number(), g.number())
}

// reuse writes a block that uses these lists, and then looks at all of them.
func (g *gen) reuse(lists []string, depth, n int) {
	outer := g.lits
	defer func() { g.lits = outer }()
	for range n {
		if len(g.lits) == 0 && g.Intn(2) == 0 || g.Intn(5) == 0 {
			g.lits = append(slices.Clone(g.lits), g.reads(lists))
		}
		v, w := g.of(lists...), g.of(append(lists, "xs")...)
		// Most of what follows needs two items. A panic would hide the rest.
		g.line("if len(%s) < 2 {", v)
		g.line("%s", g.of("return nil, s", v+" = []int{"+g.number()+", 3}", v+" = append("+v+", 6, "+g.number()+")", "return nil, 1"))
		g.line("}")
		if w != "xs" && w != v && g.Intn(2) == 0 {
			w = v
		}
		g.line("if len(%s) > 1 {", w)
		switch g.Intn(32) {
		case 0:
			g.line("%s = %s", v, g.part(v))
		case 1:
			g.line("%s = append(%s, %s)", v, g.part(v), g.number())
		case 2:
			g.line("%s = append(%s, %s...)", v, g.part(v), g.part(w))
		case 3, 4:
			g.line("%s[%s] = %s", v, g.of("0", "1", "len("+v+")-1"), g.number())
		case 5:
			g.line("s, %s = %s[len(%s)-1], %s[:len(%s)-1]", v, v, v, v, v)
		case 16:
			g.line(g.of("s, %[1]s = %[1]s[1], append(%[1]s[:1], %[2]s)", "%[1]s, s = append(%[1]s[:1], %[2]s), %[1]s[1]", "%[1]s[1], %[1]s = %[2]s, %[1]s[1:]", "%[1]s, %[1]s[1] = %[1]s[1:], %[2]s"), v, g.number())
		case 19, 23, 24:
			g.line(g.of("%[1]s, s = append(%[2]s, %[3]s), s + %[3]s", "s, %[1]s = %[3]s, append(%[2]s, %[4]s)", "%[1]s[%[3]s], %[1]s = s, append(%[2]s, 1)", "%[1]s, s = append(%[2]s, %[1]s[1:]...), s - 2*max(%[3]s, 1)"), v, v+g.of("[:0]", "[:1]", "[:len("+v+")-1]", "[1:]"), g.of(append(g.lits, "n")...), g.number())
		case 20:
			g.line("for _, x := range append(%s, %s) {", g.of(v, v, g.part(v)), g.number())
			g.line("s = s*2 + x")
			g.reuse(lists, 0, g.Intn(2))
			g.line("}")
		case 21:
			// The new list of each round takes the place of the last one.
			name, look := g.fresh(), ""
			made := name + " := " + g.of(g.newList(lists), g.newList(lists), g.part(w))
			before := g.Intn(5) == 0
			if before {
				g.line("%s", made)
			}
			g.line("for range 2 {")
			if !before {
				g.line("%s", made)
			}
			g.reuse(append(slices.Clone(lists), name), 0, g.Intn(2))
			switch g.Intn(6) {
			case 0:
				look = g.reads([]string{name})
			case 1:
				kept := g.fresh()
				g.line("%s := %s", kept, g.part(name))
				look = "digest(" + kept + ")"
			case 2:
				look = "digest(" + name + ")"
			}
			g.line("%s = %s", v, name)
			g.line("if len(%s) > 0 {", v)
			g.line("%s[0] = %s", v, g.number())
			g.line("}")
			if look != "" {
				g.line("s += %s", look)
			}
			g.line("s += digest(%s) - digest(%s)", v, w)
			g.line("}")
		case 22:
			name, end := g.fresh(), g.fresh()
			made, look := fmt.Sprintf("counted(%s, n)", g.of(w, "xs")), end
			if g.Intn(3) == 0 {
				made, look = fmt.Sprintf("halves(%s)", g.of(w, "xs")), "digest("+end+")"
			}
			g.line("%s, %s := %s", name, end, made)
			g.reuse(append(slices.Clone(lists), name), 0, 1+g.Intn(2))
			g.line("s += %s", look)
		case 17, 18:
			if name := g.fresh(); w != "xs" || g.Intn(2) == 0 {
				g.line("%s := %s", name, g.part(w))
				g.reuse(append(slices.Clone(lists), name), 0, 1)
			}
		case 25, 26:
			if i := slices.IndexFunc(lists, func(o string) bool { return o != v }); i >= 0 {
				w := lists[i]
				g.line("if len(%s) > 0 {", w)
				g.line(g.of("%[1]s, %[2]s = %[2]s, %[1]s", "%[1]s, %[2]s = %[2]s, %[1]s", "%[1]s, %[2]s = %[2]s, %[1]s", "%[1]s, %[2]s = %[2]s, %[2]s", "%[1]s, %[2]s = %[2]s[:1], %[1]s"), v, w)
				g.line("%s[%s] = %s", g.of(v, w), "0", g.number())
				g.line("}")
			}
		case 27:
			g.line("%s = %s", v, fmt.Sprintf(g.of("doubled(%s)", "doubled(%s)", "either(%s, n)", "start(%s)"), g.part(v)))
		case 30:
			name := g.fresh()
			g.line("%s := %s", name, fmt.Sprintf(g.of("doubled(%s)", "start(%s)", "either(%s, n)", "inside(%s)[0]"), v))
			g.line("%s[0] = %s", v, g.number())
			g.line("s += digest(%s)", name)
		case 29:
			g.line("rows = append(rows, %s)", g.of(v, v, v+"[1:]"))
			g.line("%s = %s", v, fmt.Sprintf(g.of("doubled(%s)", "either(%s, n)", "append(doubled(%s), n)", "start(%s)"), g.of(v, "xs")))
			g.line("%s = append(%s, %s)", v, v, g.number())
		case 28:
			g.line("rows = append(rows, inside(%s)...)", g.part(w))
			if w != "xs" && g.Intn(2) == 0 {
				g.line("%s = %s", w, g.newList(lists))
			}
		case 6:
			g.line("rows = append(rows, %s)", g.of(w, g.part(w)))
			if w != "xs" && g.Intn(2) == 0 {
				g.line("%s = %s", w, g.of("nil", g.newList(lists), w+"[:0]"))
			}
		case 7:
			g.line("%s = %s", v, g.of(g.newList(lists), g.part(w)))
		case 8:
			g.line("copy(%s, %s)", v, g.part(w))
		case 9:
			g.line("s += digest(%s)", g.part(w))
		case 10:
			if g.Intn(3) == 0 {
				g.line("return append(%s, %s...), s", g.part(v), g.part(w))
			} else if g.Intn(2) == 0 {
				g.line("return append(%s, %s), %s", g.part(v), g.number(), g.of("s", w+"[1]", g.number()))
			}
		default:
			if depth > 0 {
				inner := lists
				if name := g.fresh(); g.Intn(2) == 0 {
					inner = append(slices.Clone(lists), name)
				}
				switch g.Intn(4) {
				case 0:
					g.line("if %s > %s {", g.number(), g.number())
				case 1:
					g.line("for range %d {", 2+g.Intn(2))
				default:
					g.line("for _, x := range %s {", g.part(w))
					g.line("s += x")
				}
				if len(inner) > len(lists) {
					g.line("%s := %s", inner[len(lists)], g.of(g.newList(lists), g.newList(lists), g.part(w)))
				}
				g.reuse(inner, depth-1, 1+g.Intn(2))
				g.line("}")
			}
		}
		g.line("}")
	}
	for _, f := range g.lits[len(outer):] {
		g.line("s += %s", f)
	}
	for _, v := range lists {
		if g.Intn(3) > 0 {
			g.line("s = s*3 + digest(%s)", v)
		} else {
			g.line("s += len(%s)", v)
		}
	}
	g.line("s += digests(rows) + digest(xs)")
}

// slices gives the code of one such function, and its contract.
func (g *gen) slices(name string) (string, string) {
	g.out.Reset()
	g.lits = nil
	g.line("\nfunc %s(xs []int, i, n int) ([]int, int) {", name)
	g.line("s := 0")
	g.line("var rows [][]int")
	var lists []string
	if g.Intn(4) == 0 {
		// From here on, the parameter is a list of this function.
		if g.Intn(6) == 0 {
			g.reuse([]string{"xs"}, 0, 1)
		}
		made := "xs = " + g.of("slices.Clone(xs)", "slices.Clone(xs)", "doubled(xs)", "either(xs, n)", "start(xs)", "append([]int{}, xs...)")
		if g.Intn(8) == 0 {
			made = "if n != 7 {\n" + made + "\n}"
		}
		g.line("%s", made)
		lists = append(lists, "xs")
	}
	// Half of them are short: one list of its own, and a few statements. In a long one, there is nearly always something to refuse.
	if g.Intn(2) == 0 {
		v := g.fresh()
		g.line("%s := %s", v, g.newList(nil))
		lists = append(lists, v)
		if g.Intn(3) == 0 {
			v := g.fresh()
			g.line("%s := %s", v, g.newList(nil))
			lists = append(lists, v)
		}
		g.reuse(lists, 1, 1+g.Intn(2))
	} else {
		for range 1 + g.Intn(2) {
			v := g.fresh()
			g.line("%s := %s", v, g.of(g.newList(lists), g.newList(lists), g.part(g.of(append(lists, "xs")...))))
			lists = append(lists, v)
		}
		g.reuse(lists, 2, 1+g.Intn(4))
	}
	g.line("return %s, s", g.of(append(lists, "nil")...))
	g.line("}")
	return g.out.String(), strings.ReplaceAll(`
var _ = holdsup.Contract(NAME, holdsup.Spec{
	Inputs:   holdsup.Inputs{"xs": holdsup.Slice(holdsup.Int(-9, 9), 0, 4), "i": holdsup.Int(-9, 9), "n": holdsup.Int(-9, 9)},
	Ensures:  holdsup.Rules{"rule": func(r []int, s int, xs []int, i, n int) bool { return s != 5 }},
	MayPanic: func(xs []int, i, n int) bool { return true },
})
`, "NAME", name)
}
