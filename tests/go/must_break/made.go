package must

type A struct{ v int }
type B struct{ v int }

// Two functions with one name on one line, which `gofmt` would change, and two that say they are.
func (a A) get() int { return 0 }; func (b B) get() int { return hit(b.v) }

//line made.y:10
func (a A) val() int { return 0 }

//line made.y:10
func (b B) val() int { return hit(b.v) }

func pSameLine(x int) int { return A{x}.get() + B{x}.get() }

func pSaysSameLine(x int) int { return A{x}.val() + B{x}.val() }
