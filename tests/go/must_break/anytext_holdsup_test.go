//go:build holdsup

package must

import (
	"fmt"
	"strings"
	"unicode/utf8"

	"github.com/derpx06/holdsup/frontends/go"
)

var _ = holdsup.Contract(cutAt3, holdsup.Spec{
	Inputs:   holdsup.Inputs{"s": holdsup.Texts{Max: 5}},
	Requires: holdsup.Rules{"valid": func(s string) bool { return utf8.ValidString(s) }},
	Ensures: holdsup.Rules{
		"never cuts a letter": func(result, s string) bool { return utf8.ValidString(result) },
		"ok: the start of it": func(result, s string) bool { return strings.HasPrefix(s, result) },
	},
})

var _ = holdsup.Contract(firstByte, holdsup.Spec{Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 5}}})

var _ = holdsup.Contract(lastTwo, holdsup.Spec{Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 5, Min: 1}}})

var _ = holdsup.Contract(characters, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 4}},
	Ensures: holdsup.Rules{
		"len counts characters":    func(result int, s string) bool { return result == len(s) },
		"never one for four bytes": func(result int, s string) bool { return result != 1 || len(s) < 4 },
		// Half of a pair, a longer form of `/`, what is too large, and characters that end too soon: each byte counts.
		"ok: surrogates":   func(result int, s string) bool { return len(s) != 3 || s[0] != 0xED || s[1] < 0xA0 || result >= 2 },
		"surrogates":       func(result int, s string) bool { return s != "\xed\xa0\x80" || result == 1 },
		"below surrogates": func(result int, s string) bool { return s != "\xed\x9f\xbf" || result == 3 },
		"overlong 2":       func(result int, s string) bool { return s != "\xc0\xaf" || result == 1 },
		"overlong 3":       func(result int, s string) bool { return s != "\xe0\x80\xaf" || result == 1 },
		"overlong 4":       func(result int, s string) bool { return s != "\xf0\x80\x80\xaf" || result == 1 },
		"too large":        func(result int, s string) bool { return s != "\xf4\x90\x80\x80" || result == 1 },
		"no such start":    func(result int, s string) bool { return s != "\xf8\x88\x80\x80" || result == 1 },
		"cut off":          func(result int, s string) bool { return s != "\xf0\x9f\x98" || result == 1 },
		"ok: cut off":      func(result int, s string) bool { return s != "a\xe2\x82" || result == 3 },
		"half, then a":     func(result int, s string) bool { return s != "\xe2\x82a" || result == 2 },
		"ok: and those that are fine": func(result int, s string) bool {
			return s != "\xf4\x8f\xbf\xbf" && s != "\xee\x80\x80" && s != "\xc2\x80" && s != "\xe0\xa0\x80" && s != "\xf0\x90\x80\x80" || result == 1
		},
	},
})

var _ = holdsup.Contract(eachAgain, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 3}},
	Ensures: holdsup.Rules{
		"the same":         func(result, s string) bool { return result == s },
		"as long":          func(result, s string) bool { return len(result) == len(s) },
		"ok: always valid": func(result, s string) bool { return utf8.ValidString(result) },
	},
})

var _ = holdsup.Contract(throughRunes, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 3}},
	Ensures: holdsup.Rules{
		"the same":              func(result, s string) bool { return result == s },
		"ok: the same if small": func(result, s string) bool { return len(s) != 1 || s[0] >= 0x80 || result == s },
	},
})

var _ = holdsup.Contract(ofNumber, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{
		"longer for more":     func(result string, x int32) bool { return x < 0x10000 || len(result) == 4 },
		"no surrogate":        func(result string, x int32) bool { return result != "\uFFFD" || x == 0xFFFD || x < 0 || x > 0x10FFFF },
		"never three below 0": func(result string, x int32) bool { return x >= 0 || len(result) == 1 },
		"ok: never empty":     func(result string, x int32) bool { return len(result) >= 1 && len(result) <= 4 },
		"ok: always valid":    func(result string, x int32) bool { return utf8.ValidString(result) },
	},
})

var _ = holdsup.Contract(written, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(0x7F0, 0xE010)},
	Ensures: holdsup.Rules{
		"two or three, and never FFFD": func(result string, x rune) bool { return result != "\xef\xbf\xbd" },
		"ok: as string(x)":             func(result string, x rune) bool { return result == string(x) },
	},
})

var _ = holdsup.Contract(secondAt, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 6}},
	Ensures: holdsup.Rules{
		"at one":        func(result int, s string) bool { return result <= 1 },
		"never at four": func(result int, s string) bool { return result != 4 },
		"ok: four most": func(result int, s string) bool { return result <= 4 },
	},
})

var _ = holdsup.Contract(backwards, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 3}},
	Ensures: holdsup.Rules{
		"valid if it was": func(result, s string) bool { return !utf8.ValidString(s) || utf8.ValidString(result) },
		"ok: as long":     func(result, s string) bool { return len(result) == len(s) },
	},
})

var _ = holdsup.Contract(trimmed, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 4}},
	Ensures: holdsup.Rules{
		"only the spaces that we know":     func(result, s string) bool { return strings.Trim(s, " \t\n\v\f\r") == result },
		"a no-break space stays":           func(result, s string) bool { return s != "\u00a0a" || result == s },
		"a broken byte goes":               func(result, s string) bool { return s != "\x85a" || result == "a" },
		"ok: a mark without a width stays": func(result, s string) bool { return s != "\u200b" || result == s },
		"ok: half a space stays":           func(result, s string) bool { return s != "a\xe3\x80" || result == s },
	},
})

var _ = holdsup.Contract(age, holdsup.Spec{
	Inputs:  holdsup.Inputs{"s": holdsup.Texts{Max: 5}},
	Ensures: holdsup.Rules{"never below zero": func(n int, err error, s string) bool { return n >= 0 }},
})

var _ = holdsup.Contract(digitsOnly, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 4}},
	Ensures: holdsup.Rules{
		"only digits":   func(result bool, s string) bool { return !result || s[0] >= '0' && s[0] <= '9' },
		"one is enough": func(result bool, s string) bool { return s != "+" || result },
		"with a line":   func(result bool, s string) bool { return s != "1_0" && s != "0x1" && s != " 1" || result },
	},
})

var _ = holdsup.Contract(small, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 5}},
	Ensures: holdsup.Rules{
		"nothing if it is too large": func(result int64, s string) bool { return s != "200" || result == 0 },
		"in one place":               func(result int64, s string) bool { return s != "-999" || result == -127 },
		"a letter behind it counts":  func(result int64, s string) bool { return s != "300x" || result == 0 },
		"ok: a letter behind it":     func(result int64, s string) bool { return s != "200x" || result == 0 },
		"ok: always fits":            func(result int64, s string) bool { return -128 <= result && result <= 127 },
	},
})

var _ = holdsup.Contract(unsigned, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 21, First: '+', Last: '9'}},
	Ensures: holdsup.Rules{
		"a sign is fine": func(result uint64, s string) bool { return s != "+1" || result == 1 },
		"wraps around":   func(result uint64, s string) bool { return s != "18446744073709551616" || result == 0 },
		"the largest":    func(result uint64, s string) bool { return s != "18446744073709551615" || result != 1<<64-1 },
	},
})

var _ = holdsup.Contract(sorted, holdsup.Spec{
	Inputs: holdsup.Inputs{"a": holdsup.Texts{Max: 3}, "b": holdsup.Texts{Max: 3}},
	Ensures: holdsup.Rules{
		"shorter first":         func(result bool, a, b string) bool { return len(a) >= len(b) || result },
		"small before large":    func(result bool, a, b string) bool { return a != "a" || b != "B" || result },
		"bytes are signed":      func(result bool, a, b string) bool { return a != "\xff" || b != "a" || result },
		"ok: a start is before": func(result bool, a, b string) bool { return !strings.HasPrefix(b, a) || result },
	},
})

var _ = holdsup.Contract(gradeOf, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 3}},
	Ensures: holdsup.Rules{
		"never four":       func(result int, s string) bool { return result != 4 },
		"always something": func(result int, s string) bool { return s == "" || result > 0 },
		"ok: three for ab": func(result int, s string) bool { return (result == 3) == (s == "ab") },
	},
})

var _ = holdsup.Contract(answered, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 4}},
	Ensures: holdsup.Rules{
		"starts with y":            func(result bool, s string) bool { return !result || s[0] == 'y' },
		"ok: never for one byte é": func(result bool, s string) bool { return s != "\xe9" || !result },
	},
})

var _ = holdsup.Contract(keyOf, holdsup.Spec{
	Inputs: holdsup.Inputs{"line": holdsup.Texts{Max: 5}},
	Ensures: holdsup.Rules{
		"no colon":       func(result, line string) bool { return !strings.Contains(result, ":") },
		"ok: never both": func(result, line string) bool { return !strings.Contains(result, ": ") },
	},
})

var _ = holdsup.Contract(upper, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 4, Last: '\x7f'}},
	Ensures: holdsup.Rules{
		"another one":          func(result, s string) bool { return s == "" || result != s },
		"ok: no small letters": func(result, s string) bool { return result == "" || result[0] < 'a' || result[0] > 'z' },
	},
})

var _ = holdsup.Contract(isName, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 4, First: ' ', Last: '~'}},
	Ensures: holdsup.Rules{
		"never empty":  func(result bool, s string) bool { return !result || s != "" },
		"ok: no digit": func(result bool, s string) bool { return !result || !strings.ContainsAny(s, "0123456789 _@[`{") },
	},
})

var _ = holdsup.Contract(wide, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 4}},
	Ensures: holdsup.Rules{
		"the input changes, too": func(result, s string) bool { return result == s },
		"ok: no a is left":       func(result, s string) bool { return strings.IndexByte(result, 'a') < 0 },
	},
})

var _ = holdsup.Contract(user.label, holdsup.Spec{
	Inputs: holdsup.Inputs{"u": holdsup.Struct(holdsup.Fields{"name": holdsup.Texts{Max: 3}, "tags": holdsup.Slice(holdsup.Texts{Max: 2}, 0, 2)})},
	Ensures: holdsup.Rules{
		"one slash":        func(result string, u user) bool { return strings.Count(result, "/") == 1 },
		"ok: at least one": func(result string, u user) bool { return strings.Count(result, "/") >= 1 },
	},
})

var _ = holdsup.Contract(listed, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 4}},
	Ensures: holdsup.Rules{
		"none for nothing":    func(result int, s string) bool { return s != "" || result == 0 },
		"ok: always at least": func(result int, s string) bool { return result >= 1 && result <= 5 },
	},
})

var _ = holdsup.Contract(wordsIn, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 4}},
	Ensures: holdsup.Rules{
		"only spaces part them": func(result int, s string) bool { return s != "a\u0085b" || result == 1 },
		"ok: two at most":       func(result int, s string) bool { return result <= 2 },
	},
})

var _ = holdsup.Contract(alike, holdsup.Spec{
	Inputs: holdsup.Inputs{"a": holdsup.Texts{Max: 2, Last: '\x7f'}, "b": holdsup.Texts{Max: 2, Last: '\x7f'}},
	Ensures: holdsup.Rules{
		"the same":            func(result bool, a, b string) bool { return !result || a == b },
		"ok: @ is no small `": func(result bool, a, b string) bool { return a != "@" || b != "`" || !result },
	},
})

var _ = holdsup.Contract(right, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 4}},
	Ensures: holdsup.Rules{
		"as with a width": func(result, s string) bool { return result == fmt.Sprintf("%3s", s) },
		"ok: long enough": func(result, s string) bool { return len(result) >= 3 },
	},
})

var _ = holdsup.Contract(firstWidth, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 4}},
	Ensures: holdsup.Rules{
		"at least one":    func(result int, s string) bool { return result >= 1 },
		"ok: at most all": func(result int, s string) bool { return result <= len(s) },
	},
})

var _ = holdsup.Contract(whereIs, holdsup.Spec{
	Inputs: holdsup.Inputs{"s": holdsup.Texts{Max: 4}, "part": holdsup.Texts{Max: 2}},
	Ensures: holdsup.Rules{
		"never behind the last one": func(result int, s, part string) bool { return result < len(s) },
		"ok: there it is":           func(result int, s, part string) bool { return result < 0 || strings.HasPrefix(s[result:], part) },
	},
})

var _ = holdsup.Contract(lastDot, holdsup.Spec{
	Inputs: holdsup.Inputs{"name": holdsup.Texts{Max: 5}},
	Ensures: holdsup.Rules{
		"the first of three": func(result int, name string) bool { return name != "a..." || result == 1 },
		"ok: the last one":   func(result int, name string) bool { return result < 0 || !strings.Contains(name[result+1:], "..") },
	},
})

var _ = holdsup.Contract(badText, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{
		"always the first": func(result bool, x int) bool { return result },
		"ok: but for one":  func(result bool, x int) bool { return result || hit(x) == 1 },
	},
})

var _ = holdsup.Contract(plusForNames, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{
		"ok: never a plus": func(result string, x int) bool { return result[0] != '+' },
		"a plus":           func(result string, x int) bool { return x < 9_999_999 || result[0] == '+' },
	},
})

var _ = holdsup.Contract(plusForSign, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{
		"ok: a plus": func(result string, x int) bool { return result[0] == '+' },
		"no plus":    func(result string, x int) bool { return x < 9_999_999 || result[0] != '+' },
	},
})
