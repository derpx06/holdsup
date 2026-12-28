//go:build holdsup

package must

import (
	"fmt"
	"strconv"
	"strings"
	"unicode/utf8"

	"github.com/derpx06/holdsup/frontends/go"
)

var _ = holdsup.Contract(asPath, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 8}},
	Ensures: holdsup.Rules{
		"as long as before": func(result, s string) bool { return len(result) == len(s) },
		"only these letters": func(result, s string) bool {
			for i := range len(result) {
				if c := result[i]; c != '-' && (c < '0' || c > '9') && (c < 'a' || c > 'z') {
					return false
				}
			}
			return true
		},
	},
})

var _ = holdsup.Contract(shorten, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 6}, "most": holdsup.Int(0, 6)},
	Ensures: holdsup.Rules{
		"short enough":         func(result, s string, most int) bool { return len(result) <= most },
		"the start of it":      func(result, s string, most int) bool { return strings.HasPrefix(s, result) },
		"never cuts a letter":  func(result, s string, most int) bool { return !utf8.ValidString(s) || utf8.ValidString(result) },
		"all of it if it fits": func(result, s string, most int) bool { return len(s) > most || result == s },
	},
})

var _ = holdsup.Contract(letters, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 5}},
	Ensures: holdsup.Rules{
		"no more than bytes":   func(result int, s string) bool { return result <= len(s) },
		"as Go counts them":    func(result int, s string) bool { return result == utf8.RuneCountInString(s) },
		"as many as runes":     func(result int, s string) bool { return result == len([]rune(s)) },
		"none in an empty one": func(result int, s string) bool { return (result == 0) == (s == "") },
	},
})

var _ = holdsup.Contract(decode, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 4}},
	Ensures: holdsup.Rules{
		"as the library does it": func(r rune, size int, s string) bool {
			r2, size2 := utf8.DecodeRuneInString(s)
			return r == r2 && size == size2
		},
		"a broken byte is one byte": func(r rune, size int, s string) bool { return r != utf8.RuneError || size <= 1 || s[:3] == "\uFFFD" },
	},
})

var _ = holdsup.Contract(first, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 5, Min: 1}},
	Ensures: holdsup.Rules{
		"as decoded by hand": func(r rune, second int, s string) bool {
			r2, size := decode(s)
			return r == r2 && second == size
		},
	},
})

var _ = holdsup.Contract(initial, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 5}},
	Ensures: holdsup.Rules{
		"always valid":               func(result, s string) bool { return utf8.ValidString(result) },
		"the start, or a broken one": func(result, s string) bool { return strings.HasPrefix(s, result) || result == "\uFFFD" },
	},
})

var _ = holdsup.Contract(withoutLast, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 5}},
	Ensures: holdsup.Rules{
		"still valid": func(result, s string) bool { return !utf8.ValidString(s) || utf8.ValidString(result) },
		"one less": func(result, s string) bool {
			return s == "" || utf8.RuneCountInString(result) == utf8.RuneCountInString(s)-1
		},
	},
})

var _ = holdsup.Contract(lengthOf, holdsup.Spec{
	Inputs: holdsup.Inputs{"r": holdsup.Any()},
	Ensures: holdsup.Rules{
		"as long as its text": func(result int, r rune) bool { return result < 0 || result == len(string(r)) },
		"only what is valid":  func(result int, r rune) bool { return (result < 0) == !utf8.ValidRune(r) },
	},
})

var _ = holdsup.Contract(throughBytes, holdsup.Spec{
	Inputs:  holdsup.Inputs{"s": holdsup.Texts{Max: 8}},
	Ensures: holdsup.Rules{"the same": func(result, s string) bool { return result == s }},
})

var _ = holdsup.Contract(throughRunes, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 4}},
	Ensures: holdsup.Rules{
		"the same if valid":              func(result, s string) bool { return !utf8.ValidString(s) || result == s },
		"never the same if it is broken": func(result, s string) bool { return utf8.ValidString(s) || result != s },
	},
})

var _ = holdsup.Contract(tidy, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 5}},
	Ensures: holdsup.Rules{
		"no space at the start": func(result, s string) bool { return result == "" || result[0] != ' ' && result[0] != '\n' },
		"no space at the end":   func(result, s string) bool { return result == "" || result[len(result)-1] != ' ' },
		"nor a wide one": func(result, s string) bool {
			return !strings.HasPrefix(result, "\u00a0") && !strings.HasSuffix(result, "\u3000")
		},
		"a part of it": func(result, s string) bool { return strings.Contains(s, result) },
	},
})

var _ = holdsup.Contract(isBefore, holdsup.Spec{
	Inputs: holdsup.Inputs{"a": holdsup.Texts{Max: 4}, "b": holdsup.Texts{Max: 4}},
	Ensures: holdsup.Rules{
		"one way or equal":    func(result bool, a, b string) bool { return a == b && !result || result != (b < a) },
		"a start is before":   func(result bool, a, b string) bool { return !strings.HasPrefix(b, a) || result == (a != b) },
		"by the first letter": func(result bool, a, b string) bool { return a == "" || b == "" || a[0] >= b[0] || result },
	},
})

var _ = holdsup.Contract(port, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 6}},
	Ensures: holdsup.Rules{
		"a port, or an error": func(n int, err error, s string) bool { return err != nil || 1 <= n && n <= 65535 },
		"nothing for letters": func(n int, err error, s string) bool { return !strings.Contains(s, "x") || err != nil },
		"nothing for nothing": func(n int, err error, s string) bool { return s != "" || err != nil },
		"the usual one":       func(n int, err error, s string) bool { return s != "8080" || n == 8080 },
	},
})

var _ = holdsup.Contract(limit, holdsup.Spec{
	Inputs: holdsup.Inputs{"plan": holdsup.Texts{Max: 6}},
	Ensures: holdsup.Rules{
		"what is known":     func(result int, plan string) bool { return result <= 5 || plan == "pro" },
		"nothing otherwise": func(result int, plan string) bool { return len(plan) < 5 || result == 0 },
		"a broken one":      func(result int, plan string) bool { return (result == 3) == (plan == "\xff") },
	},
})

var _ = holdsup.Contract(color, holdsup.Spec{
	Inputs: holdsup.Inputs{"name": holdsup.Texts{Max: 6}},
	Ensures: holdsup.Rules{
		"five bytes": func(result int, name string) bool { return result != 2 || len(name) == 5 },
		"half an ü":  func(result int, name string) bool { return (result == 3) == (name == "\xc3") },
	},
})

var _ = holdsup.Contract(setting, holdsup.Spec{
	Inputs: holdsup.Inputs{"line": holdsup.Texts{Max: 6}},
	Ensures: holdsup.Rules{
		"no = in the key": func(key, value, line string) bool { return !strings.Contains(key, "=") },
		"nothing is lost": func(key, value, line string) bool { return line == key || line == key+"="+value },
	},
})

var _ = holdsup.Contract(password, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 6, First: ' ', Last: '~'}},
	Ensures: holdsup.Rules{
		"never short":      func(err error, s string) bool { return err != nil || len(s) >= 4 },
		"never this":       func(err error, s string) bool { return s != "123456" || err != nil },
		"this one is fine": func(err error, s string) bool { return s != "a1b2" || err == nil },
	},
})

var _ = holdsup.Contract(person.name, holdsup.Spec{
	Inputs: holdsup.Inputs{"p": holdsup.Struct(holdsup.Fields{"first": holdsup.Texts{Max: 5}, "last": holdsup.OneOf("Li", "O'Hara", "Müller"), "age": holdsup.Int(0, 120)})},
	Ensures: holdsup.Rules{
		"both are in it": func(result string, p person) bool {
			return strings.HasPrefix(result, p.first) && strings.HasSuffix(result, p.last)
		},
		"with a space": func(result string, p person) bool { return len(result) == len(p.first)+len(p.last)+1 },
	},
})

var _ = holdsup.Contract(longest, holdsup.Spec{
	Inputs: holdsup.Inputs{"words": holdsup.Slice(holdsup.Texts{Max: 4}, 0, 3)},
	Ensures: holdsup.Rules{
		"none is longer": func(result string, words []string) bool {
			for _, w := range words {
				if len(w) > len(result) {
					return false
				}
			}
			return true
		},
	},
})

var short = holdsup.Texts{Max: 3, First: '0'}

var _ = holdsup.Contract(pair, holdsup.Spec{
	Inputs: holdsup.Inputs{"both": holdsup.Array(short)},
	Ensures: holdsup.Rules{
		"the first in order": func(result string, both [2]code) bool {
			return string(both[1]) < string(both[0]) || strings.HasPrefix(result, string(both[0]))
		},
		"one minus": func(result string, both [2]code) bool { return strings.Count(result, "-") == 1 },
	},
})

var _ = holdsup.Contract(smallerKey, holdsup.Spec{
	Inputs: holdsup.Inputs{"a": holdsup.Texts{Max: 3}, "b": holdsup.Texts{Max: 3}},
	Ensures: holdsup.Rules{
		"starts the smaller one": func(result, a, b string) bool { return strings.HasPrefix(min(a, b, "k=v"), result) },
	},
})

var _ = holdsup.Contract(capital, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 8, Last: '\x7f'}},
	Ensures: holdsup.Rules{
		"never small":       func(result, s string) bool { return result == "" || result[0] < 'a' || result[0] > 'z' },
		"the rest is there": func(result, s string) bool { return s == "" || result[1:] == s[1:] },
	},
})

var _ = holdsup.Contract(safe, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 8}},
	Ensures: holdsup.Rules{"no tags": func(result bool, s string) bool {
		return !result || !strings.Contains(s, "<") && strings.IndexByte(s, '>') < 0
	}},
})

var _ = holdsup.Contract(has, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 5}, "part": holdsup.Texts{Max: 3}},
	Ensures: holdsup.Rules{
		"a longer one never":   func(result bool, s, part string) bool { return !result || len(part) <= len(s) },
		"the empty one always": func(result bool, s, part string) bool { return part != "" || result },
		"at the end, too":      func(result bool, s, part string) bool { return !strings.HasSuffix(s, part) || result },
	},
})

var _ = holdsup.Contract(extension, holdsup.Spec{
	Inputs: holdsup.Inputs{"name": holdsup.Texts{Max: 6}},
	Ensures: holdsup.Rules{
		"the end of it":         func(result, name string) bool { return strings.HasSuffix(name, result) },
		"one dot at most":       func(result, name string) bool { return strings.Count(result, ".") <= 1 },
		"nothing without a dot": func(result, name string) bool { return (result == "") == !strings.Contains(name, ".") },
	},
})

var _ = holdsup.Contract(parts, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 5}},
	Ensures: holdsup.Rules{
		"one more than commas": func(result int, s string) bool { return result == strings.Count(s, ",")+1 },
	},
})

var _ = holdsup.Contract(fieldsOf, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 4}},
	Ensures: holdsup.Rules{
		"none is empty": func(result []string, s string) bool {
			for _, w := range result {
				if w == "" || strings.Contains(w, " ") {
					return false
				}
			}
			return true
		},
		"none in a blank one": func(result []string, s string) bool { return (len(result) == 0) == (strings.TrimSpace(s) == "") },
	},
})

var _ = holdsup.Contract(alike, holdsup.Spec{
	Inputs: holdsup.Inputs{"a": holdsup.Texts{Max: 4, Last: '\x7f'}, "b": holdsup.Texts{Max: 4, Last: '\x7f'}},
	Ensures: holdsup.Rules{
		"as long":             func(result bool, a, b string) bool { return !result || len(a) == len(b) },
		"as in small letters": func(result bool, a, b string) bool { return result == (strings.ToLower(a) == strings.ToLower(b)) },
	},
})

var _ = holdsup.Contract(column, holdsup.Spec{
	Inputs:  holdsup.Inputs{"s": holdsup.Texts{Max: 6}},
	Ensures: holdsup.Rules{"as with a width": func(result, s string) bool { return result == fmt.Sprintf("%4s", s) }},
})

var _ = holdsup.Contract(paddedLetters, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r string, x int) bool { return len(r) == 7 }},
})

var _ = holdsup.Contract(eachLetter, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == 1+len(strconv.Itoa(x)) }},
})

var _ = holdsup.Contract(asRunes, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == 1+len(strconv.Itoa(x)) }},
})

var _ = holdsup.Contract(ofRune, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r string, x int) bool { return len(r) == 2 }},
})

var _ = holdsup.Contract(split, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == 2 }},
})

var _ = holdsup.Contract(fields, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == 2 }},
})

var _ = holdsup.Contract(parsed, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == x }},
})

var _ = holdsup.Contract(contained, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r bool, x int) bool { return r == (x < 10 || x == 12 || x == 23 || x == 34 || x == 45) }},
})

var _ = holdsup.Contract(countedRunes, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == len(strconv.Itoa(x)) }},
})

var _ = holdsup.Contract(narrow, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 4}},
	Ensures: holdsup.Rules{
		"127 fits":               func(n int64, err error, s string) bool { return s != "127" || n == 127 && err == nil },
		"128 is too large":       func(n int64, err error, s string) bool { return s != "128" || n == 127 && err != nil },
		"minus 128 fits":         func(n int64, err error, s string) bool { return s != "-128" || n == -128 && err == nil },
		"minus 129 is too small": func(n int64, err error, s string) bool { return s != "-129" || n == -128 && err != nil },
	},
})

var _ = holdsup.Contract(wide, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.OneOf("9223372036854775807", "9223372036854775808", "-9223372036854775808", "-9223372036854775809")},
	Ensures: holdsup.Rules{
		"never beyond the limit": func(n int64, err error, s string) bool {
			return n == 1<<63-1 && s[0] != '-' || n == -1<<63 && s[0] == '-'
		},
		"the next one is an error": func(n int64, err error, s string) bool {
			return (err == nil) == (s == "9223372036854775807" || s == "-9223372036854775808")
		},
	},
})

var _ = holdsup.Contract(doubles, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 5}},
	Ensures: holdsup.Rules{
		"no letter counts twice": func(result int, s string) bool { return 2*result <= len(s) },
		"all of them":            func(result int, s string) bool { return s != "aaaaa" || result == 2 },
	},
})

var _ = holdsup.Contract(isText, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 3}},
	Ensures: holdsup.Rules{
		"no part of a letter by itself": func(result bool, s string) bool { return !result || len(s) != 1 || s[0] < 0x80 },
		"nor behind one":                func(result bool, s string) bool { return s != "é\x80" || !result },
	},
})

var _ = holdsup.Contract(kindOf, holdsup.Spec{
	Inputs: holdsup.Inputs{"c": holdsup.Int(0, 0x7F)},
	Ensures: holdsup.Rules{
		"upper":  func(upper, lower, digit, letter bool, c rune) bool { return upper == ('A' <= c && c <= 'Z') },
		"lower":  func(upper, lower, digit, letter bool, c rune) bool { return lower == ('a' <= c && c <= 'z') },
		"digit":  func(upper, lower, digit, letter bool, c rune) bool { return digit == ('0' <= c && c <= '9') },
		"letter": func(upper, lower, digit, letter bool, c rune) bool { return letter == (upper || lower) },
	},
})

var _ = holdsup.Contract(bothCases, holdsup.Spec{
	Inputs: holdsup.Inputs{"c": holdsup.Int(0, 0x7F)},
	Ensures: holdsup.Rules{
		"only small letters change": func(upper, lower, c rune) bool {
			return upper == c-32 && 'a' <= c && c <= 'z' || upper == c && (c < 'a' || c > 'z')
		},
		"only large letters change": func(upper, lower, c rune) bool {
			return lower == c+32 && 'A' <= c && c <= 'Z' || lower == c && (c < 'A' || c > 'Z')
		},
	},
})
