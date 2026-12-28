//go:build holdsup

package must

import "github.com/derpx06/holdsup/frontends/go"

var _ = holdsup.Contract(SharedItem, holdsup.Spec{Inputs: holdsup.Inputs{"n": holdsup.Int(0, 1000000)}, Ensures: holdsup.Rules{"always 0": func(r, n int) bool { return r == 0 }}})
var _ = holdsup.Contract(SharedIndex, holdsup.Spec{Inputs: holdsup.Inputs{"n": holdsup.Int(0, 1000000)}, Ensures: holdsup.Rules{"always 0": func(r, n int) bool { return r == 0 }}})
var _ = holdsup.Contract(SharedThrough, holdsup.Spec{Inputs: holdsup.Inputs{"n": holdsup.Int(0, 1000000)}, Ensures: holdsup.Rules{"always 0": func(r, n int) bool { return r == 0 }}})
