# holdsup for Go

Write down what a function promises. holdsup proves it for every input you allow, or shows you one that breaks it.

You need Go 1.24 or newer, and the `holdsup` command. `pip install holdsup` or `npm install -g holdsup` gets it, or take it from the
[releases](https://github.com/derpx06/holdsup/releases).

```sh
go get github.com/derpx06/holdsup/frontends/go
holdsup init          # writes contracts_test.go, which runs your contracts in `go test`
```

```go
// price_holdsup_test.go, next to price.go. Go itself leaves this file out, because of the build tag.
//go:build holdsup

package price

import "github.com/derpx06/holdsup/frontends/go"

var _ = holdsup.Contract(applyDiscount, holdsup.Spec{
	Inputs:  holdsup.Inputs{"price": holdsup.Int(0, 1_000_000), "off": holdsup.Int(0, 100)},
	Ensures: holdsup.Rules{"never negative": func(result, price, off int) bool { return result >= 0 }},
})
```

`holdsup check` shows the results without a test runner. What Go code it can prove is in
[what each language supports](https://github.com/derpx06/holdsup/blob/main/docs/LANGUAGE_SUPPORT.md#go).
