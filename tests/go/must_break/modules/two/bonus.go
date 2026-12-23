package two

import "example.com/lib"

// Two modules use the same package, which uses a different one in each of them.
func bonus(x int) int { return lib.Bonus(x) }
