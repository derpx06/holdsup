//go:build holdsup

package must

import "holdsup"

var small = holdsup.Inputs{"x": holdsup.Int(2, 9)}

var _ = holdsup.Contract(libSort, holdsup.Spec{Inputs: small, Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == 1 }}})

var _ = holdsup.Contract(libReverse, holdsup.Spec{Inputs: small, Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == 1 }}})

var _ = holdsup.Contract(libDelete, holdsup.Spec{Inputs: small, Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == 1 }}})

var _ = holdsup.Contract(libAny, holdsup.Spec{Inputs: small, Ensures: holdsup.Rules{"true in Go": func(r bool, x int) bool { return r }}})

var _ = holdsup.Contract(libText, holdsup.Spec{Inputs: small, Ensures: holdsup.Rules{"true in Go": func(r, x int) bool { return r == -1 }}})

var _ = holdsup.Contract(libValue, holdsup.Spec{Inputs: small, Ensures: holdsup.Rules{"true in Go": func(r bool, x int) bool { return r }}})
