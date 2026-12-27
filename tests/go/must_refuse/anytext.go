package must

import (
	"strconv"
	"strings"
	"unicode"
	"unicode/utf8"
)

// What holdsup doesn't know about every string. All of the rules are true in Go.

func shoutAny(s string) string { return strings.ToUpper(s) }

func lettersOnly(s string) bool {
	for _, r := range s {
		if !unicode.IsLetter(r) {
			return false
		}
	}
	return true
}

func lowerRune(r rune) rune { return unicode.ToLower(r) }

func sameLetters(a, b string) bool { return strings.EqualFold(a, b) }

func isBroken(s string) bool { return strings.ContainsRune(s, utf8.RuneError) }

func eachByteOf(s string) int { return len(strings.Split(s, "")) }

func mapped(s string) string { return strings.Map(func(r rune) rune { return r }, s) }

func inQuotes(s string) string { return strconv.Quote(s) }

func inAnyBase(s string) int64 {
	n, _ := strconv.ParseInt(s, 0, 64)
	return n
}

func asFloat(s string) float64 {
	x, _ := strconv.ParseFloat(s, 64)
	return x * 0
}

func trimmedAround(s string) string { return strings.Trim(s, "é") }

func replacedBy(s, old string) string { return strings.ReplaceAll(s, old, old) }

func anyOfThem(s string) bool { return strings.ContainsAny(s, "éa") }

func inBoth(s string) string {
	switch any(s).(type) {
	case string:
		return s
	}
	return ""
}

// Go gives -1 for "-5" and no error, only with this size.
func oneBit(s string) bool {
	_, err := strconv.ParseInt(s, 10, 1)
	return err != nil
}
