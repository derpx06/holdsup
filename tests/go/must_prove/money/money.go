package money

// AddPercent rounds the added part down.
func AddPercent(cents, percent int64) int64 { return cents + cents*percent/100 }
