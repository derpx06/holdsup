package main

import (
	"go/ast"
	"go/token"
	"go/types"
	"slices"
)

// Variables that hold plain data and never change, such as a list of rates. They are read from their declaration.

// table is such a variable: what it was declared with, and the package that this belongs to.
type table struct {
	from ast.Expr
	info *types.Info
}

// packageTable finds a package-level variable that nothing in the program changes.
func (b *body) packageTable(obj *types.Var) *table {
	if obj.Pkg() == nil || obj.Parent() != obj.Pkg().Scope() {
		return nil
	}
	q := b.pkgs[obj.Pkg().Path()]
	if q == nil || q.types != obj.Pkg() {
		return nil
	}
	t, known := b.tables[obj]
	if !known {
		t = q.table(obj)
		if t != nil && !b.onlyRead(q, obj) {
			t = nil
		}
		b.tables[obj] = t
	}
	if t != nil {
		b.trust(obj)
	}
	return t
}

func (q *pkg) table(obj *types.Var) *table {
	// The linker can replace a string: `-ldflags=-X`.
	if basic, ok := obj.Type().Underlying().(*types.Basic); ok && basic.Info()&types.IsString != 0 {
		return nil
	}
	for _, f := range q.files {
		for _, d := range f.Decls {
			if g, ok := d.(*ast.GenDecl); ok && g.Tok == token.VAR {
				for _, s := range g.Specs {
					s := s.(*ast.ValueSpec)
					for i, n := range s.Names {
						if q.info.Defs[n] == obj && len(s.Values) == len(s.Names) && isData(q.info, s.Values[i]) {
							return &table{s.Values[i], q.info}
						}
					}
				}
			}
		}
	}
	return nil
}

// isData says whether an expression is only made of constants and functions.
func isData(info *types.Info, e ast.Expr) bool {
	if info.Types[e].Value != nil {
		return true
	}
	switch e := e.(type) {
	case *ast.FuncLit:
		return true
	case *ast.Ident, *ast.SelectorExpr, *ast.IndexExpr:
		_, id := name(e)
		_, ok := info.Uses[id].(*types.Func)
		return ok
	case *ast.ParenExpr:
		return isData(info, e.X)
	case *ast.KeyValueExpr:
		// The key of a struct is a name, and the others are constants or data themselves.
		id, ok := e.Key.(*ast.Ident)
		v, _ := info.Uses[id].(*types.Var)
		return isData(info, e.Value) && (ok && v != nil && v.IsField() || isData(info, e.Key))
	case *ast.CompositeLit:
		return !slices.ContainsFunc(e.Elts, func(x ast.Expr) bool { return !isData(info, x) })
	}
	return false
}

func (p *project) onlyRead(q *pkg, obj *types.Var) bool {
	for _, other := range p.pkgs {
		for _, f := range other.files {
			if !readsOnly(f, other.info, func(id *ast.Ident) bool { return other.info.Uses[id] == obj }, holdsLists(obj.Type())) {
				return false
			}
		}
	}
	return !p.untyped(q, func(f *ast.File) bool {
		return !readsOnly(f, nil, func(id *ast.Ident) bool { return maybe(id, obj) }, holdsLists(obj.Type()))
	}) && !p.linked(obj)
}

// readsOnly says whether code only reads a variable where it stands, so that nothing gets hold of what is in it.
// Without types, `info` is nil, and then `lists` says whether the variable has slices or maps in it.
func readsOnly(root ast.Node, info *types.Info, is func(*ast.Ident) bool, lists bool) bool {
	fine := true
	var around []ast.Node
	ast.Inspect(root, func(n ast.Node) bool {
		if n == nil {
			around = around[:len(around)-1]
			return true
		}
		if id, ok := n.(*ast.Ident); ok && is(id) {
			fine = fine && isRead(id, around, info, lists)
		}
		around = append(around, n)
		return true
	})
	return fine
}

func isRead(e ast.Expr, around []ast.Node, info *types.Info, lists bool) bool {
	// A copy of a part is harmless, unless it has the same items.
	copied := func() bool {
		if info != nil {
			lists = holdsLists(info.TypeOf(e))
		}
		return !lists
	}
	for _, p := range slices.Backward(around) {
		switch p := p.(type) {
		case *ast.ParenExpr:
			e = p
			continue
		case *ast.SelectorExpr:
			if p.Sel != e {
				// A method could have a pointer to it.
				if info == nil || info.Selections[p] == nil {
					return false
				}
				if s := info.Selections[p]; s.Kind() != types.FieldVal {
					_, pointer := types.Unalias(s.Obj().(*types.Func).Signature().Recv().Type()).(*types.Pointer)
					return !pointer && copied()
				}
			}
			e = p
			continue
		case *ast.IndexExpr:
			if p.X == e {
				e = p
				continue
			}
		case *ast.CallExpr:
			if id, ok := ast.Unparen(p.Fun).(*ast.Ident); ok && id.Name == "len" && info != nil && info.Types[p.Fun].IsBuiltin() {
				return true
			}
		case *ast.RangeStmt:
			if p.X != e {
				return false
			}
			if info == nil || p.Value == nil {
				return !lists || p.Value == nil
			}
			return !holdsLists(info.TypeOf(p.Value)) || blank(p.Value)
		case *ast.AssignStmt:
			if slices.Contains(p.Lhs, e) {
				return false
			}
		case *ast.UnaryExpr:
			if p.Op == token.AND {
				return false
			}
		case *ast.SliceExpr:
			if p.X == e {
				return false
			}
		case *ast.IncDecStmt:
			return false
		}
		return copied()
	}
	return copied()
}

// holdsLists says whether two copies of a value can have the same items.
func holdsLists(t types.Type) bool {
	if t == nil {
		return true
	}
	switch u := t.Underlying().(type) {
	case *types.Basic, *types.Signature:
		return false
	case *types.Array:
		return holdsLists(u.Elem())
	case *types.Tuple: // `v, ok := m[k]`
		return holdsLists(u.At(0).Type())
	case *types.Struct:
		for f := range u.Fields() {
			if holdsLists(f.Type()) {
				return true
			}
		}
		return false
	}
	return true
}

// data translates what a table was declared with.
func (b *body) data(t *table, e ast.Expr, as *T) E {
	in := b.lowerer.body(t.info, b.en, e, nil)
	out := in.as(e, as)
	in.complete(e)
	return out
}

// mapTable finds a map that is only read. Any other is refused.
func (b *body) mapTable(e ast.Expr) (*table, *types.Map) {
	m, ok := under(b.info.TypeOf(e)).(*types.Map)
	if !ok {
		return nil, nil
	}
	whole, id := name(e)
	obj, _ := b.info.Uses[id].(*types.Var)
	if _, index := ast.Unparen(e).(*ast.IndexExpr); obj != nil && !index && !obj.IsField() {
		t := b.local[obj]
		if t == nil {
			t = b.packageTable(obj)
		}
		if t != nil {
			if lit, ok := ast.Unparen(t.from).(*ast.CompositeLit); ok && len(lit.Elts) <= arrayMost {
				b.look(whole)
				b.look(id)
				return &table{lit, t.info}, m
			}
		}
	}
	b.refuse(e, "maps are only supported if they are written out with up to %d constants, and never change", arrayMost)
	return nil, nil
}

func isMap(t types.Type) bool {
	_, ok := types.Unalias(t).Underlying().(*types.Map)
	return ok
}

// lookUp gives the value for a key, and whether there is one.
func (b *body) lookUp(e *ast.IndexExpr, t *table, m *types.Map) value {
	of := &T{k: kTuple, fields: []field{{"0", b.typ(m.Elem(), e)}, {"1", tBool}}}
	key := b.typ(m.Key(), e)
	found := func(v, ok E) E { return E{"record": []any{[]any{"0", v}, []any{"1", ok}}} }
	return value{t: of, e: b.share(b.as(e.Index, key), func(k E) E {
		out := found(b.zero(of.fields[0].t), no)
		for _, x := range t.from.(*ast.CompositeLit).Elts {
			kv := x.(*ast.KeyValueExpr)
			is := b.equal(value{e: k, t: key}, value{e: b.data(t, kv.Key, key), t: key}, e)
			out = cond(is, found(b.data(t, kv.Value, of.fields[0].t), yes), out)
		}
		return out
	})}
}
