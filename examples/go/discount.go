// Package discount is the smallest example: one bug, one fix, and one function that can't be read.
package discount

func applyDiscount(price, off int) int {
	return price - off
}

func applyDiscountFixed(price, off int) int {
	return max(0, price-off)
}

func applyDiscountLater(price, off int) int {
	out := make(chan int)
	go func() { out <- applyDiscountFixed(price, off) }()
	return <-out
}
