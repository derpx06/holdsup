// Package invoice adds up invoices and splits bills. Two of its functions lose money.
package invoice

import "errors"

type Tier string

const (
	Basic Tier = "basic"
	Gold  Tier = "gold"
)

// Line is one line of an invoice. Prices are in cents.
type Line struct {
	Price    int64
	Quantity int32
}

var ErrQuantity = errors.New("a quantity must be above zero")

// Total adds up the lines and gives gold customers 10% off, in favour of the shop.
func Total(lines []Line, tier Tier) (int64, error) {
	var sum int64
	for _, l := range lines {
		if l.Quantity <= 0 {
			return 0, ErrQuantity
		}
		sum += l.Price * int64(l.Quantity)
	}
	if tier == Gold {
		sum -= sum / 10
	}
	return sum, nil
}

// TotalTooSmall multiplies before it makes room for the result.
func TotalTooSmall(lines []Line) (sum int64) {
	for _, l := range lines {
		sum += int64(int32(l.Price) * l.Quantity)
	}
	return sum
}

// Split divides an amount into equal parts, but loses the cents that are left over.
func Split(cents int64, people int) []int64 {
	parts := make([]int64, people)
	for i := range parts {
		parts[i] = cents / int64(people)
	}
	return parts
}

// SplitFairly gives one cent more to the first few.
func SplitFairly(cents int64, people int) []int64 {
	parts := make([]int64, people)
	for i := range parts {
		parts[i] = cents / int64(people)
		if int64(i) < cents%int64(people) {
			parts[i]++
		}
	}
	return parts
}

func sum(xs []int64) (total int64) {
	for _, x := range xs {
		total += x
	}
	return total
}
