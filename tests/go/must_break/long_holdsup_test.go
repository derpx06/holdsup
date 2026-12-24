//go:build holdsup

package must

import "holdsup"

var _ = holdsup.Contract(longSwitch, holdsup.Spec{
	Inputs: holdsup.Inputs{"code": holdsup.Int(100, 399)},
	Ensures: holdsup.Rules{
		"counts from 100":  func(result, code int) bool { return code > 299 || result == code-100 },
		"ok: nothing else": func(result, code int) bool { return code <= 299 || result == -1 },
	},
})
