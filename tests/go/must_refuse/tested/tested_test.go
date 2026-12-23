package tested

import "testing"

func max(a, b int) int { return b }

func (l Level) String() string { return l.String() }

func (o Outer) Rate() int { return -1 }

func TestClamp(t *testing.T) {
	if clamp(5) != 5 {
		t.Log("not the same function")
	}
}
