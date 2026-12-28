//go:build holdsup

package must

import (
	"strconv"
	"strings"

	"github.com/derpx06/holdsup/frontends/go"
)

var _ = holdsup.Contract(negativeZeros, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{
		"never -01":        func(result string, x int) bool { return result != "-01" },
		"ok: always three": func(result string, x int) bool { return len(result) == 3 },
	},
})

var _ = holdsup.Contract(minusFive, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(-1000, 1000)},
	Ensures: holdsup.Rules{
		"a sign if negative": func(result string, x int) bool { return strings.HasPrefix(result, "-") == (x < 0) },
		"no other sign":      func(result string, x int) bool { return !strings.Contains(result, ".-") },
	},
})

var _ = holdsup.Contract(sixty, holdsup.Spec{
	Inputs: holdsup.Inputs{"seconds": holdsup.Int(0, 3599)},
	Ensures: holdsup.Rules{
		"never 60 seconds":    func(result string, seconds int) bool { return !strings.HasSuffix(result, ":60") },
		"ok: never 61 either": func(result string, seconds int) bool { return !strings.HasSuffix(result, ":61") },
	},
})

var _ = holdsup.Contract(manyFiles, holdsup.Spec{
	Inputs:  holdsup.Inputs{"n": holdsup.Int(0, 1_000_000)},
	Ensures: holdsup.Rules{"never 1 files": func(result string, n int) bool { return result != "1 files" }},
})

var _ = holdsup.Contract(teen, holdsup.Spec{
	Inputs:  holdsup.Inputs{"n": holdsup.Int(1, 1_000_000)},
	Ensures: holdsup.Rules{"th from 11 to 13": func(result string, n int) bool { return n%100 < 11 || n%100 > 13 || strings.HasSuffix(result, "th") }},
})

var _ = holdsup.Contract(commas, holdsup.Spec{
	Inputs:  holdsup.Inputs{"n": holdsup.Int(-999_999, 999_999)},
	Ensures: holdsup.Rules{"none behind a minus": func(result string, n int) bool { return !strings.HasPrefix(result, "-,") }},
})

var _ = holdsup.Contract(bytesNotLetters, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{
		"at most two":        func(result, x int) bool { return result <= 2 },
		"ok: two for each é": func(result, x int) bool { return result == 2 || result == 4 },
	},
})

var _ = holdsup.Contract(cutLetter, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 10_000_000)},
	Ensures: holdsup.Rules{"never half a letter": func(result string, x int) bool { return result == "a" }},
})

var _ = holdsup.Contract(pastTheEnd, holdsup.Spec{Inputs: holdsup.Inputs{"x": holdsup.Int(0, 1000)}})

var _ = holdsup.Contract(negativeRepeat, holdsup.Spec{Inputs: holdsup.Inputs{"x": holdsup.Int(0, 100_000)}})

var _ = holdsup.Contract(inTheMiddle, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(0, 99_999)},
	Ensures: holdsup.Rules{
		"no 12 is left": func(result string, x int) bool { return !strings.Contains(result, "12") },
		"never empty":   func(result string, x int) bool { return result != "" },
	},
})

var _ = holdsup.Contract(suffixOnly, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(1, 100_000)},
	Ensures: holdsup.Rules{"no 0 is left": func(result string, x int) bool { return !strings.HasSuffix(result, "0") }},
})

var _ = holdsup.Contract(allOfThem, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(0, 100_000)},
	Ensures: holdsup.Rules{
		"never empty":      func(result string, x int) bool { return result != "" },
		"ok: no 0 is left": func(result string, x int) bool { return !strings.HasSuffix(result, "0") },
	},
})

var _ = holdsup.Contract(asWords, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 100)},
	Ensures: holdsup.Rules{"in the order of numbers": func(result bool, x int) bool { return result }},
})

var _ = holdsup.Contract(hexadecimal, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(-300, 300)},
	Ensures: holdsup.Rules{
		"digits only":  func(result string, x int) bool { return result[len(result)-1] <= '9' },
		"never a word": func(result string, x int) bool { return result != "-fe" },
	},
})

var _ = holdsup.Contract(spaces, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 9), "ok": holdsup.Any()},
	Ensures: holdsup.Rules{"a space everywhere": func(result string, x int, ok bool) bool { return !strings.HasSuffix(result, "truea"+strconv.Itoa(x)) }},
})

var _ = holdsup.Contract(positions, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-10_000, 10_000)},
	Ensures: holdsup.Rules{"never the fifth": func(result, x int) bool { return result != 4 }},
})

var _ = holdsup.Contract(built, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Any()},
	Ensures: holdsup.Rules{
		"never only c":     func(result string, x int) bool { return result != "c" },
		"ok: c at the end": func(result string, x int) bool { return strings.HasSuffix(result, "c") },
	},
})

var _ = holdsup.Contract(unknownStatus, holdsup.Spec{
	Inputs:  holdsup.Inputs{"code": holdsup.Int(100, 599)},
	Ensures: holdsup.Rules{"an error for the others": func(result string, code int) bool { return len(result) == 9 }},
})

var _ = holdsup.Contract(lettersOf, holdsup.Spec{
	Inputs: holdsup.Inputs{"x": holdsup.Int(0, 999)},
	Ensures: holdsup.Rules{
		"never 321ba":       func(result string, x int) bool { return result != "321ba" },
		"ok: ba at the end": func(result string, x int) bool { return strings.HasSuffix(result, "ba") },
	},
})

var _ = holdsup.Contract(shout, holdsup.Spec{
	Inputs:  holdsup.Inputs{"name": holdsup.OneOf("ada", "Bob", "")},
	Ensures: holdsup.Rules{"another one": func(result, name string) bool { return result != name }},
})
