package main

import (
	"encoding/json"
	"go/ast"
	"go/token"
	"go/types"
	"go/version"
	"maps"
	"slices"
	"strconv"
)

// Functions as values: in a variable that changes, in a list or a struct, or given to another function. A value says which function it is,
// out of all that the code of one contract uses as a value, and has the variables that a function literal took with it. A call then goes
// through all of them. They are only known when all code of a contract is translated, so this starts anew for each contract.

type funcs struct {
	t    *T
	en   *entry // calls one of them
	of   []variant
	used bool
}

type variant struct {
	en    *entry
	takes int // how many of its parameters are variables around it
	vir   any // the type of these
}

// MarshalJSON is only called when all of them are known.
func (f *funcs) MarshalJSON() ([]byte, error) {
	out := [][2]any{{"nil", "unit"}}
	for _, v := range f.of {
		out = append(out, [2]any{v.en.name, v.vir})
	}
	return json.Marshal(out)
}

func (lw *lowerer) funcsOf(t *T) *funcs {
	key := lw.key(t)
	f := lw.funcs[key]
	if f == nil {
		f = &funcs{t: t, en: &entry{name: lw.fresh("call"), notes: map[string]bool{}, params: []param{{"f", t}}, result: t.of}}
		lw.funcs[key] = f
		for i, p := range t.fields {
			f.en.params = append(f.en.params, param{"p" + strconv.Itoa(i), p.t})
		}
	}
	return f
}

// callFuncs writes the functions that call one of several.
func (lw *lowerer) callFuncs(file string, line int) {
	for _, key := range slices.Sorted(maps.Keys(lw.funcs)) {
		f := lw.funcs[key]
		if !f.used {
			continue
		}
		code := []E{}
		for _, v := range f.of {
			args := []E{}
			for i, p := range v.en.params {
				if i < v.takes {
					args = append(args, E{"field": p.name, "of": E{"as": v.en.name, "of": variable("f")}})
				} else {
					args = append(args, variable(f.en.params[1+i-v.takes].name))
				}
			}
			code = append(code, when(E{"is": v.en.name, "of": variable("f")}, E{"return": E{"call": v.en.name, "args": args}}))
		}
		code = append(code, E{"fail": "throw", "msg": "a call of a function that is nil"})
		inLine(line, code)
		lw.emit(f.en, file, line, code)
	}
}

// funcType is the type of functions with a signature.
func (b *body) funcType(sig *types.Signature, at ast.Node, depth int) *T {
	b.en.hasFuncs = true
	t := &T{k: kFunc, of: b.conv(sig.Results(), at, depth+1)}
	if sig.Variadic() {
		t.n = 1
	}
	for i := range sig.Params().Len() {
		t.fields = append(t.fields, field{strconv.Itoa(i), b.conv(sig.Params().At(i).Type(), at, depth+1)})
	}
	return t
}

// function as a value. The first `takes` of its parameters have the values that `around` gives.
func (b *body) funcValue(t *T, en *entry, around []E) value {
	f := b.funcsOf(t)
	with, vir := E{"unit": true}, any("unit")
	if len(around) > 0 {
		fields, ts := []any{}, []any{}
		for i, e := range around {
			fields, ts = append(fields, []any{en.params[i].name, e}), append(ts, []any{en.params[i].name, b.vir(en.params[i].t)})
		}
		with, vir = E{"record": fields}, E{"record": ts}
	}
	if !slices.ContainsFunc(f.of, func(v variant) bool { return v.en == en }) {
		f.of = append(f.of, variant{en, len(around), vir})
		f.en.calls = append(f.en.calls, en)
	}
	return value{e: E{"variant": en.name, "value": with, "type": b.vir(t)}, t: t}
}

// literal is a function literal as a value. It can be called at any time, so what it takes with it has to stay as it is.
func (b *body) literal(lit *ast.FuncLit, k *kept) value {
	var around []E
	for _, obj := range k.takes {
		b.staysFor(lit, obj)
		if b.vars[obj].t.has(kFunc) {
			b.refuse(lit, "a function literal that is used as a value can't call `%s`, another one, yet", obj.Name())
		}
		around = append(around, variable(b.vars[obj].name))
	}
	return b.funcValue(b.typeOf(lit), k.en, around)
}

// staysFor refuses a variable that a function literal reads, if it ever changes.
func (b *body) staysFor(lit *ast.FuncLit, obj types.Object) {
	if builder(obj) {
		b.refuse(lit, "a function literal that is used as a value can't read `%s`. Give it the text, in a variable of its own", obj.Name())
	}
	if slices.Contains(b.results, obj) {
		b.refuse(lit, "`%s` is a result of this function, and each `return` with a value changes it. Give this function literal a copy, in a variable of its own", obj.Name())
	}
	b.changes(b.root, func(o types.Object, at ast.Node, whole bool) {
		if o != obj {
			return
		}
		s, assign := at.(*ast.AssignStmt)
		r, loop := at.(*ast.RangeStmt)
		if whole && at.Pos() <= obj.Pos() && obj.Pos() < at.End() && (assign && s.Tok == token.DEFINE || loop && r.Tok == token.DEFINE) {
			if loop && b.oldLoops(at.Pos()) {
				b.refuse(lit, "before Go 1.22, all rounds of a loop share one `%s`, and this function literal could be called in a later one. Write `%[1]s := %[1]s` in the loop before it, or raise the version in go.mod", obj.Name())
			}
			return
		}
		b.refuse(lit, "`%s` changes in this function, and this function literal could be called before or after that. Give it a copy that stays, in a variable of its own", obj.Name())
	})
}

// oldLoops says whether the file with this place has the loops from before Go 1.22. A `//go:build go1.21` in it counts more than go.mod.
func (b *body) oldLoops(at token.Pos) bool {
	for f, v := range b.info.raw.FileVersions {
		if f.FileStart <= at && at < f.FileEnd {
			return version.Compare(v, "go1.22") < 0
		}
	}
	return true
}

// named is a function that has a name, as a value.
func (b *body) named(e ast.Expr) value {
	_, id := name(e)
	fn, ok := b.info.Uses[id].(*types.Func)
	if !ok || fn.Signature().Recv() != nil {
		b.refuse(e, "a method used as a value is not supported yet. Write a function literal that calls it")
	}
	if l := b.listed[fn.Pkg().Path()]; l != nil && l.Standard && !inGo[fn.Pkg().Path()] {
		b.refuse(e, "`%s` used as a value is not supported yet. Write a function literal that calls it", fn.FullName())
	}
	en := b.function(fn, b.typeArgs(e, e), e)
	if en.failed != nil {
		panic(*en.failed)
	}
	b.lookAtName(e)
	return b.funcValue(b.typeOf(e), en, nil)
}

// callValue calls what a value says.
func (b *body) callValue(e *ast.CallExpr) value {
	f := b.expr(e.Fun)
	if f.t.k != kFunc {
		b.refuse(e, "only a function can be called here")
	}
	set := b.funcsOf(f.t)
	set.used = true
	return b.invoke(e, set.en, []E{f.e}, f.t.n == 1)
}
