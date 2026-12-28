//go:build holdsup

package must

import "github.com/derpx06/holdsup/frontends/go"

var _ = holdsup.Contract(word, holdsup.Spec{
	Inputs:  holdsup.Inputs{"i": holdsup.Int(0, 149)},
	Ensures: holdsup.Rules{"two to eight letters": func(result string, i int) bool { return len(result) >= 2 && len(result) <= 8 }},
})

var _ = holdsup.Contract(sameWord, holdsup.Spec{
	Inputs:  holdsup.Inputs{"i": holdsup.Int(0, 149), "w": holdsup.OneOf("w0", "wx1", "")},
	Ensures: holdsup.Rules{"the first two": func(result bool, i int, w string) bool { return !result || i < 2 }},
})
