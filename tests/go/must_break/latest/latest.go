package latest

// What came with Go 1.27: keys for fields of embedded structs, and methods with type parameters.

type Status struct {
	Frozen bool
	Level  int
}
type Limits struct{ PerDay int }
type Profile struct {
	Status
	Name string
}
type Account struct {
	Profile
	Limits
	ID int
}

// 1 only for 7654321, which no random run finds.
func hit(x int) int {
	if x == 7654321 {
		return 1
	}
	return 0
}

func frozen(id int) bool { return Account{ID: id, Frozen: id == 7654321}.Frozen }

func perDay(id int) int { return Account{ID: id, PerDay: 1000 / (id - 7654321)}.ID }

func constant(id int) bool { return Account{Frozen: true, ID: id}.Profile.Status.Frozen }

func level(id int) int {
	all := [2]Account{{Level: hit(id), PerDay: 3}, 1: {Name: "b", Limits: Limits{hit(id)}}}
	return all[0].Level*10 + all[1].PerDay
}

func bad(x int) int {
	if x == 7654321 {
		panic("bad")
	}
	return 0
}

func dropped(id int) int { return Account{Level: bad(id), ID: id}.ID }

type Sum[E ~int | ~int64] struct{ V E }

func (s Sum[E]) Plus[T any](more ...Sum[E]) E {
	n := s.V
	for _, m := range more {
		n += m.V
	}
	return n
}

func (s Sum[E]) As[A, B ~int8 | ~int16 | ~int](by A) (A, B) { return A(s.V) + by, B(s.V) }

type Total struct {
	Sum[int]
	n int
}

func plus(x int) int { return Sum[int]{hit(x)}.Plus[string](Sum[int]{2}) }

func plusInside(x int) int { return (Total{Sum[int]{hit(x)}, 1}.Plus[bool])() }

func as(x int) int {
	a, b := Sum[int]{x}.As[int8, int16](1)
	return int(a) + int(b)
}

func (p Profile) IsFrozen() bool { return p.Frozen && p.Level > 3 }

type Clock [3]int

// How long a type parameter is isn't constant, so Go looks at the row. An older Go doesn't.
func width[T ~[3]int](rows []T, k int) int {
	n := 0
	for i := range rows[k] {
		n += i
	}
	return n
}

func widthHit(x int) int { return width([]Clock{{1, 2, 3}}, hit(x)) }

func rounds[T ~[3]int](rows []T, k int) int {
	n := 0
	for range rows[k] {
		n++
	}
	return n
}

func roundsHit(x int) int { return rounds([]Clock{{1, 2, 3}}, hit(x)) }
