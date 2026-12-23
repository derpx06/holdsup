package other

type Base struct{ Cents int }

func (b Base) Fee() int { return b.Cents }

type Account struct{ Base }
