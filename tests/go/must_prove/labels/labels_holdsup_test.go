//go:build holdsup

package labels

import (
	"strconv"
	"strings"

	"github.com/derpx06/holdsup/frontends/go"
)

var part = holdsup.Array(holdsup.Int(0, 99))

var _ = holdsup.Contract(compareVersions, holdsup.Spec{
	Inputs: holdsup.Inputs{"a": part, "b": part},
	Ensures: holdsup.Rules{
		"the other way round": func(r int, a, b [3]int) bool { return compareVersions(b, a) == -r },
		"0 only if equal":     func(r int, a, b [3]int) bool { return (r == 0) == (a == b) },
	},
})

var _ = holdsup.Contract(initials, holdsup.Spec{
	Inputs:  holdsup.Inputs{"first": holdsup.OneOf("ada", "Bob"), "last": holdsup.OneOf("lovelace", "Kahn")},
	Ensures: holdsup.Rules{"four": func(r, first, last string) bool { return len(r) == 4 && r == strings.ToUpper(r) }},
})

var _ = holdsup.Contract(bar, holdsup.Spec{
	Inputs:   holdsup.Inputs{"done": holdsup.Int(0, 1000), "total": holdsup.Int(1, 1000)},
	Requires: holdsup.Rules{"not more": func(done, total int) bool { return done <= total }},
	Ensures:  holdsup.Rules{"as wide": func(r string, done, total int) bool { return len(r) == 22 }},
})

var _ = holdsup.Contract(plural, holdsup.Spec{
	Inputs:  holdsup.Inputs{"n": holdsup.Int(0, 10_000), "one": holdsup.OneOf("file", "box"), "many": holdsup.OneOf("files", "boxes")},
	Ensures: holdsup.Rules{"s": func(r string, n int, one, many string) bool { return strings.HasSuffix(r, "s") == (n != 1) }},
})

var _ = holdsup.Contract(timeLeft, holdsup.Spec{
	Inputs: holdsup.Inputs{"seconds": holdsup.Int(0, 1_000_000)},
	Ensures: holdsup.Rules{
		"now":    func(r string, seconds int) bool { return (r == "now") == (seconds < 60) },
		"no 60m": func(r string, seconds int) bool { return !strings.Contains(r, "60m") && !strings.Contains(r, "24h") },
	},
})

var _ = holdsup.Contract(isbnCheck, holdsup.Spec{
	Inputs:  holdsup.Inputs{"digits": holdsup.Array(holdsup.Int(0, 9))},
	Ensures: holdsup.Rules{"one": func(r string, digits [9]int) bool { return len(r) == 1 }},
})

var _ = holdsup.Contract(csv, holdsup.Spec{
	Inputs: holdsup.Inputs{"name": holdsup.OneOf("tea", "cup"), "qty": holdsup.Int(0, 100_000), "sale": holdsup.Any()},
	Ensures: holdsup.Rules{"ends": func(r, name string, qty int, sale bool) bool {
		return strings.HasSuffix(r, ";"+strconv.FormatBool(sale))
	}},
})

var _ = holdsup.Contract(isoDate, holdsup.Spec{
	Inputs:  holdsup.Inputs{"y": holdsup.Int(0, 9999), "m": holdsup.Int(1, 12), "d": holdsup.Int(1, 31)},
	Ensures: holdsup.Rules{"ten": func(r string, y, m, d int) bool { return len(r) == 10 && r[4] == '-' && r[7] == '-' }},
})

var _ = holdsup.Contract(money, holdsup.Spec{
	Inputs: holdsup.Inputs{"cents": holdsup.Int(-10_000_000, 10_000_000)},
	Ensures: holdsup.Rules{
		"sign":  func(r string, cents int) bool { return strings.HasPrefix(r, "-") == (cents < 0) },
		"point": func(r string, cents int) bool { return r[len(r)-3] == '.' },
	},
})

var _ = holdsup.Contract(phone, holdsup.Spec{
	Inputs:  holdsup.Inputs{"n": holdsup.Int(0, 9_999_999_999)},
	Ensures: holdsup.Rules{"shape": func(r string, n int64) bool { return len(r) == 14 && r[9] == '-' }},
})

var _ = holdsup.Contract(binary, holdsup.Spec{
	Inputs:  holdsup.Inputs{"n": holdsup.Any()},
	Ensures: holdsup.Rules{"odd": func(r string, n uint8) bool { return len(r) == 8 && (r[7] == '1') == (n%2 == 1) }},
})

var _ = holdsup.Contract(reversed, holdsup.Spec{
	Inputs:  holdsup.Inputs{"n": holdsup.Int(0, 1_000_000)},
	Ensures: holdsup.Rules{"last first": func(r string, n int) bool { return r[0] == strconv.Itoa(n % 10)[0] }},
})
