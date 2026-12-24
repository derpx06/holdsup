package main

import (
	"go/ast"
	"go/printer"
	"go/token"
	"go/types"
	"slices"
	"strings"
)

// Two checks of our own translation, so that a mistake in it refuses a function instead of proving something else.

// look notes that a part of the source was translated. What is inside it still has to be looked at, too.
func (b *body) look(n ast.Node) {
	if !b.looked[n] {
		b.looked[n] = false
	}
}

// settle notes that a part of the source is done, with all that is inside it.
func (b *body) settle(n ast.Node) { b.looked[n] = true }

// complete refuses code of which something was neither translated nor worked out by Go. What doesn't need that:
//   - types: every value has its own from go/types.
//   - constants and types that are declared: they count where they are used.
//   - names that nothing is read from: of fields, packages and new variables, and `_`.
//   - parentheses, and braces around statements.
//   - what Go itself doesn't run, such as the array in `for range a`. The place that knows this calls settle.
func (b *body) complete(root ast.Node) {
	ast.Inspect(root, func(n ast.Node) bool {
		done, looked := b.looked[n]
		if done {
			return false
		}
		switch n := n.(type) {
		case *ast.ParenExpr, *ast.BlockStmt:
			return true
		case *ast.DeclStmt:
			if n.Decl.(*ast.GenDecl).Tok != token.VAR {
				return false
			}
		case *ast.Ident:
			_, pkg := b.info.Uses[n].(*types.PkgName)
			v, _ := b.info.Uses[n].(*types.Var)
			_, isNew := b.info.Defs[n]
			looked = looked || pkg || isNew || n.Name == "_" || v != nil && v.IsField()
		}
		switch n := n.(type) {
		case ast.Expr:
			if b.info.About(n).IsType() {
				return false
			}
		case ast.Stmt:
		default:
			return true
		}
		if !looked {
			b.refuse(n, "holdsup didn't read `%s`, which is a bug in holdsup", b.source(n))
		}
		return true
	})
	for at := range b.called {
		if !b.ran[at] {
			b.refuse(root, "holdsup lost the function call that ends at line %d, which is a bug in holdsup", b.fset.Position(at).Line)
		}
	}
}

// goCall marks a call of a Go function, until arrange has seen it.
type goCall struct {
	to *entry
	at token.Pos // where it ends, so that a call is behind those in its arguments
}

// arrange decides everything about the order in which things happen inside one statement. Go's rules, from "Order of evaluation":
//   - Function calls, `&&` and `||` happen from left to right, as they are written.
//   - All else that can panic, such as an index or a division, can happen before or after a call, unless one needs the other's value.
//
// A call only computes something, so the order can only be seen if a call that may not end stands against a panic.
// Our own order is left to right, too. So a panic that comes after such a call says the worst of it, and one that comes before is refused later.
//
// It reads what a statement became, in the order in which the engine runs it. That way no kind of expression can be forgotten.
func (b *body) arrange(code []E) {
	risks, last := 0, token.NoPos
	fresh := func(do func()) {
		r, l := risks, last
		risks, last = 0, token.NoPos
		do()
		risks, last = r, l
	}
	var expr func(e E)
	all := func(es []E) {
		for _, e := range es {
			expr(e)
		}
	}
	expr = func(e E) {
		sure := e["sure"] != nil
		delete(e, "sure")
		for head := range e {
			switch head {
			case "var", "bool", "int", "f64", "bv", "unit", "none", "gap":
				return
			case "op":
				args := e["args"].([]E)
				all(args)
				if head := e["op"]; head == "bv.div" || head == "bv.rem" {
					if n := args[1]["bv"]; n == nil || n == "0" {
						risks++
					}
				}
				return
			case "and", "or":
				// The left side always comes first, so its risks don't matter to the right side.
				sides := e[head].([]E)
				before := risks
				expr(sides[0])
				left := risks - before
				risks = before
				expr(sides[1])
				risks += left
				return
			case "cond":
				all(e["cond"].([]E))
				return
			case "call":
				before := risks
				all(e["args"].([]E))
				c, ok := e["go"].(goCall)
				if !ok {
					if !sure {
						risks++ // one of our own functions
					}
					return
				}
				delete(e, "go")
				if c.at <= last {
					panic("function calls are in another order than in Go")
				}
				last, b.ran[c.at] = c.at, true
				if before > 0 {
					b.en.open = append(b.en.open, c.to)
				}
				// What it needed came before it, and so before all later calls.
				risks = before
				return
			case "record":
				for _, f := range e["record"].([]any) {
					expr(f.([]any)[1].(E))
				}
				return
			case "array":
				all(e["array"].([]E))
				return
			case "field", "is":
				expr(e["of"].(E))
				return
			case "index":
				expr(e["of"].(E))
				expr(e["index"].(E))
				if !sure {
					risks++
				}
				return
			case "len":
				expr(e["len"].(E))
				return
			case "unwrap":
				expr(e["unwrap"].(E))
				risks++
				return
			case "variant":
				expr(e["value"].(E))
				return
			case "let_in":
				expr(e["value"].(E))
				expr(e["in"].(E))
				return
			}
		}
		panic("an expression without a known order")
	}
	var run func(code []E)
	run = func(code []E) {
		for _, s := range code {
			// These went through here on their own.
			if s["line"] != nil {
				continue
			}
			for _, part := range []string{"if", "while", "index", "value", "return", "eval"} {
				if e, ok := s[part].(E); ok && part == "while" {
					fresh(func() { expr(e) })
				} else if ok {
					expr(e)
				}
			}
			if s["set_index"] != nil {
				risks++
			}
			for _, part := range []string{"then", "else", "body", "step"} {
				inside, _ := s[part].([]E)
				fresh(func() { run(inside) })
			}
		}
	}
	run(code)
}

// name finds what a call or a contract names: a function, a builtin or a type, with or without type arguments.
// `whole` still has what stands before the dot.
func name(f ast.Expr) (whole ast.Expr, id *ast.Ident) {
	switch g := f.(type) {
	case *ast.ParenExpr:
		return name(g.X)
	case *ast.IndexExpr:
		return name(g.X)
	case *ast.IndexListExpr:
		return name(g.X)
	case *ast.SelectorExpr:
		return g, g.Sel
	case *ast.Ident:
		return g, g
	}
	return f, nil
}

// lookAtName notes that the name of a called function was read, but not what stands before the dot.
func (b *body) lookAtName(f ast.Expr) {
	b.look(f)
	switch g := f.(type) {
	case *ast.ParenExpr:
		b.lookAtName(g.X)
	case *ast.IndexExpr:
		b.lookAtName(g.X)
	case *ast.IndexListExpr:
		b.lookAtName(g.X)
	case *ast.SelectorExpr:
		b.look(g.Sel)
	}
}

// source is the first line of a part of the code.
func (b *body) source(n ast.Node) string {
	var out strings.Builder
	printer.Fprint(&out, b.fset, n)
	line, _, _ := strings.Cut(out.String(), "\n")
	return line
}

// inOrder makes a literal whose values are written in another order than they are kept.
func (b *body) inOrder(paths [][]int, values []E, build func() E) E {
	if slices.IsSortedFunc(paths, slices.Compare) {
		return build()
	}
	var from func(i int) E
	from = func(i int) E {
		if i == len(values) {
			return build()
		}
		return b.share(values[i], func(v E) E {
			values[i] = v
			return from(i + 1)
		})
	}
	return from(0)
}
