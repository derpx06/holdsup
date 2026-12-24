package must

import (
	"fmt"
	"strconv"
	"strings"
)

// Texts that are wrong for one input, or only for a few.

func negativeZeros(x int) string { return fmt.Sprintf("%03d", -hit(x)) }

func minusFive(x int) string { return fmt.Sprintf("%d.%02d", x/100, x%100) }

func sixty(seconds int) string {
	return fmt.Sprintf("%d:%02d", seconds/60, (seconds+59)%61)
}

func manyFiles(n int) string { return strconv.Itoa(n) + " files" }

func teen(n int) string {
	switch n % 10 {
	case 1:
		return strconv.Itoa(n) + "st"
	case 2:
		return strconv.Itoa(n) + "nd"
	case 3:
		return strconv.Itoa(n) + "rd"
	}
	return strconv.Itoa(n) + "th"
}

func commas(n int) string {
	s := strconv.Itoa(n)
	for i := len(s) - 3; i > 0; i -= 3 {
		s = s[:i] + "," + s[i:]
	}
	return s
}

func bytesNotLetters(x int) int { return len(strings.Repeat("é", 1+hit(x))) }

func cutLetter(x int) string { return "aé"[:2-hit(x)] }

func pastTheEnd(x int) string { return strconv.Itoa(x)[2:] }

func negativeRepeat(x int) string { return strings.Repeat("*", 5-len(strconv.Itoa(x))) }

func inTheMiddle(x int) string { return strings.ReplaceAll(strconv.Itoa(x), "12", "") }

func suffixOnly(x int) string { return strings.TrimSuffix(strconv.Itoa(x), "0") }

func allOfThem(x int) string { return strings.TrimRight(strconv.Itoa(x), "0") }

func asWords(x int) bool { return strconv.Itoa(x) < strconv.Itoa(x+1) }

func hexadecimal(x int) string { return strconv.FormatInt(int64(x), 16) }

func spaces(x int, ok bool) string { return fmt.Sprint(x, ok, "a", x) }

func positions(x int) int {
	at := -5
	for i, r := range strconv.Itoa(x) {
		if r == '7' {
			at = i
		}
	}
	return at
}

func built(x int) string {
	var b strings.Builder
	for i := range 3 {
		if i == x {
			b.Reset()
		}
		b.WriteByte('a' + byte(i))
	}
	return b.String()
}

func unknownStatus(code int) string {
	if code == 200 {
		return "OK"
	}
	return "Error " + strconv.Itoa(code)
}

func lettersOf(x int) (out string) {
	for _, c := range []byte("ab" + strconv.Itoa(x)) {
		out = string(c) + out
	}
	return
}

func shout(name string) string { return strings.ToUpper(name[:1]) + name[1:] }
