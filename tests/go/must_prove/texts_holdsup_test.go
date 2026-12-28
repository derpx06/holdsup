//go:build holdsup

package must

import (
	"fmt"
	"strconv"
	"strings"

	"github.com/derpx06/holdsup/frontends/go"
)

var _ = holdsup.Contract(percent, holdsup.Spec{
	Inputs:   holdsup.Inputs{"part": holdsup.Int(0, 1000), "all": holdsup.Int(1, 1000)},
	Requires: holdsup.Rules{"a part of it": func(part, all int) bool { return part <= all }},
	Ensures: holdsup.Rules{
		"ends with a percent sign": func(result string, part, all int) bool { return strings.HasSuffix(result, "%") },
		"at most 100%":             func(result string, part, all int) bool { return len(result) < 4 || result == "100%" },
		"nothing is 0%":            func(result string, part, all int) bool { return part != 0 || result == "0%" },
	},
})

var _ = holdsup.Contract(price, holdsup.Spec{
	Inputs: holdsup.Inputs{"cents": holdsup.Int(-1_000_000, 1_000_000)},
	Ensures: holdsup.Rules{
		"two digits after the dot": func(result string, cents int) bool { return result[len(result)-7] == '.' },
		"a sign if negative":       func(result string, cents int) bool { return strings.HasPrefix(result, "-") == (cents < 0) },
		"ends with the currency":   func(result string, cents int) bool { return strings.HasSuffix(result, " €") },
	},
})

var _ = holdsup.Contract(duration, holdsup.Spec{
	Inputs: holdsup.Inputs{"minutes": holdsup.Int(0, 6000)},
	Ensures: holdsup.Rules{
		"hours from 60 minutes on": func(result string, minutes int) bool { return strings.Contains(result, "h") == (minutes >= 60) },
		"an hour and five minutes": func(result string, minutes int) bool { return minutes != 65 || result == "1h05m" },
		"ends with m":              func(result string, minutes int) bool { return result[len(result)-1] == 'm' },
	},
})

var _ = holdsup.Contract(clock, holdsup.Spec{
	Inputs: holdsup.Inputs{"seconds": holdsup.Int(0, 86_399)},
	Ensures: holdsup.Rules{
		"eight characters":    func(result string, seconds int) bool { return len(result) == 8 },
		"colons in between":   func(result string, seconds int) bool { return result[2] == ':' && result[5] == ':' },
		"never 60 seconds":    func(result string, seconds int) bool { return result[6] <= '5' },
		"never past 24 hours": func(result string, seconds int) bool { return result < "24:00:00" },
	},
})

var _ = holdsup.Contract(plural, holdsup.Spec{
	Inputs: holdsup.Inputs{"n": holdsup.Int(0, 10_000), "word": holdsup.OneOf("file", "day")},
	Ensures: holdsup.Rules{
		"an s unless it is one": func(result string, n int, word string) bool { return strings.HasSuffix(result, "s") == (n != 1) },
		"has the word":          func(result string, n int, word string) bool { return strings.Index(result, " ") > 0 },
	},
})

var _ = holdsup.Contract(ordinal, holdsup.Spec{
	Inputs: holdsup.Inputs{"n": holdsup.Int(1, 10_000)},
	Ensures: holdsup.Rules{
		"the first":    func(result string, n int) bool { return n != 1 || result == "1st" },
		"the eleventh": func(result string, n int) bool { return n%100 != 11 || strings.HasSuffix(result, "11th") },
		"the number, and two letters": func(result string, n int) bool {
			return strings.HasPrefix(result, strconv.Itoa(n)) && len(result) == len(strconv.Itoa(n))+2
		},
	},
})

var _ = holdsup.Contract(thousands, holdsup.Spec{
	Inputs: holdsup.Inputs{"n": holdsup.Int(0, 1_000_000_000)},
	Ensures: holdsup.Rules{
		"no comma below 1000": func(result string, n int) bool { return strings.Contains(result, ",") == (n >= 1000) },
		"groups of three":     func(result string, n int) bool { return n < 1000 || result[len(result)-4] == ',' },
		"one comma for thousands": func(result string, n int) bool {
			return n < 1000 || n >= 1_000_000 || len(result) == len(strconv.Itoa(n))+1
		},
	},
})

var _ = holdsup.Contract(thousandsInBytes, holdsup.Spec{
	Inputs: holdsup.Inputs{"n": holdsup.Int(0, 1_000_000)},
	Ensures: holdsup.Rules{
		"no comma below 1000": func(result string, n int64) bool { return strings.Contains(result, ",") == (n >= 1000) },
		"groups of three":     func(result string, n int64) bool { return n < 1000 || result[len(result)-4] == ',' },
	},
})

var _ = holdsup.Contract(slug, holdsup.Spec{
	Inputs: holdsup.Inputs{"title": holdsup.OneOf("Blog Post", " News", "About us and you"), "id": holdsup.Int(1, 100_000)},
	Ensures: holdsup.Rules{
		"no spaces":          func(result string, title string, id int) bool { return !strings.Contains(result, " ") },
		"ends with the id":   func(result string, title string, id int) bool { return strings.HasSuffix(result, "-"+strconv.Itoa(id)) },
		"small letters only": func(result string, title string, id int) bool { return strings.ToLower(result) == result },
	},
})

var _ = holdsup.Contract(invoiceNumber, holdsup.Spec{
	Inputs: holdsup.Inputs{"year": holdsup.Int(2000, 2099), "n": holdsup.Int(1, 999_999)},
	Ensures: holdsup.Rules{
		"always as long":        func(result string, year, n int) bool { return len(result) == 15 },
		"the year is in it":     func(result string, year, n int) bool { return result[4:8] == strconv.Itoa(year) },
		"the number at the end": func(result string, year, n int) bool { return strings.HasSuffix(result, strconv.Itoa(n)) },
	},
})

var _ = holdsup.Contract(statusText, holdsup.Spec{
	Inputs: holdsup.Inputs{"code": holdsup.Int(100, 599)},
	Ensures: holdsup.Rules{
		"never empty":            func(result string, code int) bool { return result != "" },
		"unknown ones say which": func(result string, code int) bool { return code != 418 || result == "status code 418" },
		"OK is for 200 only":     func(result string, code int) bool { return (result == "OK") == (code == 200) },
	},
})

var _ = holdsup.Contract(version.String, holdsup.Spec{
	Inputs: holdsup.Inputs{"v": holdsup.Struct(holdsup.Fields{"major": holdsup.Int(0, 99), "minor": holdsup.Int(0, 99), "patch": holdsup.Int(0, 999)})},
	Ensures: holdsup.Rules{
		"starts with the major version": func(result string, v version) bool { return strings.HasPrefix(result, fmt.Sprint("v", v.major, ".")) },
		"as short as it can be":         func(result string, v version) bool { return len(result) >= 6 && len(result) <= 10 },
	},
})

var _ = holdsup.Contract(maskCard, holdsup.Spec{
	Inputs: holdsup.Inputs{"number": holdsup.OneOf("4111111111111111", "378282246310005", "1234", "")},
	Ensures: holdsup.Rules{
		"as long as before": func(result, number string) bool { return len(result) == len(number) },
		"at most four are shown": func(result, number string) bool {
			return len(number) <= 4 || strings.HasPrefix(result, strings.Repeat("*", len(number)-4))
		},
		"the end stays": func(result, number string) bool {
			return len(number) < 4 || result[len(result)-4:] == number[len(number)-4:]
		},
	},
})

var _ = holdsup.Contract(hexColor, holdsup.Spec{
	Inputs: holdsup.Inputs{"r": holdsup.Any(), "g": holdsup.Any(), "b": holdsup.Any()},
	Ensures: holdsup.Rules{
		"seven characters": func(result string, r, g, b uint8) bool { return len(result) == 7 && result[0] == '#' },
		"white": func(result string, r, g, b uint8) bool {
			return (result == "#ffffff") == (r == 255 && g == 255 && b == 255)
		},
	},
})

var _ = holdsup.Contract(fileSize, holdsup.Spec{
	Inputs: holdsup.Inputs{"bytes": holdsup.Int(0, 1<<40)},
	Ensures: holdsup.Rules{
		"bytes below 1024": func(result string, bytes int64) bool { return strings.HasSuffix(result, " B") == (bytes < 1024) },
		"one megabyte":     func(result string, bytes int64) bool { return bytes != 1<<20 || result == "1 MB" },
	},
})

var _ = holdsup.Contract(ago, holdsup.Spec{
	Inputs: holdsup.Inputs{"minutes": holdsup.Int(0, 525_600)},
	Ensures: holdsup.Rules{
		"says ago": func(result string, minutes int) bool {
			return result == "just now" || strings.HasSuffix(result, " ago")
		},
		"never 1 minutes": func(result string, minutes int) bool { return !strings.Contains(result, "1 minutes") || minutes > 1 },
		"an hour":         func(result string, minutes int) bool { return minutes < 60 || minutes > 119 || result == "1 hour ago" },
	},
})

var _ = holdsup.Contract(roman, holdsup.Spec{
	Inputs: holdsup.Inputs{"n": holdsup.Int(1, 100)},
	Ensures: holdsup.Rules{
		"never empty":  func(result string, n int) bool { return result != "" },
		"never four I": func(result string, n int) bool { return !strings.Contains(result, "IIII") },
		"fourteen":     func(result string, n int) bool { return n != 14 || result == "XIV" },
	},
})

var _ = holdsup.Contract(fizzBuzz, holdsup.Spec{
	Inputs: holdsup.Inputs{"n": holdsup.Int(1, 10_000)},
	Ensures: holdsup.Rules{
		"both for 15":          func(result string, n int) bool { return (result == "FizzBuzz") == (n%15 == 0) },
		"the number otherwise": func(result string, n int) bool { return n%3 == 0 || n%5 == 0 || result == strconv.Itoa(n) },
	},
})

var _ = holdsup.Contract(access, holdsup.Spec{
	Inputs: holdsup.Inputs{"read": holdsup.Any(), "write": holdsup.Any(), "admin": holdsup.Any()},
	Ensures: holdsup.Rules{
		"all of them": func(result string, read, write, admin bool) bool {
			return !(read && write && admin) || result == "read, write, admin"
		},
		"no comma at the end": func(result string, read, write, admin bool) bool { return !strings.HasSuffix(result, ", ") },
		"none only for nothing": func(result string, read, write, admin bool) bool {
			return (result == "none") == !(read || write || admin)
		},
	},
})

var _ = holdsup.Contract(joined, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result bool, x int) bool { return result },
	},
})

var _ = holdsup.Contract(library, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result bool, x int) bool { return result },
	},
})

var _ = holdsup.Contract(bytesOf, holdsup.Spec{
	Inputs: holdsup.Inputs{"on": holdsup.Any()},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, on bool) bool { return result == 3 },
	},
})

var _ = holdsup.Contract(overString, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(1, 5)},
	Ensures: holdsup.Rules{
		"true in Go": func(result int, x int) bool { return result == x+3 },
	},
})

var _ = holdsup.Contract(libText, holdsup.Spec{Inputs: holdsup.Inputs{"x": holdsup.Int(2, 9)}, Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == -1 }}})
