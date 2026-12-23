package types

// The test file has another int8, so Small is as large as an int there.

type Small int8

func next(x Small) Small { return x + 1 }
