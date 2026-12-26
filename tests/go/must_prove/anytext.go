package must

import (
	"errors"
	"fmt"
	"strconv"
	"strings"
	"unicode"
	"unicode/utf8"
)

// Functions that take any string at all, also with broken characters in it.

func asPath(s string) string {
	var out strings.Builder
	for i := 0; i < len(s); i++ {
		c := s[i]
		switch {
		case 'a' <= c && c <= 'z' || '0' <= c && c <= '9':
			out.WriteByte(c)
		case 'A' <= c && c <= 'Z':
			out.WriteByte(c + 'a' - 'A')
		default:
			out.WriteByte('-')
		}
	}
	return out.String()
}

// shorten never cuts a character in half.
func shorten(s string, most int) string {
	if len(s) <= most {
		return s
	}
	for most > 0 && !utf8.RuneStart(s[most]) {
		most--
	}
	return s[:most]
}

func letters(s string) (n int) {
	for range s {
		n++
	}
	return
}

// decode is the table of the Unicode standard, written out.
func decode(s string) (r rune, size int) {
	if len(s) == 0 {
		return utf8.RuneError, 0
	}
	more := func(i int, lo, hi byte) bool { return i < len(s) && lo <= s[i] && s[i] <= hi }
	c := rune(s[0])
	switch {
	case c < 0x80:
		return c, 1
	case 0xC2 <= c && c <= 0xDF && more(1, 0x80, 0xBF):
		return c&0x1F<<6 | rune(s[1]&0x3F), 2
	case c == 0xE0 && more(1, 0xA0, 0xBF) && more(2, 0x80, 0xBF),
		c == 0xED && more(1, 0x80, 0x9F) && more(2, 0x80, 0xBF),
		0xE1 <= c && c <= 0xEF && c != 0xED && more(1, 0x80, 0xBF) && more(2, 0x80, 0xBF):
		return c&0x0F<<12 | rune(s[1]&0x3F)<<6 | rune(s[2]&0x3F), 3
	case c == 0xF0 && more(1, 0x90, 0xBF) && more(2, 0x80, 0xBF) && more(3, 0x80, 0xBF),
		0xF1 <= c && c <= 0xF3 && more(1, 0x80, 0xBF) && more(2, 0x80, 0xBF) && more(3, 0x80, 0xBF),
		c == 0xF4 && more(1, 0x80, 0x8F) && more(2, 0x80, 0xBF) && more(3, 0x80, 0xBF):
		return c&0x07<<18 | rune(s[1]&0x3F)<<12 | rune(s[2]&0x3F)<<6 | rune(s[3]&0x3F), 4
	}
	return utf8.RuneError, 1
}

// first says what `range` starts with, and where the second character is.
func first(s string) (r rune, second int) {
	r, second = utf8.RuneError, len(s)
	for i, x := range s {
		if i > 0 {
			return r, i
		}
		r = x
	}
	return
}

func initial(s string) string {
	for _, r := range s {
		return string(r)
	}
	return ""
}

func withoutLast(s string) string {
	_, size := utf8.DecodeLastRuneInString(s)
	return s[:len(s)-size]
}

func lengthOf(r rune) int { return utf8.RuneLen(r) }

func throughBytes(s string) string {
	bs := []byte(s)
	out := string(bs)
	if len(bs) > 0 {
		bs[0] = 'x'
	}
	return out
}

func throughRunes(s string) string { return string([]rune(s)) }

func tidy(s string) string { return strings.TrimSpace(s) }

func isBefore(a, b string) bool { return a < b }

func port(s string) (int, error) {
	n, err := strconv.Atoi(s)
	if err != nil {
		return 0, err
	}
	if n < 1 || n > 65535 {
		return 0, errors.New("not a port")
	}
	return n, nil
}

var limits = map[string]int{"free": 5, "pro": 100, "": 1, "é": 2, "\xff": 3}

func limit(plan string) int {
	if n, ok := limits[plan]; ok {
		return n
	}
	return 0
}

func color(name string) int {
	switch name {
	case "red", "rot":
		return 1
	case "grün":
		return 2
	case "\xc3":
		return 3
	}
	return 0
}

func setting(line string) (key, value string) {
	key, value, found := strings.Cut(line, "=")
	if !found {
		return line, ""
	}
	return key, value
}

func password(s string) error {
	var digit, letter bool
	for _, r := range s {
		switch {
		case unicode.IsDigit(r):
			digit = true
		case unicode.IsLetter(r):
			letter = true
		}
	}
	if len(s) < 4 || !digit || !letter {
		return errors.New("too weak")
	}
	return nil
}

type person struct {
	first, last string
	age         int
}

func (p person) name() string { return p.first + " " + p.last }

func longest(words []string) (out string) {
	for _, w := range words {
		if len(w) > len(out) {
			out = w
		}
	}
	return
}

type code string

func pair(both [2]code) string { return min(string(both[0]), string(both[1])) + "-" + string(both[1]) }

func smallerKey(a, b string) string {
	key, _, _ := strings.Cut(min(a, b, "k=v"), "=")
	return key
}

func capital(s string) string {
	if s == "" {
		return s
	}
	return strings.ToUpper(s[:1]) + s[1:]
}

func safe(s string) bool { return !strings.ContainsAny(s, "<>&") }

func has(s, part string) bool { return strings.Contains(s, part) }

func extension(name string) string {
	dot := strings.LastIndex(name, ".")
	if dot < 0 {
		return ""
	}
	return name[dot:]
}

func parts(s string) int { return len(strings.Split(s, ",")) }

func fieldsOf(s string) []string { return strings.Fields(s) }

func alike(a, b string) bool { return strings.EqualFold(a, b) }

func column(s string) string { return strings.Repeat(" ", max(0, 4-utf8.RuneCountInString(s))) + s }

// These were refused before.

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

func narrow(s string) (int64, error) { return strconv.ParseInt(s, 10, 8) }

func wide(s string) (int64, error) { return strconv.ParseInt(s, 10, 64) }

func doubles(s string) int { return strings.Count(s, "aa") }

func isText(s string) bool { return utf8.ValidString(s) }

func kindOf(c rune) (upper, lower, digit, letter bool) {
	return unicode.IsUpper(c), unicode.IsLower(c), unicode.IsDigit(c), unicode.IsLetter(c)
}

func bothCases(c rune) (upper, lower rune) { return unicode.ToUpper(c), unicode.ToLower(c) }
