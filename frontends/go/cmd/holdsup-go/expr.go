package main

import (
	"fmt"
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"math"
	"slices"
	"strconv"
	"strings"
)

// position translates an index or a size, as an `int`.
func (b *body) position(e ast.Expr) E {
	v := b.expr(e)
	if v.t.k != kInt {
		b.refuse(e, "this must be an integer")
	}
	return v.int()
}

func (b *body) index(e *ast.IndexExpr) value {
	if !b.info.About(e.X).IsValue() {
		return b.named(e)
	}
	if t, m := b.mapTable(e.X); t != nil {
		return b.path(b.lookUp(e, t, m), []int{0})
	}
	of := b.expr(e.X)
	switch of.t.k {
	case kSlice, kArray:
	case kText:
		return asInt(E{"index": b.position(e.Index), "of": of.e}, tByte)
	default:
		b.wantTexts(e)
	}
	i := b.position(e.Index)
	out := E{"index": i, "of": of.e}
	if b.fits(e, of.t) {
		out["sure"] = true
	}
	return value{e: out, t: of.t.of}
}

// fits says whether Go has already checked an index.
func (b *body) fits(e *ast.IndexExpr, of *T) bool {
	return of.k == kArray && b.info.About(e.Index).Value != nil && !b.info.generic(e.X)
}

func (b *body) slice(e *ast.SliceExpr) value {
	of := b.expr(e.X)
	if of.t.k == kString {
		b.wantTexts(e)
	}
	if of.t.k != kSlice && of.t.k != kText || e.Slice3 {
		b.refuse(e, "only a plain slice of a slice, like `xs[1:]`, is supported here")
	}
	return value{e: b.share(of.e, func(xs E) E {
		lo, hi := integer(0), E{"len": xs}
		if e.Low != nil {
			lo = b.position(e.Low)
		}
		if e.High != nil {
			hi = b.position(e.High)
		}
		if of.t.k == kText {
			return b.text(e, "part", "", xs, lo, hi)
		}
		return E{"call": b.helper("slice", of.t, e), "args": []E{xs, lo, hi}}
	}), t: of.t}
}

func (b *body) selector(e *ast.SelectorExpr) value {
	s := b.info.Selections[e]
	if s == nil {
		if v, ok := b.info.Uses[e.Sel].(*types.Var); ok {
			b.look(e.Sel)
			return b.packageVar(e, v)
		}
		if _, ok := b.info.Uses[e.Sel].(*types.Func); ok {
			return b.named(e)
		}
		b.refuse(e, "`%s` is not supported here", types.ExprString(e))
	}
	if s.Kind() != types.FieldVal {
		return b.named(e)
	}
	return b.path(b.expr(e.X), s.Index())
}

// path follows field numbers, through embedded structs.
func (b *body) path(v value, index []int) value {
	for _, i := range index {
		f := v.t.fields[i]
		v = value{e: E{"field": f.name, "of": v.e}, t: f.t}
	}
	return v
}

func (b *body) composite(e *ast.CompositeLit) value {
	t := b.typeOf(e)
	// Where each value goes: its index, or field numbers through embedded structs.
	var paths [][]int
	var values []E
	if t.k == kStruct {
		for i, x := range e.Elts {
			path, of := []int{i}, t
			if kv, ok := x.(*ast.KeyValueExpr); ok {
				b.look(kv)
				key := kv.Key.(*ast.Ident)
				_, path, _ = types.LookupFieldOrMethod(b.info.TypeOf(e), false, b.info.Uses[key].Pkg(), key.Name)
				x = kv.Value
			}
			for _, i := range path {
				of = of.fields[i].t
			}
			paths, values = append(paths, path), append(values, b.as(x, of))
		}
		return value{e: b.inOrder(paths, values, func() E { return b.record(t, paths, values) }), t: t}
	}
	if t.k != kSlice && t.k != kArray {
		b.refuse(e, "this literal is not supported yet")
	}
	at, n := 0, t.n
	for _, x := range e.Elts {
		if kv, ok := x.(*ast.KeyValueExpr); ok {
			b.look(kv)
			b.settle(kv.Key)
			n, ok := constant.Int64Val(constant.ToInt(b.info.About(kv.Key).Value))
			if !ok || n >= arrayMost {
				b.refuse(kv, "a literal with more than %d items is not supported yet", arrayMost)
			}
			at, x = int(n), kv.Value
		}
		if t.k == kSlice && at >= capacity {
			b.refuse(x, "a slice of more than %d items is not supported yet", capacity)
		}
		paths, values = append(paths, []int{at}), append(values, b.as(x, t.of))
		at++
		n = max(n, at)
	}
	return value{e: b.inOrder(paths, values, func() E {
		items := make([]E, n)
		for i := range items {
			items[i] = b.zero(t.of)
		}
		for i, v := range values {
			items[paths[i][0]] = v
		}
		return b.array(t, items...)
	}), t: t}
}

// record makes a struct from the values of some fields. The others are zero.
func (b *body) record(t *T, paths [][]int, values []E) E {
	fields := []any{}
	for i, f := range t.fields {
		var v E
		var inner [][]int
		var parts []E
		for k, path := range paths {
			if path[0] == i && len(path) == 1 {
				v = values[k]
			} else if path[0] == i {
				inner, parts = append(inner, path[1:]), append(parts, values[k])
			}
		}
		if inner != nil {
			v = b.record(f.t, inner, parts)
		} else if v == nil {
			v = b.zero(f.t)
		}
		fields = append(fields, []any{f.name, v})
	}
	return E{"record": fields}
}

// callee is the function, builtin or type that a call names, if it names one.
func callee(uses map[*ast.Ident]types.Object, e *ast.CallExpr) types.Object {
	_, id := name(e.Fun)
	return uses[id]
}

// builtinName is empty for anything but one of Go's own functions, such as `len`.
func (b *body) builtinName(e *ast.CallExpr) string {
	if id, ok := ast.Unparen(e.Fun).(*ast.Ident); ok && b.info.About(e.Fun).IsBuiltin() {
		return id.Name
	}
	return ""
}

func (b *body) call(e *ast.CallExpr) value {
	fun := b.info.About(e.Fun)
	if fun.IsType() {
		return b.convert(e)
	}
	obj := callee(b.info.Uses, e)
	b.lookAtName(e.Fun)
	several := func() {
		if len(e.Args) == 1 {
			if _, many := b.info.TypeOf(e.Args[0]).(*types.Tuple); many {
				b.refuse(e, "passing several results on to `%s` is not supported yet. Give them names first", types.ExprString(e.Fun))
			}
		}
	}
	if fun.IsBuiltin() {
		several()
		return b.builtin(e, b.builtinName(e))
	}
	k := b.kept[obj]
	if lit, ok := ast.Unparen(e.Fun).(*ast.FuncLit); ok {
		k = b.keep(lit, "func")
	}
	if k != nil {
		var args []E
		for _, obj := range k.takes {
			args = append(args, variable(b.vars[obj].name))
		}
		return b.invoke(e, k.en, args, k.variadic)
	}
	fn, ok := obj.(*types.Func)
	if !ok {
		return b.callValue(e)
	}
	if fn.Pkg() != nil && b.listed[fn.Pkg().Path()] != nil && b.listed[fn.Pkg().Path()].Standard && (!inGo[fn.Pkg().Path()] || ofUTF8[fn.FullName()]) {
		several()
		return b.library(e, fn)
	}
	if b.isClone(e) {
		// Go's own code asks if it is `nil`, which only matters to somebody else who asks.
		return value{e: b.as(e.Args[0], b.typeOf(e)), t: b.typeOf(e)}
	}
	args := []E{}
	targs := b.typeArgs(e.Fun, e)
	whole, _ := name(e.Fun)
	if sel, ok := whole.(*ast.SelectorExpr); ok {
		if s := b.info.Selections[sel]; s != nil {
			switch recv := fn.Signature().Recv().Type(); {
			case types.IsInterface(recv):
				b.refuse(e, "calling a method through an interface is not supported yet")
			default:
				if _, pointer := types.Unalias(recv).(*types.Pointer); pointer {
					b.refuse(e, "`%s` has a pointer receiver, which is not supported yet", fn.Name())
				}
			}
			on := func() value { return b.expr(sel.X) }
			if s.Kind() == types.MethodExpr {
				// `Account.Left(a, 5)` is a.Left(5).
				if _, many := b.info.TypeOf(e.Args[0]).(*types.Tuple); many {
					b.refuse(e, "passing several results on to another function is not supported yet")
				}
				first := e.Args[0]
				t := b.typ(s.Recv(), sel)
				on = func() value { return value{e: b.as(first, t), t: t} }
				rest := *e
				rest.Args = e.Args[1:]
				e = &rest
			}
			index := s.Index()
			args = append(args, b.path(on(), index[:len(index)-1]).e)
			targs = append(b.receiverArgs(fn, e), targs...)
		}
	}
	if recv := fn.Signature().Recv(); recv != nil && len(args) == 0 {
		b.refuse(e, "this way to call a method is not supported yet")
	}
	en := b.function(fn, targs, e)
	if en.failed != nil && inGo[fn.Pkg().Path()] && !en.wantsTexts {
		b.refuse(e, "`%s` is not supported", fn.FullName())
	}
	if en.failed != nil {
		panic(*en.failed)
	}
	return b.invoke(e, en, args, fn.Signature().Variadic())
}

// invoke calls a function that is already translated. `args` are those that don't stand in the parentheses.
func (b *body) invoke(e *ast.CallExpr, en *entry, args []E, variadic bool) value {
	b.en.calls = append(b.en.calls, en)
	b.called[e.End()] = true
	params := en.params[len(args):]
	call := func(more []E) E {
		return E{"call": en.name, "args": append(append([]E{}, args...), more...), "go": goCall{en, e.End()}}
	}
	if len(e.Args) == 1 {
		if _, many := b.info.TypeOf(e.Args[0]).(*types.Tuple); many {
			if len(args) == 1 { // The receiver comes first. More of them are only variables.
				return value{e: b.share(args[0], func(on E) E {
					args = []E{on}
					return b.spread(e, params, variadic, call)
				}), t: en.result}
			}
			return value{e: b.spread(e, params, variadic, call), t: en.result}
		}
	}
	return value{e: call(b.arguments(e, params, variadic)), t: en.result}
}

// kept is a function literal. It becomes a function of its own, which also takes the variables around it that it reads.
type kept struct {
	lit      *ast.FuncLit
	en       *entry
	takes    []types.Object
	variadic bool
}

func (b *body) keep(lit *ast.FuncLit, called string) *kept {
	k := &kept{lit: lit, en: &entry{name: b.en.name + "$" + b.fresh(called), notes: map[string]bool{}}}
	in := b.lowerer.body(b.info.raw, k.en, lit, b.info.targs)
	var take func(obj types.Object)
	take = func(obj types.Object) {
		if other := b.kept[obj]; other != nil {
			in.kept[obj] = other
			for _, o := range other.takes {
				take(o)
			}
		}
		if v, ok := b.vars[obj]; ok && !in.outer[obj] {
			// It can have changed when the function is called, so each call passes on what it is then.
			p := param{b.fresh(obj.Name()), v.t}
			k.takes, k.en.params = append(k.takes, obj), append(k.en.params, p)
			in.vars[obj], in.outer[obj] = local{p.name, p.t, false}, true
		}
	}
	ast.Inspect(lit.Body, func(n ast.Node) bool {
		if id, ok := n.(*ast.Ident); ok {
			take(b.info.Uses[id])
		}
		return true
	})
	sig := b.info.raw.TypeOf(lit).(*types.Signature)
	k.variadic = sig.Variadic()
	for v := range sig.Params().Variables() {
		p := param{b.fresh(v.Name()), in.typ(v.Type(), lit)}
		k.en.params = append(k.en.params, p)
		in.vars[v] = local{p.name, p.t, false}
	}
	k.en.result = in.typ(sig.Results(), lit)
	for _, obj := range k.takes {
		if k.en.result.has(kFunc) {
			b.staysFor(lit, obj)
		}
		if b.changed[obj] && k.en.result.has(kSlice) {
			b.refuse(lit, "`%s` is changed in this function, and this function literal could give it a second name, which is not supported yet", obj.Name())
		}
	}
	file, line := b.place(lit.Pos())
	b.emit(k.en, file, line, in.inside(sig, lit.Body))
	b.settle(lit)
	return k
}

// assignedAgain says whether a variable gets another value after its declaration.
func (b *body) assignedAgain(obj types.Object) (found bool) {
	is := func(e ast.Expr) {
		id, ok := ast.Unparen(e).(*ast.Ident)
		found = found || ok && b.info.Uses[id] == obj
	}
	ast.Inspect(b.root, func(n ast.Node) bool {
		switch n := n.(type) {
		case *ast.AssignStmt:
			for _, l := range n.Lhs {
				is(l)
			}
		case *ast.RangeStmt:
			is(n.Key)
			is(n.Value)
		}
		return true
	})
	return found
}

// receiverArgs are the type arguments that a method has from the type it belongs to. They come before its own.
func (b *body) receiverArgs(fn *types.Func, at ast.Node) []types.Type {
	if named, ok := types.Unalias(fn.Signature().Recv().Type()).(*types.Named); ok {
		return b.closed(slices.Collect(named.TypeArgs().Types()), at)
	}
	return nil
}

// spread translates the arguments of `f(g())`, where g gives several results.
func (b *body) spread(e *ast.CallExpr, params []param, variadic bool, call func([]E) E) E {
	all := b.expr(e.Args[0])
	return b.share(all.e, func(x E) E {
		var out, rest []E
		for i, f := range all.t.fields {
			t := params[min(i, len(params)-1)].t
			if variadic && i >= len(params)-1 {
				t = t.of
				rest = append(rest, E{"field": f.name, "of": x})
			} else {
				out = append(out, E{"field": f.name, "of": x})
			}
			if !same(t, f.t) {
				b.refuse(e, "turning this value into an `error` or another interface is not supported yet")
			}
		}
		if variadic {
			out = append(out, b.array(params[len(params)-1].t, rest...))
		}
		return call(out)
	})
}

func (b *body) arguments(e *ast.CallExpr, params []param, variadic bool) []E {
	var out, rest []E
	for i, a := range e.Args {
		if variadic && !e.Ellipsis.IsValid() && i >= len(params)-1 {
			rest = append(rest, b.as(a, params[len(params)-1].t.of))
		} else {
			out = append(out, b.as(a, params[i].t))
		}
	}
	if variadic && !e.Ellipsis.IsValid() {
		if len(rest) > capacity {
			b.refuse(e, "more than %d arguments are not supported yet", capacity)
		}
		out = append(out, b.array(params[len(params)-1].t, rest...))
	}
	return out
}

// typeArgs are the type arguments of a generic function or method, written down or worked out by Go.
func (b *body) typeArgs(fun ast.Expr, at ast.Node) []types.Type {
	_, id := name(fun)
	return b.closed(slices.Collect(b.info.Instances[id].TypeArgs.Types()), at)
}

// closed replaces the type parameters of the function around us by what they stand for, wherever they are in a type argument.
func (b *body) closed(ts []types.Type, at ast.Node) []types.Type {
	var close func(t types.Type) types.Type
	close = func(t types.Type) types.Type {
		switch t := types.Unalias(b.info.real(t)).(type) {
		case *types.Basic:
			return t
		case *types.Slice:
			return types.NewSlice(close(t.Elem()))
		case *types.Array:
			return types.NewArray(close(t.Elem()), t.Len())
		case *types.Struct:
			fields, tags := make([]*types.Var, t.NumFields()), make([]string, t.NumFields())
			for i := range fields {
				f := t.Field(i)
				fields[i], tags[i] = types.NewField(f.Pos(), f.Pkg(), f.Name(), close(f.Type()), f.Embedded()), t.Tag(i)
			}
			return types.NewStruct(fields, tags)
		case *types.Named:
			// Inside a generic function, each instance has its own type of this name.
			if o := t.Obj(); len(b.info.targs) > 0 && o.Pkg() != nil && o.Parent() != o.Pkg().Scope() {
				b.refuse(at, "a type declared inside a generic function can't be a type argument yet")
			}
			if t.TypeArgs().Len() == 0 {
				return t
			}
			out, err := types.Instantiate(nil, t.Origin(), b.closed(slices.Collect(t.TypeArgs().Types()), at), false)
			if err == nil {
				return out
			}
		}
		b.refuse(at, "this type argument is not supported yet")
		return nil
	}
	out := make([]types.Type, len(ts))
	for i, t := range ts {
		out[i] = close(t)
	}
	return out
}

func (b *body) builtin(e *ast.CallExpr, name string) value {
	switch name {
	case "len":
		if t, _ := b.mapTable(e.Args[0]); t != nil {
			for _, x := range t.from.(*ast.CompositeLit).Elts {
				// Go lets other keys stand there twice, and counts them once.
				if t.info.Types[x.(*ast.KeyValueExpr).Key].Value == nil {
					b.refuse(e, "`len` of a map is only supported if its keys are constants")
				}
			}
			n := len(t.from.(*ast.CompositeLit).Elts)
			return value{e: bv(int64(n), tGoInt), t: b.typeOf(e), n: integer(n)}
		}
		b.sized(e.Args[0])
		xs := b.expr(e.Args[0])
		if xs.t.k == kString {
			return value{e: E{"call": "len$string", "args": []E{xs.e}}, t: b.typeOf(e)}
		}
		n := E{"len": xs.e}
		return value{e: cast(op("f64.to_int32", op("int.to_f64", n)), tGoInt), t: b.typeOf(e), n: n}
	case "min", "max":
		out := b.expr(e.Args[0])
		for _, a := range e.Args[1:] {
			v := b.expr(a)
			if out.t.k == kFloat {
				out = value{e: op("f64.js_"+name, out.e, v.e), t: out.t}
				continue
			}
			out = value{t: out.t, e: b.share(out.e, func(x E) E {
				return b.share(v.e, func(y E) E {
					l, r := value{e: x, t: out.t}, value{e: y, t: out.t}
					if name == "min" {
						l, r = r, l
					}
					return cond(b.less(token.LSS, l, r, e), y, x)
				})
			})}
		}
		return out
	case "make":
		t := b.typeOf(e)
		if t.k != kSlice {
			b.refuse(e, "maps and channels are not supported yet")
		}
		n := b.position(e.Args[1])
		if len(e.Args) == 2 {
			return value{e: b.share(n, func(n E) E { return E{"call": b.helper("make", t, e), "args": []E{n, n}} }), t: t}
		}
		return value{e: E{"call": b.helper("make", t, e), "args": []E{n, b.position(e.Args[2])}}, t: t}
	case "append":
		// Appending to `xs` in place is a statement. Here the first argument must be new, or two slices could share items.
		if !b.isFresh(e.Args[0]) && !b.takesOver(e) {
			if obj := b.base(e.Args[0]); obj != nil && b.vars[obj].owned {
				b.refuse(e, "this `append` can write into `%s`, and something else could still read that. Write it as `%s = append(...)`, in a statement of its own", obj.Name(), obj.Name())
			}
			b.refuse(e, "`append` is only supported as `xs = append(xs, ...)`, for a slice that this function made itself")
		}
		t := b.typeOf(e)
		return value{e: b.appended(b.as(e.Args[0], t), e, t), t: t}
	case "cap":
		b.refuse(e, "`cap` is not supported, because Go doesn't say how much room it leaves in a slice")
	case "new":
		b.refuse(e, "pointers are not supported yet")
	}
	b.refuse(e, "`%s` is not supported here", name)
	return value{}
}

// appended is `start` with the other arguments of an `append` call behind it.
func (b *body) appended(start E, e *ast.CallExpr, t *T) E {
	if len(e.Args) == 1 {
		return start
	}
	var more E
	if from, ok := under(b.info.TypeOf(e.Args[1])).(*types.Basic); ok && e.Ellipsis.IsValid() && from.Info()&types.IsString != 0 {
		v := b.expr(e.Args[1])
		b.wantTexts(e)
		more = b.text(e, "bytes", "", v.e)
	} else if e.Ellipsis.IsValid() {
		more = b.as(e.Args[1], t)
	} else {
		var items []E
		for _, a := range e.Args[1:] {
			items = append(items, b.as(a, t.of))
		}
		more = b.array(t, items...)
	}
	return E{"call": b.helper("append", t, e), "args": []E{start, more}}
}

// isFresh says whether an expression makes a new slice, or none at all.
func (b *body) isFresh(e ast.Expr) bool {
	e = ast.Unparen(e)
	if b.isNil(e) {
		return true
	}
	switch e := e.(type) {
	case *ast.CompositeLit:
		return true
	case *ast.CallExpr:
		fun := b.info.About(e.Fun)
		if fun.IsType() {
			from, ok := under(b.info.TypeOf(e.Args[0])).(*types.Basic)
			return ok && from.Info()&types.IsString != 0 || b.isFresh(e.Args[0])
		}
		switch b.builtinName(e) {
		case "make":
			return true
		case "append":
			return b.isFresh(e.Args[0])
		}
		return b.givesNew(e) || b.isClone(e)
	}
	return false
}

// givesNew says whether the only slice in the result of a call is one that the called function made itself.
func (b *body) givesNew(e *ast.CallExpr) bool {
	fun := callee(b.info.Uses, e)
	if k := b.kept[fun]; k != nil {
		return k.en.own
	}
	fn, ok := fun.(*types.Func)
	own := false
	return ok && catch(e, func() {
		targs := b.typeArgs(e.Fun, e)
		if fn.Signature().Recv() != nil {
			targs = append(b.receiverArgs(fn, e), targs...)
		}
		own = b.function(fn, targs, e).own
	}) == nil && own
}

// holdsOn says whether the result of a call can share items with the arguments.
func (b *body) holdsOn(e *ast.CallExpr) bool {
	t := b.typeOf(e)
	inside := func(t *T) bool { return t.k == kSlice && t.of.has(kSlice) }
	return t.has(kSlice) && (!b.givesNew(e) || inside(t) || slices.ContainsFunc(t.fields, func(f field) bool { return inside(f.t) }))
}

func (b *body) isClone(e *ast.CallExpr) bool { return b.calledName(e) == "slices.Clone" }

func (b *body) convert(e *ast.CallExpr) value {
	t := b.typeOf(e)
	if b.isNil(e.Args[0]) {
		return value{e: b.as(e.Args[0], t), t: t}
	}
	v := b.expr(e.Args[0])
	// Only a type parameter makes this a new value: anything else would have made it a constant.
	if v.literal && t.k == kInt {
		return value{e: b.constant(b.info.About(e.Args[0]).Value, t, e).e, t: t}
	}
	switch {
	case same(v.t, t):
		return v
	case v.t.k == kString || t.k == kString:
		b.wantTexts(e)
	case t.k == kText && v.t.k == kInt:
		return asText(b.character(e.Args[0], v))
	case t.k == kText && same(v.t.of, tByte):
		return asText(b.text(e, "ofBytes", "", v.e))
	case t.k == kText && same(v.t.of, tRune):
		return asText(b.text(e, "ofRunes", "", v.e))
	case v.t.k == kText && same(t.of, tByte):
		return value{e: b.text(e, "bytes", "", v.e), t: t}
	case v.t.k == kText && same(t.of, tRune):
		return value{e: b.text(e, "runes", "", v.e), t: t}
	case v.t.k == kInt && t.k == kInt:
		return value{e: cast(v.e, t), t: t}
	case v.t.k == kInt && t.k == kFloat:
		if v.n != nil {
			return value{e: op("int.to_f64", v.n), t: t}
		}
		return value{e: op("bv.to_f64", v.e), t: t}
	case v.t.k == kFloat && t.k == kInt:
		return value{e: b.truncate(v.e, t), t: t}
	}
	b.refuse(e, "the conversion `%s`, from `%s`, is not supported", types.ExprString(e), b.info.TypeOf(e.Args[0]))
	return value{}
}

// truncate drops the fraction. Go leaves open what happens when the result doesn't fit.
func (b *body) truncate(x E, t *T) E {
	lo, hi := 0.0, math.Ldexp(1, t.bits)
	if t.signed {
		lo, hi = -math.Ldexp(1, t.bits-1), math.Ldexp(1, t.bits-1)
	}
	return b.share(op("f64.trunc", x), func(x E) E {
		// VIR only has operators for 32 bits.
		short := func(signed bool, e E) E {
			if signed {
				return cast(op("f64.to_int32", e), t)
			}
			return cast(op("f64.to_uint32", e), t)
		}
		fits := func(lo, hi float64) E { return and(op("f64.le", num(lo), x), op("f64.lt", x, num(hi))) }
		out := short(t.signed, x)
		if t.bits == 64 {
			upper := short(t.signed, op("f64.floor", op("f64.div", x, num(1<<32))))
			whole := op("bv.add", op("bv.shl", upper, bv(32, &T{k: kInt, bits: 64})), short(false, x))
			if t.signed {
				out = cond(fits(-1<<31, 1<<31), out, whole)
			} else {
				out = cond(fits(0, 1<<32), out, whole)
			}
		}
		return cond(fits(lo, hi), out, E{"gap": "this number doesn't fit the integer type, and then Go gives different results on different machines", "type": b.vir(t)})
	})
}

// library translates the few functions of the standard library whose results are known exactly.
func (b *body) library(e *ast.CallExpr, fn *types.Func) value {
	name := fn.FullName()
	if name == "errors.New" || name == "fmt.Errorf" {
		out := b.err("error")
		for _, x := range slices.Backward(b.printed(e)) {
			out = E{"let_in": b.fresh("text"), "value": x, "in": out}
		}
		return value{e: out, t: tError}
	}
	if v, ok := b.textLibrary(e, name); ok {
		return v
	}
	if fn.Pkg().Path() == "unicode" {
		return b.unicode(e, fn.Name())
	}
	short, isMath := strings.CutPrefix(name, "math.")
	if !isMath && fn.Pkg().Path() != "math/bits" {
		b.refuse(e, "`%s` is not supported", name)
	}
	var args []value
	for _, a := range e.Args {
		args = append(args, b.expr(a))
	}
	if !isMath {
		return b.mathBits(e, fn.Name(), args)
	}
	float := func(e E) value { return value{e: e, t: tFloat} }
	inf := math.Inf(1)
	switch short {
	case "Abs", "Floor", "Ceil", "Trunc", "Sqrt":
		return float(op("f64."+strings.ToLower(short), args[0].e))
	case "Round":
		// Halves go away from zero. `x - trunc(x)` is exact, and adding to `trunc(x)` keeps a `-0`.
		return float(b.share(args[0].e, func(x E) E {
			return b.share(op("f64.trunc", x), func(whole E) E {
				up := op("f64.add", whole, cond(op("f64.lt", x, num(0)), num(-1), num(1)))
				return cond(op("f64.le", num(0.5), op("f64.abs", op("f64.sub", x, whole))), up, whole)
			})
		}))
	case "Max", "Min":
		// Unlike the builtins, an infinity on the winning side beats NaN.
		name := "f64.js_" + strings.ToLower(short)
		if short == "Min" {
			inf = -inf
		}
		return float(b.share(args[0].e, func(x E) E {
			return b.share(args[1].e, func(y E) E {
				return cond(or(op("f64.eq", x, num(inf)), op("f64.eq", y, num(inf))), num(inf), op(name, x, y))
			})
		}))
	case "IsNaN":
		return value{e: op("f64.is_nan", args[0].e), t: tBool}
	case "IsInf":
		return value{e: b.share(args[0].e, func(x E) E {
			return b.share(args[1].e, func(sign E) E {
				zero := bv(0, tGoInt)
				return or(and(op("bv.le", zero, sign), op("f64.eq", x, num(inf))), and(op("bv.le", sign, zero), op("f64.eq", x, num(-inf))))
			})
		}), t: tBool}
	case "Inf":
		return float(cond(op("bv.le", bv(0, tGoInt), args[0].e), num(inf), num(-inf)))
	case "NaN":
		return float(num(math.NaN()))
	}
	b.refuse(e, "`%s` is not supported, because its exact result can differ between machines or is not modelled yet", name)
	return value{}
}

// printed gives the arguments of a function that only builds text from them. They must be of types that Go prints by
// itself, because any other code would have to be read too.
func (b *body) printed(e *ast.CallExpr) []E {
	var out []E
	if e.Ellipsis.IsValid() {
		b.refuse(e, "passing on a list of arguments is not supported here")
	}
	for _, a := range e.Args {
		if b.isNil(a) || b.info.About(a).Value != nil && b.methodless(a) {
			b.settle(a)
			continue
		}
		v := b.expr(a)
		plain := v.t.k == kBool || v.t.k == kInt || v.t.k == kFloat || v.t.k == kString || v.t.k == kText
		if v.t.k != kError && !(plain && b.methodless(a)) {
			b.refuse(a, "printing a value of this type is not supported")
		}
		out = append(out, v.e)
	}
	return out
}

// helper gives the name of a VIR function for one slice type. These loops always end. There is one for each line, so that a failure has a place.
func (lw *lowerer) helper(what string, t *T, at ast.Node) string {
	file, line := lw.place(at.Pos())
	key := fmt.Sprint(what, lw.key(t), file, line)
	if name, ok := lw.helpers[key]; ok {
		return name
	}
	name := what + "$" + strconv.Itoa(len(lw.helpers))
	lw.helpers[key] = name
	v := variable
	step := func(i string) []E { return []E{{"set": i, "value": op("int.add", v(i), integer(1))}} }
	var params []any
	var code []E
	xs := []any{"xs", lw.vir(t)}
	list := func(from E) E { return E{"let": "out", "type": lw.vir(t), "value": from} }
	count := func(from E) E { return E{"let": "i", "type": "int", "value": from} }
	done := E{"return": v("out")}
	switch what {
	case "slice":
		params = []any{xs, []any{"lo", "int"}, []any{"hi", "int"}}
		code = []E{
			{"if": and(op("int.le", integer(0), v("lo")), op("int.le", v("lo"), v("hi"))), "then": []E{}, "else": []E{{"fail": "index", "msg": "slice bounds out of range"}}},
			{"if": op("int.lt", E{"len": v("xs")}, v("hi")), "then": []E{{"gap": "this reaches past the end of a slice. Whether Go allows that depends on its capacity, which isn't known here"}}},
			list(lw.array(t)), count(v("lo")),
			{"while": op("int.lt", v("i"), v("hi")), "body": []E{{"push": "out", "value": E{"index": v("i"), "of": v("xs")}}}, "step": step("i")},
			done,
		}
	case "append":
		params = []any{xs, []any{"ys", lw.vir(t)}}
		code = []E{
			list(v("xs")), count(integer(0)),
			{"while": op("int.lt", v("i"), E{"len": v("ys")}), "body": []E{{"push": "out", "value": E{"index": v("i"), "of": v("ys")}}}, "step": step("i")},
			done,
		}
	case "make":
		params = []any{[]any{"n", "int"}, []any{"cap", "int"}}
		code = []E{
			{"if": and(op("int.le", integer(0), v("n")), op("int.le", v("n"), v("cap"))), "then": []E{}, "else": []E{{"fail": "throw", "msg": "makeslice: len or cap out of range"}}},
			{"if": op("int.lt", integer(min(1<<20, sliceMost/max(1, t.of.size()))), v("cap")), "then": []E{{"gap": "a slice this large may not fit in memory"}}},
			list(lw.array(t)), count(integer(0)),
			{"while": op("int.lt", v("i"), v("n")), "body": []E{{"push": "out", "value": lw.zero(t.of)}}, "step": step("i")},
			done,
		}
	}
	inLine(line, code)
	lw.functions = append(lw.functions, E{"name": name, "file": file, "line": line, "params": params, "result": lw.vir(t), "body": code})
	return name
}

// key tells types apart that VIR tells apart.
func (lw *lowerer) key(t *T) string {
	out := fmt.Sprint(t.k, t.bits, t.signed, t.n)
	if t.of != nil {
		out += "[" + lw.key(t.of) + "]"
	}
	for _, f := range t.fields {
		out += " " + f.name + ":" + lw.key(f.t)
	}
	return "(" + out + ")"
}
