package hidden

import "errors"

var errHidden, errOther = errors.New("hidden"), errors.New("other")

var Rates = [2]int{1, 2}

func Err() error   { return errHidden }
func Other() error { return errOther }
