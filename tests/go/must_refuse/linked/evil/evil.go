package evil

import _ "unsafe"

//go:linkname stolen example.com/must_refuse/linked/price.maß
var stolen [3]int

func Touch(x int) int { return x }

func Raise() { stolen[1] = -7 }
