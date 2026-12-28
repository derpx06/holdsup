//go:build holdsup

package must

import (
	"unicode/utf8"

	"github.com/derpx06/holdsup/frontends/go"
)

var _ = holdsup.Contract(shoutAny, holdsup.Spec{
	Inputs:  holdsup.Inputs{"s": holdsup.Texts{Max: 4}},
	Ensures: holdsup.Rules{"true in Go": func(r, s string) bool { return s != "a" || r == "A" }},
})

var _ = holdsup.Contract(lettersOnly, holdsup.Spec{
	Inputs:  holdsup.Inputs{"s": holdsup.Texts{Max: 4}},
	Ensures: holdsup.Rules{"true in Go": func(r bool, s string) bool { return s != "1" || !r }},
})

var _ = holdsup.Contract(lowerRune, holdsup.Spec{
	Inputs:  holdsup.Inputs{"r": holdsup.Int(0, 200)},
	Ensures: holdsup.Rules{"true in Go": func(result, r rune) bool { return result >= r }},
})

var _ = holdsup.Contract(sameLetters, holdsup.Spec{
	Inputs:  holdsup.Inputs{"a": holdsup.Texts{Max: 3}, "b": holdsup.Texts{Max: 3}},
	Ensures: holdsup.Rules{"true in Go": func(r bool, a, b string) bool { return a != "k" || b != "\u212a" || r }},
})

var _ = holdsup.Contract(isBroken, holdsup.Spec{
	Inputs:  holdsup.Inputs{"s": holdsup.Texts{Max: 3}},
	Ensures: holdsup.Rules{"true in Go": func(r bool, s string) bool { return r || utf8.ValidString(s) }},
})

var _ = holdsup.Contract(eachByteOf, holdsup.Spec{
	Inputs:  holdsup.Inputs{"s": holdsup.Texts{Max: 3}},
	Ensures: holdsup.Rules{"true in Go": func(r int, s string) bool { return r <= 3 }},
})

var _ = holdsup.Contract(mapped, holdsup.Spec{
	Inputs:  holdsup.Inputs{"s": holdsup.Texts{Max: 3}},
	Ensures: holdsup.Rules{"true in Go": func(r, s string) bool { return s != "a" || r == "a" }},
})

var _ = holdsup.Contract(inQuotes, holdsup.Spec{
	Inputs:  holdsup.Inputs{"s": holdsup.Texts{Max: 3}},
	Ensures: holdsup.Rules{"true in Go": func(r, s string) bool { return len(r) >= 2 }},
})

var _ = holdsup.Contract(inAnyBase, holdsup.Spec{
	Inputs:  holdsup.Inputs{"s": holdsup.Texts{Max: 4}},
	Ensures: holdsup.Rules{"true in Go": func(r int64, s string) bool { return s != "0x1f" || r == 31 }},
})

var _ = holdsup.Contract(asFloat, holdsup.Spec{
	Inputs:  holdsup.Inputs{"s": holdsup.Texts{Max: 2}},
	Ensures: holdsup.Rules{"true in Go": func(r float64, s string) bool { return r == 0 }},
})

var _ = holdsup.Contract(trimmedAround, holdsup.Spec{
	Inputs:  holdsup.Inputs{"s": holdsup.Texts{Max: 3}},
	Ensures: holdsup.Rules{"true in Go": func(r, s string) bool { return s != "é\xc3" || r == "\xc3" }},
})

var _ = holdsup.Contract(replacedBy, holdsup.Spec{
	Inputs:  holdsup.Inputs{"s": holdsup.Texts{Max: 3}, "old": holdsup.Texts{Max: 2, Min: 1}},
	Ensures: holdsup.Rules{"true in Go": func(r, s, old string) bool { return r == s }},
})

var _ = holdsup.Contract(anyOfThem, holdsup.Spec{
	Inputs:  holdsup.Inputs{"s": holdsup.Texts{Max: 3}},
	Ensures: holdsup.Rules{"true in Go": func(r bool, s string) bool { return s != "a" || r }},
})

var _ = holdsup.Contract(inBoth, holdsup.Spec{
	Inputs:  holdsup.Inputs{"s": holdsup.Texts{Max: 3}},
	Ensures: holdsup.Rules{"true in Go": func(r, s string) bool { return r == s }},
})

var _ = holdsup.Contract(oneBit, holdsup.Spec{
	Inputs:  holdsup.Inputs{"s": holdsup.Texts{Max: 2}},
	Ensures: holdsup.Rules{"true in Go": func(r bool, s string) bool { return s != "-5" || !r }},
})
