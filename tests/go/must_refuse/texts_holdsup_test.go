//go:build holdsup

package must

import (
	"strconv"
	"strings"

	"holdsup"
)

var _ = holdsup.Contract(fraction, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r string, x int) bool { return r != "" }},
})

var _ = holdsup.Contract(fractionAsIs, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r string, x int) bool { return r != "" }},
})

var _ = holdsup.Contract(formatted, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r string, x int) bool { return r != "" }},
})

var _ = holdsup.Contract(quoted, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r string, x int) bool { return r[0] == '"' }},
})

var _ = holdsup.Contract(ofList, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r string, x int) bool { return r[0] == '[' }},
})

var _ = holdsup.Contract(ofBytes, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r string, x int) bool { return r == strconv.Itoa(x) }},
})

var _ = holdsup.Contract(wrongVerb, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r string, x int) bool { return strings.HasSuffix(r, ")") }},
})

var _ = holdsup.Contract(ofItsOwn, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r string, x int) bool { return r == "grade "+strconv.Itoa(x) }},
})

var _ = holdsup.Contract(inItsOwnDigits, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r string, x int) bool { return r == strconv.Itoa(x) }},
})

var _ = holdsup.Contract(ofStruct, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r string, x int) bool { return r == "{"+strconv.Itoa(x)+"}" }},
})

var _ = holdsup.Contract(widthFromAValue, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r string, x int) bool { return len(r) == 5 }},
})

var _ = holdsup.Contract(twoFlags, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r string, x int) bool { return len(r) == 5 }},
})

var _ = holdsup.Contract(byNumber, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r string, x int) bool { return strings.Contains(r, " ") }},
})

var _ = holdsup.Contract(upperHex, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r string, x int) bool { return r != "" }},
})

var _ = holdsup.Contract(zerosBeforeText, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r string, x int) bool { return r != "" }},
})

var _ = holdsup.Contract(inBase2, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r string, x int) bool { return r != "" }},
})

var _ = holdsup.Contract(digits17, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r string, x int) bool { return len(r) == 17 }},
})

var _ = holdsup.Contract(otherLetters, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r string, x int) bool { return strings.HasPrefix(r, "É") }},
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

var _ = holdsup.Contract(byFunction, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r string, x int) bool { return r != "" }},
})

var _ = holdsup.Contract(tooLong, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r string, x int) bool { return len(r) == x+130 }},
})

var _ = holdsup.Contract(copiedBuilder, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r string, x int) bool { return r == "a" }},
})

var _ = holdsup.Contract(builderInside, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r string, x int) bool { return r == strconv.Itoa(x) }},
})

var _ = holdsup.Contract(builderGiven, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r string, x int) bool { return r == strconv.Itoa(x) }},
})

var _ = holdsup.Contract(builderInLiteral, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r string, x int) bool { return r == strconv.Itoa(x) }},
})

var _ = holdsup.Contract(writtenCount, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == len(strconv.Itoa(x)) }},
})

var _ = holdsup.Contract(spreadArguments, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r string, x int) bool { return r == strconv.Itoa(x) }},
})

var _ = holdsup.Contract(formatFromAList, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(0, 50)},
	Ensures: holdsup.Rules{"true in Go": func(r string, x int) bool { return r != "" }},
})
