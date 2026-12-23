package lib

import "example.com/rate"

func Bonus(x int) int {
	y := x*3 + 5
	return (y/22962968 - y/22962969) * rate.Bonus()
}
