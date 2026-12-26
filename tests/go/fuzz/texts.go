package main

import (
	"fmt"
	"slices"
	"strings"
)

// Functions that make texts and take them apart, and that choose, keep and pass on functions.

const textsPrelude = `
var labels = []string{"zero", "one", "", "é"}

var codes = map[string]int{"a": 1, "ab": 2, "": 3}

var changes = map[string]func(string) string{
	"a":  strange,
	"ab": func(s string) string { return "<" + s + ">" },
	"":   func(s string) string { return s[len(s)/2:] },
}

var checks = []struct {
	name string
	is   func(int) bool
}{
	{"even", func(n int) bool { return n%2 == 0 }},
	{"small", isSmall},
}

type tally struct {
	n  int
	at [2]int
}

type Name string

func (n Name) Twice() string { return string(n) + string(n) }

func isSmall(n int) bool { return -4 < n && n < 4 }

func strange(s string) string {
	if len(s) > 2 {
		return s[1:]
	}
	return s + "."
}

func perByte(s string, f func(c byte, at int) string) (out string) {
	for i := range len(s) {
		out += f(s[i], i)
	}
	return
}

func orSelf[T any](f func(T) T, x T) T {
	if f == nil {
		return x
	}
	return f(x)
}

// odd makes broken characters likely: the first and the last byte of each kind, and a few letters.
func odd(s string) string {
	bs := []byte(s)
	for i := range bs {
		bs[i] = "\x7f\x80\x8f\x90\x9f\xa0\xbf\xc0\xc1\xc2\xdf\xe0\xe1\xec\xed\xee\xef\xf0\xf1\xf3\xf4\xf5\xff\x85aA0-=\v\t "[bs[i]%32]
	}
	return string(bs)
}

// real is a text with a few whole characters, white space among them, and one byte that can break them.
func real(s string) (out string) {
	for i := range len(s) {
		out += [...]string{"é", "\u0085", "\u00a0", "€", "\u2003", "\u200b", "\u3000", "\ud7ff", "\ufffd", "😀", "a", "K", " ", "\xe2", "\x80", "="}[s[i]%16]
	}
	return
}

// edge has the first and the last character of each length, and what is just not one any more.
func edge(s string) (out string) {
	for i := range len(s) {
		out += [...]string{"\xc1\xbf", "\xc2\x80", "\xdf\xbf", "\xe0\x9f\xbf", "\xe0\xa0\x80", "\xec\xbf\xbf", "\xed\x9f\xbf", "\xed\xa0\x80", "\xee\x80\x80",
			"\xf0\x8f\xbf\xbf", "\xf0\x90\x80\x80", "\xf4\x8f\xbf\xbf", "\xf4\x90\x80\x80", "\xf5\x80\x80\x80", "\xe2\x82", "\xf0\x9f\x98"}[s[i]%16]
	}
	return
}

// few has only two letters, so that most of what is looked for is there, and more than once.
func few(s string) (out string) {
	for i := range len(s) {
		out += string("ab"[s[i]%2])
	}
	return
}

// nearly gives what is nearly a number.
func nearly(s string) (out string) {
	for i := range len(s) {
		out += string("0123456789987650+-_x"[s[i]%20])
	}
	return
}

// edges has the first and the last letter or digit of each kind, and what stands next to them.
const edges = "/09:@AZ[` + "`" + `az{\x7f"

// atLimit gives the last number that fits in some size, or the first one that doesn't.
func atLimit(n int) string {
	return [...]string{"127", "128", "-128", "-129", "65535", "65536", "9223372036854775807", "9223372036854775808", "-9223372036854775808",
		"-9223372036854775809", "18446744073709551615", "18446744073709551616"}[uint(n)%12]
}

func surround(with string) func(string) string { return func(s string) string { return with + s + with } }
`

var plainTexts = []string{`""`, `"a"`, `"ab"`, `" "`, `"-"`, `"%"`, `"0"`, `"aab "`, `"é"`, `"A z\n"`, `"@Z[` + "`" + `az{"`, `"\x00"`, `"日本"`}

func (g *gen) known() string {
	return g.of(`"a"`, `"b"`, `"ab"`, `""`, `"-"`, `"0"`, `"1"`, `" "`, `"é"`, `"aa"`)
}

func (g *gen) whole() string {
	g.budget--
	if g.budget < 0 {
		return g.of("n", "n", "k", "3")
	}
	switch g.Intn(19) {
	case 0, 1:
		return "len(" + g.str() + ")"
	case 12:
		return "utf8.RuneCountInString(" + g.str() + ")"
	case 13, 17:
		return "strings." + g.of("Count", "Count", "Count", "Index", "LastIndex") + "(" + g.of("few(d)", "few(d)", g.str()) + ", " + g.of(`"a"`, `"é"`, `"aa"`, `"aba"`, `"\x80"`) + ")"
	case 14:
		return "strings.Index(" + g.of(g.str(), "d") + ", " + g.of("c", "d[len(d)/2:]", "d", g.str()) + ")"
	case 15:
		return "strings." + g.of(`IndexAny(`+g.str()+`, "a=\x7f")`, `IndexRune(`+g.str()+`, 'é')`, `IndexRune(`+g.str()+`, '\x7f')`)
	case 16, 18:
		return "len(" + g.of("strings.Split("+g.str()+`, "=")`, "strings.Split("+g.str()+`, "é")`, "strings.Fields("+g.str()+")", "[]rune("+g.str()+")", "[]rune("+g.str()+")", "[]rune("+g.str()+")") + ")"
	case 2:
		return "strings." + g.of("Index", "LastIndex") + "(" + g.str() + ", " + g.known() + ")"
	case 3:
		return "strings.IndexByte(" + g.str() + ", " + g.of("'a'", "'-'", "0x31") + ")"
	case 4:
		return "int(" + g.letter() + ")"
	case 5:
		return "n*k"
	case 6:
		return "int(b)"
	case 7:
		return "codes[" + g.str() + "]"
	case 8:
		return "slices.IndexFunc([]int{n, k, 7}, func(x int) bool { return x > " + g.of("n", "k", "3") + " })"
	}
	return g.of("n", "n", "n", "k", "-n", "n%7", "n/3", "0", "12")
}

// letter is a byte of a text, most of the time of one that has it.
func (g *gen) letter() string {
	if g.Intn(4) == 0 {
		return "b"
	}
	s := g.of(g.texts...)
	if g.Intn(3) == 0 {
		return `"0123456789abcdef"[uint(n)%16]`
	}
	return fmt.Sprintf("(%s + \"xyz\")[uint(%s)%%3]", s, g.of("n", "k"))
}

func (g *gen) holds() string {
	switch g.Intn(15) {
	case 0:
		return "ok"
	case 9:
		return g.of("utf8.ValidString("+g.str()+")", "utf8.ValidString("+g.str()+")", "utf8.RuneStart("+g.letter()+")", "utf8.RuneLen(rune(m%0x120000)) > k")
	case 10:
		return "strings." + g.of(`ContainsAny(`+g.str()+`, "0 =")`, `ContainsRune(`+g.str()+`, '€')`, `Contains(`+g.str()+`, `+g.str()+`)`)
	case 11:
		return "strings.EqualFold(" + g.str() + ", " + g.str() + ")"
	case 12, 14:
		return "unicode." + g.of("IsSpace", "IsSpace", "IsDigit", "IsLetter", "IsUpper", "IsLower") + "(rune(" + g.of(g.letter(), "edges[uint(n)%13]", "edges[uint(n)%13]", "n", "n/10-8", "'a'") + "))"
	case 13:
		return g.of("d", "c") + g.of(" < ", " == ", " > ") + g.of("c", g.str())
	case 1:
		return "n " + g.of("<", ">", "==") + " " + g.whole()
	case 2:
		return g.str() + g.of(" < ", " <= ", " > ", " >= ") + g.str()
	case 3:
		return "strings.Contains(" + g.str() + ", " + g.known() + ")"
	case 4:
		return "strings." + g.of("HasPrefix", "HasSuffix") + "(" + g.str() + ", " + g.of(g.known(), g.str()) + ")"
	case 5:
		return g.letter() + g.of(" == 'a'", " >= '0'", " != 32")
	case 6:
		return "checks[uint(n)%2].is(" + g.whole() + ")"
	}
	return g.str() + g.of(" == ", " != ") + g.of(g.known(), g.str())
}

// verb gives a verb of a format, and a value for it.
func (g *gen) verb() (string, string) {
	switch g.Intn(10) {
	case 0, 1:
		return g.of("%d", "%v", "%02d", "%5d", "%-4d", "%05d", "%+d", "%x", "%04x", "%+3d"), g.whole()
	case 2:
		return g.of("%d", "%03d", "%x", "%2x", "%v"), g.of("b", "m", "uint16(n)", "int8(k)", "uint64(m)")
	case 3, 6:
		return g.of("%t", "%v", "%6t"), g.of("ok", "n > 3")
	case 4:
		return "%c", g.of("b", "'a'", "'é'", "rune(n)", "0x110000", "rune(m)", "m%0x120000", "b", "0x7fe+k", "0xd7ff+k", "0xfffe+k", "0x10fffd+k")
	case 5:
		return "100%%%s", g.str()
	}
	return g.of("%s", "%v", "%s", "%4s", "%-5s", "%1s"), g.str()
}

func (g *gen) format() string {
	format, args := g.of("", "x", "é ", "%%", "[a]"), ""
	for range g.Intn(4) {
		v, a := g.verb()
		format, args = format+v+g.of("", ":", " "), args+", "+a
	}
	return `"` + format + `"` + args
}

func (g *gen) str() string {
	if g.budget--; g.budget < 0 {
		return g.of(g.texts...)
	}
	switch g.Intn(34) {
	case 0, 1:
		return g.of(plainTexts...)
	case 30, 31:
		return g.of("d", "d", "odd(d)", "real(d)", "edge(d)", "few(d)")
	case 33:
		return g.of("min", "max") + "(" + g.str() + ", " + g.str() + ")"
	case 32:
		return "string(unicode." + g.of("ToUpper", "ToLower") + "(rune(" + g.of(g.letter(), "edges[uint(n)%13]") + ")))"
	case 2, 3:
		return "strconv.Itoa(" + g.whole() + ")"
	case 4:
		return fmt.Sprintf(g.of("strconv.FormatInt(m, %s)", "strconv.FormatInt(int64(b), %s)", "strconv.FormatUint(uint64(m), %s)"), g.of("10", "16"))
	case 5:
		return "strconv.FormatBool(" + g.holds() + ")"
	case 6, 7, 8:
		return "fmt.Sprintf(" + g.format() + ")"
	case 9:
		return "fmt.Sprint(" + g.of(g.str(), "n", "ok") + ", " + g.of("n", "k", g.str()) + ", " + g.of("ok", "m", g.str()) + ")"
	case 10, 11, 12:
		return "(" + g.str() + " + " + g.str() + ")"
	case 13:
		return "strings." + g.of("TrimPrefix", "TrimSuffix") + "(" + g.str() + ", " + g.of(g.known(), g.str()) + ")"
	case 14:
		return "strings." + g.of("Trim", "TrimLeft", "TrimRight") + "(" + g.str() + ", " + g.of(`" "`, `"0a"`, `""`, `"-"`) + ")"
	case 15:
		return "strings.TrimSpace(" + g.str() + ")"
	case 16:
		return "strings." + g.of("ToUpper", "ToLower") + "(" + g.of(g.str(), g.str(), "\"@Z[`az{\"+c") + ")"
	case 17:
		return "strings.Repeat(" + g.str() + ", " + g.of("2", "3", "k", "n%3", "max(n, 0)") + ")"
	case 18:
		return "strings.ReplaceAll(" + g.str() + ", " + g.of(`"a"`, `"ab"`, `"aa"`, `"1"`, `" "`, `"é"`) + ", " + g.of(g.known(), g.str()) + ")"
	case 19:
		return "strings.Join([]string{" + g.str() + ", " + g.str() + "}, " + g.of(g.known(), g.str()) + ")"
	case 20:
		v := g.of(g.texts...)
		return v + g.of("[1:]", "[:1]", "[k:]", "[:len("+v+")/2]", "[len("+v+")/2:]", "[min(1, len("+v+")):]", "[k:n]", "[k:]", "[:]")
	case 21, 27, 28, 29:
		return "string(" + g.of("rune(b)", "'a'+rune(b%26)", "rune(n)", "rune(m)", "rune(m%0x120000)", "rune(0x7fe+k)", "rune(0xd7ff+k)", "rune(0xdffe+k)", "rune(0xfffe+k)", "rune(0x10fffd+k)", "[]rune{rune(m%0x20000), rune(n)}", "[]byte("+g.str()+")", "[]rune("+g.str()+")", "Name(c)", "append([]byte("+g.str()+"), "+g.str()+"...)", "append([]byte(nil), "+g.letter()+", 'x')") + ")"
	case 23:
		return "Name(" + g.str() + ").Twice()"
	case 24:
		if g.function != "" {
			return g.function + "(" + g.str() + ")"
		}
	case 25:
		return "perByte(" + g.str() + ", func(c byte, at int) string { return " + g.of("string(rune(c)) + "+g.known(), "strconv.Itoa(at)", `fmt.Sprintf("%02x", c)`, `pick(at > k, "", "-")`) + " })"
	case 22:
		if g.Intn(2) == 0 {
			return "changes[" + g.of("c", "strconv.Itoa(k)") + "](" + g.str() + ")" // nil for many
		}
		return "labels[uint(n)%4]"
	case 26:
		return "orSelf(" + g.of("nil", "strange", "changes[c]", "surround("+g.str()+")") + ", " + g.str() + ")"
	}
	return g.of(g.texts...)
}

// within writes a statement in a block of its own.
func (g *gen) within(depth int) {
	texts, function := g.texts, g.function
	g.textStmt(depth)
	g.texts, g.function = texts, function
}

func (g *gen) textStmt(depth int) {
	g.budget = 4
	s := g.of(g.texts[3:]...) // The others can't be changed.
	switch g.Intn(24) {
	case 17:
		v := g.fresh()
		g.line("%s, %sb, ok := strings.Cut(%s, %s)", v, v, g.str(), g.of(`"="`, `"é"`, `"\x80"`, "c", `""`))
		g.line("if ok {")
		g.line("%s = %sb + %s", s, v, v)
		g.line("}")
	case 18, 21:
		v := g.fresh()
		g.line("%s, %se := strconv.%s", v, v, fmt.Sprintf(g.of("Atoi(%s)", "Atoi(%s)", "ParseInt(%s, 10, 64)", "ParseInt(%s, 10, 8)", "ParseUint(%s, 10, 64)", "ParseUint(%s, 10, 16)", "ParseInt(%s, 10, 0)"),
			g.of("nearly(d)", "nearly(d)", "atLimit(n)", "atLimit(n)", "atLimit(n)", `"12" + nearly(d)`, `"-12" + nearly(d)`, `"6553" + nearly(d)`, `"922337203685477580" + nearly(d)`, `"-92233720368547758" + nearly(d)`, `"1844674407370955161" + nearly(d)`, g.str())))
		g.line("t += int(%s)", v)
		g.line("if %se != nil {", v)
		g.line("t ^= 1")
		g.line("}")
	case 22:
		g.line("t += strings.Count(few(d), %s) * 16", g.of(`"aa"`, `"aba"`))
	case 23:
		g.line("if utf8.ValidString(odd(d[:min(%s, len(d))])) {", g.of("1", "1", "2"))
		g.line("t ^= 32")
		g.line("}")
	case 19:
		v := g.fresh()
		g.line("%s, %sw := utf8.%s(%s)", v, v, g.of("DecodeRuneInString", "DecodeRuneInString", "DecodeLastRuneInString"), g.of("d", "odd(d)", "edge(d)", g.str()))
		g.line("t += int(%s)*8 + %sw", v, v)
	case 20:
		g.line("for i, x := range strings.%s {", g.of(`Split(odd(d), "=")`, `Split(d, "a")`, "Fields(real(d))", "Fields(odd(d))", "Fields("+g.str()+")"))
		g.line("%s = x + %s[:min(i, len(%s))]", s, s, s)
		g.line("}")
	case 0, 1:
		g.line("%s += %s", s, g.str())
	case 2:
		v := g.fresh()
		g.line("%s := %s", v, g.str())
		g.line("t -= len(%s)", v)
		g.texts = append(slices.Clone(g.texts), v)
	case 3:
		g.line("switch %s {", s)
		g.line("case %s:", g.of(`"a"`, `"1"`, `"ab"`))
		g.within(0)
		g.line("case %s, \"-\":", g.of(`""`, `"0"`, "c"))
		g.within(0)
		g.line("default:")
		g.within(0)
		g.line("}")
	case 4, 5:
		if depth > 0 {
			g.line("if %s {", g.holds())
			g.within(depth - 1)
			g.line("} else {")
			g.within(depth - 1)
			g.line("}")
			return
		}
		g.line("%s = %s", s, g.str())
	case 6:
		g.line("for i, r := range %s {", g.of(s, "d", "odd(d)", "edge(d)", g.str()))
		g.line("t += i + int(r)")
		if g.Intn(2) == 0 {
			g.line("if r == 'a' {")
			g.line("%s = %s", s, `"!"`)
			g.line("}")
		}
		g.line("}")
	case 7:
		g.line("for i := len(%[1]s) - 1; i >= 0; i-- {", s)
		g.line("t = t*3 + int(%s[i])", s)
		g.line("}")
	case 8, 9:
		w := g.fresh()
		g.line(g.of("var %s strings.Builder", "%s := strings.Builder{}"), w)
		for range 1 + g.Intn(4) {
			g.budget = 2
			g.line(g.of("%[1]s.WriteString(%[2]s)", "%[1]s.WriteByte(%[3]s)", "%[1]s.WriteRune(%[4]s)", "fmt.Fprintf(&%[1]s, %[5]s)", "fmt.Fprint(&%[1]s, n, %[2]s)", "%[1]s.Grow(8)", "if ok {\n%[1]s.Reset()\n}"), w, g.str(), g.letter(), g.of("'é'", "'a' + rune(b%3)", "rune(b)", "rune(m%0x120000)"), g.format())
		}
		g.line("t += %s.Len()", w)
		g.line("%s = %s.String()", s, w)
	case 10:
		v := g.fresh()
		g.line("var %s []string", v)
		g.line("if %s {", g.holds())
		g.line("%s = append(%s, %s)", v, v, g.str())
		g.line("}")
		g.line("%s = append(%s, %s)", v, v, g.str())
		g.line("%s = strings.Join(%s, %s)", s, v, g.known())
	case 11:
		v := g.fresh()
		g.line("var %s []byte", v)
		g.line("for i := range len(%s) {", s)
		g.line("if i%%2 == 1 {")
		g.line("%s = append(%s, %s)", v, v, g.of("'-'", g.letter()))
		g.line("}")
		g.line("%s = append(%s, %s[i])", v, v, s)
		g.line("}")
		g.line("%s = string(%s)", s, v)
	case 12, 13:
		g.function = ""
		v := g.fresh()
		g.line("%s := %s", v, g.of("strange", "surround(c)", "func(s string) string { return s + c }", "func(s string) string { return strconv.Itoa(len(s) + n) }"))
		g.line("if %s {", g.holds())
		g.line("%s = %s", v, g.of("surround("+g.str()+")", `func(s string) string { return strings.TrimPrefix(s, "a") }`, "strange"))
		g.line("}")
		g.line("%s = %s(%s)", s, v, s)
		g.function = v
	case 14:
		g.line("for _, x := range checks {")
		g.line("if x.is(%s) {", g.whole())
		g.line("%s += x.name", s)
		g.line("}")
		g.line("}")
	case 16:
		v := g.fresh()
		if g.Intn(8) == 0 {
			g.line("var %s strings.Builder", v)
			g.line("%sf := []func() int{func() int { return len(%s.String()) }}", v, v)
			g.line("%s.WriteString(%s)", v, g.str())
			g.line("t += %sf[0]()", v)
			g.shares = true
			break
		}
		g.line("%s := tally{n: k}", v)
		change := g.of("%s.n = n", "%s.n++", "%s.at[0] -= 3", "%s = tally{}", "for i := range 3 {\n%s.at[i%%2] += i\n}")
		if g.Intn(4) == 0 {
			g.line(change, v)
			g.shares = true
		}
		g.line("%s := []func() int{func() int { return k }, func() int { return %s.n*2 + %s.at[0] }}", v+"f", v, v)
		if g.Intn(3) == 0 {
			g.line(change, v)
			g.shares = true
		}
		g.line("t += %sf[1]() - %s.n", v, v)
	case 15:
		v := g.fresh()
		g.line("if %s, ok := changes[%s]; ok {", v, g.str())
		g.line("%s = %s(%s)", s, v, s)
		g.line("}")
	}
}

// text gives the code of one such function, and its contract.
func (g *gen) text(name string) (string, string) {
	g.out.Reset()
	g.texts, g.function, g.shares = []string{"c", `"x"`, "d", "s"}, "", false
	g.line("\nfunc %s(c, d string, n, k int, m int64, b uint8, ok bool) (string, int) {", name)
	g.budget = 6
	if g.Intn(4) > 0 {
		g.line("d = %s(d)", g.of("odd", "odd", "real", "edge", "edge", "few"))
	}
	g.line("t, s := 0, %s", g.str0())
	for range g.Intn(5) {
		g.textStmt(1)
	}
	g.budget = 3
	g.line("t += len(s)")
	g.line("return %s, t", g.of("s", g.str()))
	g.line("}")
	g.budget = 4
	g.texts, g.function = []string{"c", "r", "d"}, ""
	rule := g.holds()
	return g.out.String(), strings.ReplaceAll(strings.ReplaceAll(`
var _ = holdsup.Contract(NAME, holdsup.Spec{
	Inputs:   holdsup.Inputs{"c": holdsup.OneOf("a", "", "ab", " aAb1 ", "é-"), "d": holdsup.Texts{Max: 6}, "n": holdsup.Int(-12, 1200), "k": holdsup.Int(-2, 4), "m": holdsup.Any(), "b": holdsup.Any(), "ok": holdsup.Any()},
	Ensures:  holdsup.Rules{"rule": func(r string, t int, c, d string, n, k int, m int64, b uint8, ok bool) bool { return RULE }},
	MayPanic: func(c, d string, n, k int, m int64, b uint8, ok bool) bool { return true },
})
`, "NAME", name), "RULE", rule)
}

// str0 is the first text, which can only read the parameters.
func (g *gen) str0() string {
	all := g.texts
	g.texts = []string{"c", `"x"`, "d"}
	defer func() { g.texts = all }()
	return g.str()
}
