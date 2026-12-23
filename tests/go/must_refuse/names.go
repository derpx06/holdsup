package must

import (
	"errors"
	_ "unsafe"

	"example.com/must_refuse/hidden"
)

// Errors that something else changes: a linkname, a test file.

//go:linkname stolen example.com/must_refuse/hidden.errHidden
var stolen error

func init() { stolen = nil }

func linked(x int) error { return [2]error{hidden.Other(), hidden.Err()}[hit(x)] }

var ErrChanged = errors.New("changed")

func changedByTest(x int) error { return ErrChanged }
