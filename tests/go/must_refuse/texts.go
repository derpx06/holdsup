package must

import (
	"fmt"
	"io"
	"strconv"
	"strings"
	"unicode/utf8"
)

// Texts that holdsup can't work out exactly. All of the rules are true in Go.

func fraction(x int) string { return fmt.Sprintf("%.2f", float64(x)/3) }

func fractionAsIs(x int) string { return fmt.Sprint(float64(x) / 2) }

func formatted(x int) string { return strconv.FormatFloat(float64(x), 'f', 1, 64) }

func quoted(x int) string { return fmt.Sprintf("%q", strconv.Itoa(x)) }

func ofList(x int) string { return fmt.Sprint([]int{x}) }

func ofBytes(x int) string { return fmt.Sprintf("%s", []byte(strconv.Itoa(x))) }

func wrongVerb(x int) string {
	format := "%d"
	return fmt.Sprintf(format+"%s", x, x)
}

type grade int

func (g grade) String() string { return "grade " + strconv.Itoa(int(g)) }

func ofItsOwn(x int) string { return fmt.Sprintf("%v", grade(x)) }

func inItsOwnDigits(x int) string { return fmt.Sprintf("%d", grade(x)) }

type size struct{ w int }

func ofStruct(x int) string { return fmt.Sprintf("%v", size{x}) }

func widthFromAValue(x int) string { return fmt.Sprintf("%*d", 5, x) }

func twoFlags(x int) string { return fmt.Sprintf("%+05d", x) }

func byNumber(x int) string { return fmt.Sprintf("%[1]d %[1]d", x) }

func upperHex(x int) string { return fmt.Sprintf("%X", x) }

func zerosBeforeText(x int) string { return fmt.Sprintf("%05s", strconv.Itoa(x)) }

func inBase2(x int) string { return strconv.FormatInt(int64(x), 2) }

func digits17(x int) string { return strconv.Itoa(x + 10_000_000_000_000_000) }

func otherLetters(x int) string { return strings.ToUpper("é" + strconv.Itoa(x)) }

func paddedLetters(x int) string { return fmt.Sprintf("%6s", "é"+strconv.Itoa(x)) }

func eachLetter(x int) (n int) {
	for range "é" + strconv.Itoa(x) {
		n++
	}
	return
}

func asRunes(x int) int { return len([]rune("é" + strconv.Itoa(x))) }

func ofRune(x int) string { return string(rune(x + 200)) }

func split(x int) int { return len(strings.Split(strconv.Itoa(x)+",1", ",")) }

func fields(x int) int { return len(strings.Fields(strconv.Itoa(x) + " 1")) }

func parsed(x int) int {
	n, _ := strconv.Atoi(strconv.Itoa(x))
	return n
}

func contained(x int) bool { return strings.Contains("0123456789", strconv.Itoa(x)) }

func countedRunes(x int) int { return utf8.RuneCountInString(strconv.Itoa(x)) }

func byFunction(x int) string {
	return strings.Map(func(r rune) rune { return r + 1 }, strconv.Itoa(x))
}

func tooLong(x int) string {
	return strings.Repeat("ab", 65)[:x] + "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
}

func copiedBuilder(x int) string {
	var a strings.Builder
	a.WriteString("a")
	b := a
	return b.String()
}

type page struct{ out strings.Builder }

func builderInside(x int) string {
	var p page
	p.out.WriteString(strconv.Itoa(x))
	return p.out.String()
}

func builderGiven(x int) string {
	var b strings.Builder
	write(&b, x)
	return b.String()
}

func write(to io.Writer, x int) { fmt.Fprintf(to, "%d", x) }

func builderInLiteral(x int) string {
	var b strings.Builder
	add := func(s string) { b.WriteString(s) }
	add(strconv.Itoa(x))
	return b.String()
}

func writtenCount(x int) int {
	var b strings.Builder
	n, _ := b.WriteString(strconv.Itoa(x))
	return n
}

func spreadArguments(x int) string {
	args := []any{x}
	return fmt.Sprintf("%d", args...)
}

func formatFromAList(x int) string {
	formats := []string{"%d", "%d%%"}
	return fmt.Sprintf(formats[x%2], x)
}
