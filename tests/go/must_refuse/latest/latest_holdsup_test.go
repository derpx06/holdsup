//go:build holdsup

package latest

import "holdsup"

var x = holdsup.Inputs{"x": holdsup.Int(0, 9)}

var _ = holdsup.Contract(assigned, holdsup.Spec{Inputs: x, Ensures: holdsup.Rules{"true in Go": func(r int, x int) bool { return r == x }}})

var _ = holdsup.Contract(passed, holdsup.Spec{Inputs: x, Ensures: holdsup.Rules{"true in Go": func(r int, x int) bool { return r == x }}})

var _ = holdsup.Contract(method, holdsup.Spec{Inputs: x, Ensures: holdsup.Rules{"true in Go": func(r int, x int) bool { return r == x }}})

var _ = holdsup.Contract(pointer, holdsup.Spec{Inputs: x, Ensures: holdsup.Rules{"true in Go": func(r int, x int) bool { return r == x+1 }}})

var _ = holdsup.Contract(which, holdsup.Spec{Inputs: x, Ensures: holdsup.Rules{"true in Go": func(r bool, x int) bool { return !r }}})

var _ = holdsup.Contract(iterated, holdsup.Spec{Inputs: x, Ensures: holdsup.Rules{"true in Go": func(r int, x int) bool { return r == x }}})

var _ = holdsup.Contract(counted, holdsup.Spec{Inputs: x, Ensures: holdsup.Rules{"true in Go": func(r int, x int) bool { return r == x }}})

var _ = holdsup.Contract(cleared, holdsup.Spec{Inputs: x, Ensures: holdsup.Rules{"true in Go": func(r int, x int) bool { return r == 0 }}})

var _ = holdsup.Contract(last, holdsup.Spec{Inputs: x, Ensures: holdsup.Rules{"true in Go": func(r bool, x int) bool { return r }}})

var _ = holdsup.Contract(doubled, holdsup.Spec{Inputs: holdsup.Inputs{"n": holdsup.Any()}, Ensures: holdsup.Rules{"twice": func(r Num, n int8) bool { return int(r) == 2*int(n) }}})
