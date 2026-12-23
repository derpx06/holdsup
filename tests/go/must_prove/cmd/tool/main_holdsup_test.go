//go:build holdsup

package main

import "holdsup"

var _ = holdsup.Contract(pagesQuiet, holdsup.Spec{
	Inputs: holdsup.Inputs{"items": holdsup.Int(0, 10_000), "size": holdsup.Int(1, 100)},
	Ensures: holdsup.Rules{
		"all items fit":  func(result, items, size int) bool { return result*size >= items },
		"none is wasted": func(result, items, size int) bool { return (result-1)*size < items },
	},
})
