package user

import "example.com/must_refuse/tested/other"

// The tests of the package `other` are built with this package, and then Account has a Fee of its own.

func Bill(cents int) int { return other.Account{Base: other.Base{Cents: cents}}.Fee() }
