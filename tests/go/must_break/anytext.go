package must

import (
	"errors"
	"fmt"
	"strconv"
	"strings"
	"unicode"
	"unicode/utf8"
)

// Functions that are wrong for some strings, and what is true for all the others.

func cutAt3(s string) string { return s[:min(len(s), 3)] }

func firstByte(s string) byte { return s[0] }

func lastTwo(s string) string { return s[len(s)-2:] }

func characters(s string) (n int) {
	for range s {
		n++
	}
	return
}

func eachAgain(s string) string {
	out := ""
	for _, r := range s {
		out += string(r)
	}
	return out
}

func throughRunes(s string) string { return string([]rune(s)) }

func ofNumber(x int32) string { return string(x) }

func written(x rune) string {
	var out strings.Builder
	out.WriteRune(x)
	return out.String()
}

func secondAt(s string) int {
	for i := range s {
		if i > 0 {
			return i
		}
	}
	return 0
}

func backwards(s string) string {
	out := ""
	for i := len(s) - 1; i >= 0; i-- {
		out += s[i : i+1]
	}
	return out
}

func trimmed(s string) string { return strings.TrimSpace(s) }

func age(s string) (int, error) {
	n, err := strconv.Atoi(s)
	if err != nil {
		return 0, err
	}
	if n > 150 {
		return 0, errors.New("too old")
	}
	return n, nil
}

func digitsOnly(s string) bool {
	_, err := strconv.Atoi(s)
	return err == nil
}

func small(s string) int64 {
	n, _ := strconv.ParseInt(s, 10, 8)
	return n
}

func unsigned(s string) uint64 {
	n, _ := strconv.ParseUint(s, 10, 64)
	return n
}

func sorted(a, b string) bool { return a <= b }

var grades = map[string]int{"a": 1, "b": 2, "ab": 3, "\xff": 4}

func gradeOf(s string) int { return grades[s] }

func answered(s string) bool {
	switch s {
	case "yes", "y":
		return true
	case "é":
		return true
	}
	return false
}

func keyOf(line string) string {
	key, _, _ := strings.Cut(line, ": ")
	return key
}

func upper(s string) string { return strings.ToUpper(s) }

func isName(s string) bool {
	for _, r := range s {
		if !unicode.IsLetter(r) {
			return false
		}
	}
	return true
}

func wide(s string) string {
	bs := []byte(s)
	for i := range bs {
		if bs[i] == 'a' {
			bs[i] = 'b'
		}
	}
	return string(bs)
}

type user struct {
	name string
	tags []string
}

func (u user) label() string { return u.name + "/" + strings.Join(u.tags, ",") }

func listed(s string) int { return len(strings.Split(s, ",")) }

func wordsIn(s string) int { return len(strings.Fields(s)) }

func alike(a, b string) bool { return strings.EqualFold(a, b) }

func right(s string) string { return strings.Repeat(" ", max(0, 3-len(s))) + s }

func firstWidth(s string) int {
	_, n := utf8.DecodeRuneInString(s)
	return n
}

func whereIs(s, part string) int { return strings.Index(s, part) }

func lastDot(name string) int { return strings.LastIndex(name, "..") }

func badText(x int) bool { return [2]string{"\xff", "\xfe"}[hit(x)] == "\xff" }

func plusForNames(x int) string { return fmt.Sprintf("%+v", x) }

func plusForSign(x int) string { return fmt.Sprintf("%+d", x) }
