package types

import "testing"

type int8 int

func TestNext(t *testing.T) { t.Log(next(127)) }
