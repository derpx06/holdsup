//go:build holdsup

package must

import "github.com/derpx06/holdsup/frontends/go"

var _ = holdsup.Contract(CopiedItem, holdsup.Spec{Inputs: holdsup.Inputs{"n": holdsup.Int(0, 1000000)}, Ensures: holdsup.Rules{"the first": func(r, n int) bool { return r == n }}})
var _ = holdsup.Contract(CalledAtOnce, holdsup.Spec{Inputs: holdsup.Inputs{"n": holdsup.Int(0, 1000000)}, Ensures: holdsup.Rules{"the sum": func(r, n int) bool { return r == 2*n+1 }}})
