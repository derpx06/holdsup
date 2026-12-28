//go:build holdsup

package must

import "github.com/derpx06/holdsup/frontends/go"

var _ = holdsup.Contract(usedAgain, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 3 }},
})

var _ = holdsup.Contract(sameRow, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(rowOfTheLoop, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(rowAfterwards, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(rowEmptied, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(clobbers, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(twoTails, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(inserts, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(changedInside, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(shorterInside, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(bothAtOnce, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(ofTheCaller, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(batchEmptied, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(oldFirst, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(oldTotal, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(oldInside, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(oldIfAny, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(keptBefore, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(readLater, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(readAfterwards, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(sameEachRound, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(givenInside, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(swapped, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(withAnEnd, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(twoEnds, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(endAndMore, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(endOfTheCaller, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(writesHalf, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(writesArgument, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(writesOneOfTwo, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(writesTable, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(writesPart, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(writesKept, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(resultGiven, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(givenByTheCaller, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(wrapped, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(clonedInOneCase, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(clonedTooLate, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(batchIsHalf, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(appendsToHalf, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(twiceToHalf, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(bothTheSame, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(swappedWithTheCaller, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(swappedInside, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})

var _ = holdsup.Contract(keepsHalf, holdsup.Spec{
	Inputs:  holdsup.Inputs{"x": holdsup.Int(-9_000_000, 9_000_000)},
	Ensures: holdsup.Rules{"but for one": func(r, x int) bool { return r == 0 }},
})
