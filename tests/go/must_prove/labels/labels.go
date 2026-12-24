package labels

import (
	"fmt"
	"strconv"
	"strings"
)

// Functions that make texts, as people write them.

func compareVersions(a, b [3]int) int {
	for i := range a {
		if a[i] != b[i] {
			if a[i] < b[i] {
				return -1
			}
			return 1
		}
	}
	return 0
}

func initials(first, last string) string {
	return strings.ToUpper(first[:1]) + "." + strings.ToUpper(last[:1]) + "."
}

func bar(done, total int) string {
	n := 20 * done / total
	return "[" + strings.Repeat("#", n) + strings.Repeat(" ", 20-n) + "]"
}

func plural(n int, one, many string) string {
	if n == 1 {
		return fmt.Sprintf("%d %s", n, one)
	}
	return fmt.Sprintf("%d %s", n, many)
}

func timeLeft(seconds int) string {
	var parts []string
	for _, u := range []struct {
		size int
		name string
	}{{86400, "d"}, {3600, "h"}, {60, "m"}} {
		if n := seconds / u.size; n > 0 {
			parts = append(parts, strconv.Itoa(n)+u.name)
			seconds %= u.size
		}
	}
	if len(parts) == 0 {
		return "now"
	}
	return strings.Join(parts, " ")
}

func isbnCheck(digits [9]int) string {
	sum := 0
	for i, d := range digits {
		sum += (10 - i) * d
	}
	c := (11 - sum%11) % 11
	if c == 10 {
		return "X"
	}
	return strconv.Itoa(c)
}

func csv(name string, qty int, sale bool) string {
	return strings.Join([]string{name, strconv.Itoa(qty), strconv.FormatBool(sale)}, ";")
}

func isoDate(y, m, d int) string { return fmt.Sprintf("%04d-%02d-%02d", y, m, d) }

func money(cents int) string {
	sign := ""
	if cents < 0 {
		sign, cents = "-", -cents
	}
	return fmt.Sprintf("%s$%d.%02d", sign, cents/100, cents%100)
}

func phone(n int64) string {
	s := fmt.Sprintf("%010d", n)
	return "(" + s[:3] + ") " + s[3:6] + "-" + s[6:]
}

func binary(n uint8) string {
	var b strings.Builder
	for i := 7; i >= 0; i-- {
		if n>>i&1 == 1 {
			b.WriteByte('1')
		} else {
			b.WriteByte('0')
		}
	}
	return b.String()
}

func reversed(n int) string {
	s := strconv.Itoa(n)
	out := ""
	for i := len(s) - 1; i >= 0; i-- {
		out += string(s[i])
	}
	return out
}
