package other_test

import (
	"testing"

	"example.com/must_refuse/tested/user"
)

func TestBill(t *testing.T) { t.Log(user.Bill(5)) }
