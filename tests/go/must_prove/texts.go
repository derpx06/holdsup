package must

import (
	"cmp"
	"fmt"
	"slices"
	"strconv"
	"strings"
)

// Functions that make a text, as people write them.

func percent(part, all int) string {
	return fmt.Sprintf("%d%%", part*100/all)
}

func price(cents int) string {
	sign := ""
	if cents < 0 {
		sign, cents = "-", -cents
	}
	return fmt.Sprintf("%s%d.%02d €", sign, cents/100, cents%100)
}

func duration(minutes int) string {
	h, m := minutes/60, minutes%60
	if h == 0 {
		return fmt.Sprintf("%dm", m)
	}
	return fmt.Sprintf("%dh%02dm", h, m)
}

func clock(seconds int) string {
	return fmt.Sprintf("%02d:%02d:%02d", seconds/3600, seconds/60%60, seconds%60)
}

func plural(n int, word string) string {
	if n == 1 {
		return "1 " + word
	}
	return strconv.Itoa(n) + " " + word + "s"
}

func ordinal(n int) string {
	suffix := "th"
	switch n % 10 {
	case 1:
		suffix = "st"
	case 2:
		suffix = "nd"
	case 3:
		suffix = "rd"
	}
	if n%100 >= 11 && n%100 <= 13 {
		suffix = "th"
	}
	return strconv.Itoa(n) + suffix
}

func thousands(n int) string {
	s := strconv.Itoa(n)
	for i := len(s) - 3; i > 0; i -= 3 {
		s = s[:i] + "," + s[i:]
	}
	return s
}

func thousandsInBytes(n int64) string {
	digits := strconv.FormatInt(n, 10)
	var out []byte
	for i := range len(digits) {
		if i > 0 && (len(digits)-i)%3 == 0 {
			out = append(out, ',')
		}
		out = append(out, digits[i])
	}
	return string(out)
}

func slug(title string, id int) string {
	return strings.ToLower(strings.ReplaceAll(strings.TrimSpace(title), " ", "-")) + "-" + strconv.Itoa(id)
}

func invoiceNumber(year, n int) string {
	return fmt.Sprintf("INV-%04d-%06d", year, n)
}

func statusText(code int) string {
	switch code {
	case 200:
		return "OK"
	case 404:
		return "Not Found"
	case 500:
		return "Internal Server Error"
	default:
		return "status code " + strconv.Itoa(code)
	}
}

type version struct{ major, minor, patch int }

func (v version) String() string {
	return fmt.Sprintf("v%d.%d.%d", v.major, v.minor, v.patch)
}

func maskCard(number string) string {
	if len(number) <= 4 {
		return number
	}
	return strings.Repeat("*", len(number)-4) + number[len(number)-4:]
}

func hexColor(r, g, b uint8) string {
	return fmt.Sprintf("#%02x%02x%02x", r, g, b)
}

func fileSize(bytes int64) string {
	units := []string{"B", "KB", "MB", "GB"}
	i := 0
	for bytes >= 1024 && i < len(units)-1 {
		bytes /= 1024
		i++
	}
	return fmt.Sprintf("%d %s", bytes, units[i])
}

func ago(minutes int) string {
	switch {
	case minutes < 1:
		return "just now"
	case minutes < 60:
		return plural(minutes, "minute") + " ago"
	case minutes < 24*60:
		return plural(minutes/60, "hour") + " ago"
	}
	return plural(minutes/60/24, "day") + " ago"
}

func roman(n int) string {
	numerals := []struct {
		value int
		text  string
	}{{100, "C"}, {90, "XC"}, {50, "L"}, {40, "XL"}, {10, "X"}, {9, "IX"}, {5, "V"}, {4, "IV"}, {1, "I"}}
	var out strings.Builder
	for _, r := range numerals {
		for n >= r.value {
			out.WriteString(r.text)
			n -= r.value
		}
	}
	return out.String()
}

func fizzBuzz(n int) string {
	out := ""
	if n%3 == 0 {
		out += "Fizz"
	}
	if n%5 == 0 {
		out += "Buzz"
	}
	if out == "" {
		out = strconv.Itoa(n)
	}
	return out
}

func access(read, write, admin bool) string {
	var parts []string
	if read {
		parts = append(parts, "read")
	}
	if write {
		parts = append(parts, "write")
	}
	if admin {
		parts = append(parts, "admin")
	}
	if len(parts) == 0 {
		return "none"
	}
	return strings.Join(parts, ", ")
}

func joined(x int) bool { return "a"+strconv.Itoa(x) != "" }

func library(x int) bool { return strings.Contains("abc", "b") && slices.Contains([]int{1, x}, x) }

func bytesOf(on bool) int { return len([]byte("abc")) }

func overString(x int) int {
	for range "abc" {
		x++
	}
	return x
}

func libText(x int) int { return cmp.Compare("a", "b") * strings.Index("ab", "b") }
