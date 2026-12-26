package main

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"go/version"
	"slices"
)

func (b *body) block(list []ast.Stmt) []E {
	out := []E{}
	for _, s := range list {
		_, line := b.place(s.Pos())
		made := b.stmt(s)
		b.arrange(made)
		inLine(line, made)
		out = append(out, made...)
	}
	return out
}

// inLine gives statements a line, and also those inside them, unless they have one.
func inLine(line int, code []E) {
	for _, m := range code {
		if m["line"] == nil {
			m["line"] = line
		}
		for _, part := range []string{"then", "else", "body", "step"} {
			inside, _ := m[part].([]E)
			inLine(line, inside)
		}
	}
}

func (b *body) stmt(s ast.Stmt) []E {
	b.look(s)
	switch s := s.(type) {
	case *ast.EmptyStmt:
		return nil
	case *ast.BlockStmt:
		return b.block(s.List)
	case *ast.DeclStmt:
		return b.declaration(s.Decl.(*ast.GenDecl))
	case *ast.ExprStmt:
		return b.effect(s.X)
	case *ast.AssignStmt:
		return b.assign(s)
	case *ast.IncDecStmt:
		pre, to := b.target(s.X)
		one := b.constant(constant.MakeInt64(1), to.t, s)
		name := map[token.Token]string{token.INC: "add", token.DEC: "sub"}[s.Tok]
		kind := map[kind]string{kInt: "bv.", kFloat: "f64."}[to.t.k]
		return append(pre, b.write(to, op(kind+name, b.read(to), one.e))...)
	case *ast.IfStmt:
		out := b.branch(s.Init)
		c := b.expr(s.Cond)
		return append(out, E{"if": c.e, "then": b.block(s.Body.List), "else": b.branch(s.Else)})
	case *ast.ForStmt:
		b.en.loops = true
		out := b.branch(s.Init)
		test := yes
		if s.Cond != nil {
			test = b.expr(s.Cond).e
		}
		return append(out, E{"while": test, "body": b.loop(s.Body), "step": b.branch(s.Post)})
	case *ast.RangeStmt:
		return b.over(s)
	case *ast.SwitchStmt:
		return b.choose(s)
	case *ast.ReturnStmt:
		out := b.leave(s)
		b.shares = b.shares || !b.givesOwn(s)
		return out
	case *ast.BranchStmt:
		if s.Label != nil {
			b.refuse(s, "labels are not supported yet")
		}
		switch {
		case s.Tok == token.CONTINUE:
			return []E{{"continue": true}}
		case s.Tok == token.BREAK && b.leaves[len(b.leaves)-1] == "loop":
			return []E{{"break": true}}
		case s.Tok == token.BREAK:
			b.refuse(s, "`break` from the middle of a `switch` case is not supported yet")
		}
		b.refuse(s, "`%s` is not supported yet", s.Tok)
	case *ast.GoStmt:
		b.refuse(s, "goroutines are not supported")
	case *ast.DeferStmt:
		b.refuse(s, "`defer` is not supported yet")
	case *ast.SelectStmt, *ast.SendStmt:
		b.refuse(s, "channels are not supported")
	case *ast.TypeSwitchStmt:
		b.refuse(s, "a switch over types is not supported yet")
	case *ast.LabeledStmt:
		b.refuse(s, "labels are not supported yet")
	}
	b.refuse(s, "this statement is not supported yet")
	return nil
}

func (b *body) branch(s ast.Stmt) []E {
	if s == nil {
		return []E{}
	}
	return b.block([]ast.Stmt{s})
}

func (b *body) loop(s *ast.BlockStmt) []E {
	b.leaves = append(b.leaves, "loop")
	defer func() { b.leaves = b.leaves[:len(b.leaves)-1] }()
	return b.block(s.List)
}

func (b *body) let(name string, t *T, e E) E {
	return E{"let": name, "type": b.vir(t), "value": e}
}

// declare makes a new variable. Without a value it gets its zero value.
func (b *body) declare(obj types.Object, t *T, e E, owned bool) E {
	name := b.fresh(obj.Name())
	b.vars[obj] = local{name, t, owned}
	if e == nil {
		e = b.zero(t)
	}
	return b.let(name, t, e)
}

func (b *body) declaration(d *ast.GenDecl) []E {
	var out []E
	if d.Tok != token.VAR {
		return nil
	}
	for _, s := range d.Specs {
		s := s.(*ast.ValueSpec)
		lhs := make([]ast.Expr, len(s.Names))
		for i, n := range s.Names {
			lhs[i] = n
		}
		if len(s.Values) > 0 {
			out = append(out, b.assignAll(lhs, s.Values, s)...)
			continue
		}
		for _, n := range s.Names {
			if obj := b.info.Defs[n]; builder(obj) {
				b.wantTexts(n)
				out = append(out, b.declare(obj, tText, nil, true))
			} else if n.Name != "_" {
				out = append(out, b.declare(obj, b.typ(obj.Type(), n), nil, true))
			}
		}
	}
	return out
}

// effect translates an expression used for what it does.
func (b *body) effect(e ast.Expr) []E {
	if call, ok := ast.Unparen(e).(*ast.CallExpr); ok {
		switch name := b.builtinName(call); name {
		case "panic", "copy":
			b.look(call)
			b.lookAtName(call.Fun)
			if name == "panic" {
				return b.panics(call)
			}
			return b.copies(call)
		}
		if id, method := b.writesTo(call); id != nil {
			return b.writes(call, id, method)
		}
	}
	return []E{{"eval": b.expr(e).e}}
}

func (b *body) panics(call *ast.CallExpr) []E {
	var out []E
	a := call.Args[0]
	msg := "panic"
	if v := b.info.About(a).Value; v != nil {
		msg = "panic: " + v.String()
		b.settle(a)
	} else if inner, ok := ast.Unparen(a).(*ast.CallExpr); ok && slices.Contains([]string{"fmt.Sprintf", "fmt.Sprint", "fmt.Errorf", "errors.New"}, b.calledName(inner)) {
		b.look(inner)
		b.lookAtName(inner.Fun)
		for _, x := range b.printed(inner) {
			out = append(out, E{"eval": x})
		}
	} else if !b.isNil(a) {
		out = append(out, E{"eval": b.expr(a).e})
	}
	return append(out, E{"fail": "throw", "msg": msg})
}

func (b *body) calledName(e *ast.CallExpr) string {
	if fn, ok := callee(b.info.Uses, e).(*types.Func); ok {
		return fn.FullName()
	}
	return ""
}

// copies translates `copy(xs, ys)`. If both are the same slice, nothing changes.
func (b *body) copies(call *ast.CallExpr) []E {
	id, ok := ast.Unparen(call.Args[0]).(*ast.Ident)
	if !ok || !b.vars[b.info.ObjectOf(id)].owned {
		b.refuse(call, "`copy` is only supported into a slice that this function made itself, in a variable of its own")
	}
	b.look(id)
	to := b.vars[b.info.ObjectOf(id)]
	from, i := b.fresh("from"), b.fresh("i")
	at := variable(i)
	inside := and(op("int.lt", at, E{"len": variable(from)}), op("int.lt", at, E{"len": variable(to.name)}))
	return []E{
		b.let(from, to.t, b.as(call.Args[1], to.t)),
		{"let": i, "type": "int", "value": integer(0)},
		{"while": inside, "body": []E{{"set_index": to.name, "index": at, "value": E{"index": at, "of": variable(from)}}}, "step": []E{{"set": i, "value": op("int.add", at, integer(1))}}},
	}
}

func (b *body) leave(s *ast.ReturnStmt) []E {
	t := b.en.result
	many := func(get func(int, *T) E) []E {
		fields := []any{}
		for i, f := range t.fields {
			fields = append(fields, []any{f.name, get(i, f.t)})
		}
		return []E{{"return": E{"record": fields}}}
	}
	switch {
	case t.k == kUnit:
		return []E{{"return": E{"unit": true}}}
	case len(s.Results) == 0 && t.k == kTuple:
		return many(func(i int, _ *T) E { return variable(b.vars[b.results[i]].name) })
	case len(s.Results) == 0:
		return []E{{"return": variable(b.vars[b.results[0]].name)}}
	case len(s.Results) == 1:
		return []E{{"return": b.as(s.Results[0], t)}}
	}
	return many(func(i int, t *T) E { return b.as(s.Results[i], t) })
}

// givesOwn says whether the only slice in a result is one that this function made itself. Then nobody else has it.
func (b *body) givesOwn(s *ast.ReturnStmt) bool {
	own := func(o types.Object) bool { return o != nil && b.vars[o].owned && b.changed[o] }
	if k := b.en.result.k; len(s.Results) == 1 && (k == kSlice || k == kTuple) && b.isFresh(s.Results[0]) {
		return true // or the results of another call
	}
	found := 0
	for i := range max(len(s.Results), len(b.results)) {
		var o types.Object
		var e ast.Expr
		if len(s.Results) == 0 {
			o = b.results[i]
		} else if i < len(s.Results) {
			e = ast.Unparen(s.Results[i])
			if call, ok := e.(*ast.CallExpr); ok && b.builtinName(call) == "append" {
				e = call.Args[0]
			}
			o = b.base(e)
		}
		t := b.en.result
		if t.k == kTuple {
			t = t.fields[i].t
		}
		if !t.has(kSlice) {
			continue
		}
		if found++; found > 1 || t.k != kSlice || !own(o) && (e == nil || !b.isFresh(e)) {
			return false
		}
	}
	return true
}

// Assignment

// place is a variable, or a part of one.
type place struct {
	name string
	path []step
	t    *T
}

type step struct {
	field string
	index E
	sure  bool // whether Go has checked the index
	t     *T   // of the part
}

// target finds what an assignment changes. Indexes are worked out first, by the statements it returns.
func (b *body) target(e ast.Expr) ([]E, place) {
	b.look(e)
	switch e := e.(type) {
	case *ast.ParenExpr:
		return b.target(e.X)
	case *ast.Ident:
		obj := b.info.ObjectOf(e)
		v, ok := b.vars[obj]
		if b.outer[obj] {
			b.refuse(e, "a function literal that changes `%s`, a variable around it, is not supported yet", e.Name)
		}
		if !ok {
			b.refuse(e, "`%s` is defined outside this function, and changing it is not supported", e.Name)
		}
		return nil, place{v.name, nil, v.t}
	case *ast.SelectorExpr:
		s := b.info.Selections[e]
		if s == nil {
			b.refuse(e, "`%s` is defined outside this function, and changing it is not supported", types.ExprString(e))
		}
		b.typeOf(e.X)
		pre, to := b.target(e.X)
		for _, i := range s.Index() {
			f := to.t.fields[i]
			to.path = append(slices.Clone(to.path), step{field: f.name, t: f.t})
			to.t = f.t
		}
		return pre, to
	case *ast.IndexExpr:
		if t := b.typeOf(e.X); t.k == kSlice {
			id, ok := ast.Unparen(e.X).(*ast.Ident)
			obj := b.info.ObjectOf(id)
			if v, known := b.vars[obj]; known && !v.owned && obj.Pos() < b.start && !b.outer[obj] {
				b.refuse(e, "this writes into the caller's slice, which is not supported. For one of its own, the function can start with `%s = slices.Clone(%s)`, outside of any `if` or loop", id.Name, id.Name)
			}
			if !ok || !b.vars[obj].owned {
				b.refuse(e, "writing into a slice is only supported for one that this function made itself, in a variable of its own")
			}
		}
		pre, to := b.target(e.X)
		at := b.fresh("at")
		pre = append(pre, E{"let": at, "type": "int", "value": b.position(e.Index)})
		to.path = append(slices.Clone(to.path), step{index: variable(at), sure: b.fits(e, to.t), t: to.t.of})
		to.t = to.t.of
		return pre, to
	case *ast.StarExpr:
		b.refuse(e, "pointers are not supported yet")
	}
	b.refuse(e, "this kind of assignment is not supported yet")
	return nil, place{}
}

func (s step) of(e E) E {
	if s.index != nil {
		out := E{"index": s.index, "of": e}
		if s.sure {
			out["sure"] = true
		}
		return out
	}
	return E{"field": s.field, "of": e}
}

func (b *body) read(p place) E {
	e := variable(p.name)
	for _, s := range p.path {
		e = s.of(e)
	}
	return e
}

func (b *body) write(p place, v E) []E {
	if len(p.path) == 0 {
		return []E{{"set": p.name, "value": v}}
	}
	first := p.path[0]
	put := func(v E) E {
		if first.index != nil {
			return E{"set_index": p.name, "index": first.index, "value": v}
		}
		return E{"set_field": p.name, "field": first.field, "value": v}
	}
	if len(p.path) == 1 {
		return []E{put(v)}
	}
	// Change a copy of the part, and put it back.
	part := b.fresh("part")
	out := []E{b.let(part, first.t, first.of(variable(p.name)))}
	out = append(out, b.write(place{part, p.path[1:], p.t}, v)...)
	return append(out, put(variable(part)))
}

// put adds to `out` what gives a place its new value, once that is worked out.
func (b *body) put(out []E, to place, v E) []E {
	if len(to.path) > 1 {
		name := b.fresh("new")
		out, v = append(out, b.let(name, to.t, v)), variable(name)
	}
	return append(out, b.write(to, v)...)
}

func (b *body) assign(s *ast.AssignStmt) []E {
	if s.Tok != token.ASSIGN && s.Tok != token.DEFINE {
		pre, to := b.target(s.Lhs[0])
		// The place on the left is only worked out once.
		v := b.combine(s, compound[s.Tok], value{e: b.read(to), t: to.t}, b.expr(s.Rhs[0]), s.Rhs[0])
		return b.put(pre, to, v.e)
	}
	return b.assignAll(s.Lhs, s.Rhs, s)
}

var compound = map[token.Token]token.Token{
	token.ADD_ASSIGN: token.ADD, token.SUB_ASSIGN: token.SUB, token.MUL_ASSIGN: token.MUL, token.QUO_ASSIGN: token.QUO,
	token.REM_ASSIGN: token.REM, token.AND_ASSIGN: token.AND, token.OR_ASSIGN: token.OR, token.XOR_ASSIGN: token.XOR,
	token.SHL_ASSIGN: token.SHL, token.SHR_ASSIGN: token.SHR, token.AND_NOT_ASSIGN: token.AND_NOT,
}

func blank(e ast.Expr) bool {
	id, ok := e.(*ast.Ident)
	return ok && id.Name == "_"
}

// store is every assignment. As in Go, all places on the left and all values are worked out first. Only then something changes, from left to right.
// `get` gives the value for a place. `rhs` has the expressions that the values come from, if there is one for each place.
func (b *body) store(lhs, rhs []ast.Expr, get func(i int, t *T) E) []E {
	pre, to := b.places(lhs)
	return append(pre, b.change(lhs, rhs, to, get)...)
}

// places finds what the left side of an assignment names, except for new variables and `_`, which have no name in the result.
func (b *body) places(lhs []ast.Expr) ([]E, []place) {
	out := []E{}
	all := make([]place, len(lhs))
	whole := func(p place) bool { return len(p.path) == 0 && p.t.k == kSlice }
	for i, l := range lhs {
		if id, ok := l.(*ast.Ident); blankOrNil(l) || ok && b.info.Defs[id] != nil {
			continue
		}
		pre, to := b.target(l)
		if slices.ContainsFunc(all[:i], func(p place) bool { return p.name == to.name && whole(p) && !whole(to) }) {
			b.refuse(l, "replacing a slice and then writing into the old one in one assignment is not supported yet")
		}
		out = append(out, pre...)
		all[i] = to
	}
	return out, all
}

func (b *body) change(lhs, rhs []ast.Expr, to []place, get func(i int, t *T) E) []E {
	var out, after []E
	for i, l := range lhs {
		var from ast.Expr
		if rhs != nil {
			from = rhs[i]
		}
		switch {
		case blankOrNil(l):
			if from != nil && !b.isNil(from) {
				out = append(out, E{"eval": get(i, b.typeOf(from))})
			}
		case to[i].name == "":
			// Nothing else in this assignment can see a new variable.
			obj := b.info.Defs[l.(*ast.Ident)]
			if t := (&table{from, b.info.raw}); isMap(obj.Type()) && from != nil && isData(t.info, from) &&
				readsOnly(b.root, t.info, func(id *ast.Ident) bool { return b.info.Uses[id] == obj }, true) {
				b.local[obj] = t
				b.settle(from)
				continue
			}
			if lit, ok := ast.Unparen(from).(*ast.FuncLit); ok && !b.assignedAgain(obj) {
				b.kept[obj] = b.keep(lit, obj.Name())
				continue
			}
			if lit, ok := ast.Unparen(from).(*ast.CompositeLit); ok && builder(obj) && len(lit.Elts) == 0 {
				b.wantTexts(l)
				b.settle(from)
				out = append(out, b.declare(obj, tText, nil, true))
				continue
			}
			t := b.typ(obj.Type(), l)
			out = append(out, b.declare(obj, t, get(i, t), from != nil && b.isFresh(from)))
		default:
			v := get(i, to[i].t)
			b.checkFresh(l, from)
			if len(lhs) == 1 {
				b.ownFrom(l, from)
				return b.put(out, to[i], v)
			}
			tmp := b.fresh("new")
			out = append(out, b.let(tmp, to[i].t, v))
			after = append(after, b.write(to[i], variable(tmp))...)
		}
	}
	return append(out, after...)
}

// checkFresh refuses to let a slice that changes take over the items of another one.
func (b *body) checkFresh(lhs, rhs ast.Expr) {
	if id, ok := ast.Unparen(lhs).(*ast.Ident); ok && b.changed[b.info.ObjectOf(id)] && (rhs == nil || !b.isFresh(rhs) && !b.takesOver(rhs) && !b.givesAway(rhs) && !b.swaps(rhs)) {
		b.refuse(lhs, "`%s` is changed in this function, so it can only be given a new slice", id.Name)
	}
}

// ownFrom recognises `xs = slices.Clone(xs)` for a parameter. If it always runs, all that comes later has a slice of its own.
func (b *body) ownFrom(lhs, rhs ast.Expr) {
	id, ok := ast.Unparen(lhs).(*ast.Ident)
	if !ok || rhs == nil {
		return
	}
	_, s := b.around(id)
	code, ok := b.parents[s].(*ast.BlockStmt)
	if ok && b.parents[code] == b.root && b.isFresh(rhs) {
		obj := b.info.ObjectOf(id)
		v := b.vars[obj]
		v.owned = v.owned || obj.Pos() < b.start
		b.vars[obj] = v
	}
}

func (b *body) assignAll(lhs, rhs []ast.Expr, at ast.Node) []E {
	if len(lhs) == 1 && len(rhs) == 1 {
		if call := b.selfAppend(lhs[0], rhs[0]); call != nil {
			v := b.vars[b.info.ObjectOf(ast.Unparen(lhs[0]).(*ast.Ident))]
			if !v.owned {
				b.refuse(call, "`append` can write into the caller's slice. It is only supported for a slice that this function made itself")
			}
			if call.Ellipsis.IsValid() {
				return []E{{"set": v.name, "value": b.appended(variable(v.name), call, v.t)}}
			}
			var out, push []E
			for _, a := range call.Args[1:] {
				if len(call.Args) == 2 {
					return []E{{"push": v.name, "value": b.as(a, v.t.of)}}
				}
				// All items are worked out before the first one is added.
				item := b.fresh("item")
				out = append(out, b.let(item, v.t.of, b.as(a, v.t.of)))
				push = append(push, E{"push": v.name, "value": variable(item)})
			}
			return append(out, push...)
		}
	} else if len(rhs) == 1 {
		switch from := ast.Unparen(rhs[0]).(type) {
		case *ast.CallExpr:
			return b.unpack(lhs, from, b.expr)
		case *ast.IndexExpr:
			if t, m := b.mapTable(from.X); t != nil {
				return b.unpack(lhs, from, func(ast.Expr) value { b.look(from); return b.lookUp(from, t, m) })
			}
		}
		b.refuse(at, "this kind of assignment is not supported yet")
	}
	return b.store(lhs, rhs, func(i int, t *T) E { return b.as(rhs[i], t) })
}

func (b *body) placeType(e ast.Expr) *T {
	if id, ok := ast.Unparen(e).(*ast.Ident); ok {
		return b.typ(b.info.ObjectOf(id).Type(), e)
	}
	return b.typeOf(e)
}

// unpack assigns the results of one call, or of looking something up.
func (b *body) unpack(lhs []ast.Expr, call ast.Expr, get func(ast.Expr) value) []E {
	out, to := b.places(lhs)
	v := get(call)
	if v.t.k != kTuple {
		b.refuse(call, "this kind of assignment is not supported yet")
	}
	all := b.fresh("results")
	made := b.change(lhs, nil, to, func(i int, t *T) E {
		f := v.t.fields[i]
		if !same(t, f.t) {
			b.refuse(lhs[i], "turning this value into an `error` or another interface is not supported yet")
		}
		return E{"field": f.name, "of": variable(all)}
	})
	for _, l := range lhs {
		if id, ok := l.(*ast.Ident); ok && b.info.Defs[id] != nil && b.isFresh(call) {
			v := b.vars[b.info.Defs[id]]
			v.owned = true
			b.vars[b.info.Defs[id]] = v
		}
	}
	return append(append(out, b.let(all, v.t, v.e)), made...)
}

// selfAppend recognises `xs = append(xs, ...)`.
func (b *body) selfAppend(lhs, rhs ast.Expr) *ast.CallExpr {
	to, ok := ast.Unparen(lhs).(*ast.Ident)
	call, isCall := ast.Unparen(rhs).(*ast.CallExpr)
	if !ok || !isCall || b.builtinName(call) != "append" {
		return nil
	}
	from, ok := ast.Unparen(call.Args[0]).(*ast.Ident)
	if obj := b.info.Uses[to]; !ok || obj == nil || obj != b.info.Uses[from] {
		return nil
	}
	if _, known := b.vars[b.info.Uses[to]]; !known {
		return nil
	}
	b.look(call)
	b.lookAtName(call.Fun)
	b.look(to)
	b.look(from)
	return call
}

// base is the variable of `xs`, `xs[1:]` and so on.
func (b *body) base(e ast.Expr) types.Object {
	e = ast.Unparen(e)
	for s, ok := e.(*ast.SliceExpr); ok; s, ok = e.(*ast.SliceExpr) {
		e = ast.Unparen(s.X)
	}
	if id, ok := e.(*ast.Ident); ok {
		return b.info.ObjectOf(id)
	}
	return nil
}

// changes reports each variable that a statement appends to, writes into, or gives another value (`whole`). Giving a slice to one that changes
// is a change, too, because its items then change under another name.
func (b *body) changes(root ast.Node, report func(obj types.Object, at ast.Node, whole bool)) {
	part := func(e ast.Expr, at ast.Node) {
		for {
			switch x := ast.Unparen(e).(type) {
			case *ast.IndexExpr:
				e = x.X
			case *ast.SliceExpr:
				e = x.X
			case *ast.SelectorExpr:
				e = x.X
			case *ast.Ident:
				report(b.info.ObjectOf(x), at, false)
				return
			default:
				return
			}
		}
	}
	place := func(e ast.Expr, at ast.Node) {
		if id, ok := ast.Unparen(e).(*ast.Ident); ok {
			report(b.info.ObjectOf(id), at, true)
		} else {
			part(e, at)
		}
	}
	ast.Inspect(root, func(n ast.Node) bool {
		switch n := n.(type) {
		case *ast.AssignStmt:
			for i, l := range n.Lhs {
				place(l, n)
				if id, ok := ast.Unparen(l).(*ast.Ident); ok && n.Tok == token.ASSIGN && len(n.Lhs) == len(n.Rhs) && b.changed[b.info.ObjectOf(id)] {
					if from := b.base(n.Rhs[i]); from != nil && from != b.info.ObjectOf(id) {
						report(from, n, false)
					}
				}
			}
		case *ast.IncDecStmt:
			place(n.X, n)
		case *ast.RangeStmt:
			if n.Key != nil {
				place(n.Key, n)
			}
			if n.Value != nil {
				place(n.Value, n)
			}
		case *ast.CallExpr:
			if name := b.builtinName(n); name == "append" || name == "copy" {
				part(n.Args[0], n)
			}
		}
		return true
	})
}

// findChanged collects the slices that this function appends to or writes into. Arrays are values, so changing them is never seen elsewhere.
func (b *body) findChanged(root ast.Node) {
	for n := -1; n < len(b.changed); {
		n = len(b.changed)
		b.changes(root, func(o types.Object, _ ast.Node, whole bool) {
			if o != nil && !whole {
				if _, slice := under(b.info.real(o.Type())).(*types.Slice); slice {
					b.changed[o] = true
				}
			}
		})
	}
}

// changesIn says whether a statement changes a variable.
func (b *body) changesIn(s ast.Node, obj types.Object) (found bool) {
	b.changes(s, func(o types.Object, _ ast.Node, _ bool) { found = found || o == obj })
	return found
}

// givesAway says whether `prev = cur` ends the use of a slice that this function made itself. Then `prev` is the only name of it.
func (b *body) givesAway(e ast.Expr) bool {
	top, p := b.around(e)
	s, ok := p.(*ast.AssignStmt)
	id, plain := ast.Unparen(e).(*ast.Ident)
	if !ok || !plain || s.Tok != token.ASSIGN || len(s.Lhs) != 1 || top != s.Rhs[0] {
		return false
	}
	obj := b.info.ObjectOf(id)
	ok = b.vars[obj].owned && b.ownRound(s, obj) && !slices.Contains(b.results, obj)
	ast.Inspect(b.root, func(n ast.Node) bool {
		if id, is := n.(*ast.Ident); is && b.info.Uses[id] == obj {
			ok = ok && id.Pos() < s.End()
			// A function literal can be called later.
			for p := b.parents[id]; p != nil; p = b.parents[p] {
				if lit, is := p.(*ast.FuncLit); is && ast.Node(lit) != b.root {
					ok = false
				}
			}
		}
		return true
	})
	return ok
}

// swaps recognises `prev, cur = cur, prev`, for two slices that this function made itself. Each still has one name then.
func (b *body) swaps(e ast.Expr) bool {
	_, p := b.around(e)
	s, ok := p.(*ast.AssignStmt)
	if !ok || s.Tok != token.ASSIGN || len(s.Lhs) != 2 || len(s.Rhs) != 2 {
		return false
	}
	var of [4]types.Object
	for i, x := range slices.Concat(s.Lhs, s.Rhs) {
		id, ok := ast.Unparen(x).(*ast.Ident)
		if !ok || !b.vars[b.info.ObjectOf(id)].owned {
			return false
		}
		of[i] = b.info.ObjectOf(id)
	}
	return of[0] != of[1] && of[0] == of[3] && of[1] == of[2]
}

// ownRound says whether each round of the loops around a statement has a variable of its own.
func (b *body) ownRound(n ast.Node, obj types.Object) bool {
	for l := b.parents[n]; l != nil; l = b.parents[l] {
		if code := round(l); code != nil && !(code.Pos() <= obj.Pos() && obj.Pos() <= code.End()) {
			return false
		}
	}
	return true
}

// round is what a loop does again and again.
func round(loop ast.Node) *ast.BlockStmt {
	switch l := loop.(type) {
	case *ast.ForStmt:
		return l.Body
	case *ast.RangeStmt:
		return l.Body
	}
	return nil
}

// unchangedFrom says whether a slice stays as it is from here on, for as long as anything can see it.
func (b *body) unchangedFrom(n ast.Node, obj types.Object) bool {
	if b.newRightAfter(n, obj) {
		return true
	}
	ok := true
	b.changes(b.root, func(o types.Object, at ast.Node, _ bool) { ok = ok && (o != obj || at.End() <= n.Pos()) })
	// What stands before it can come again in a loop, unless each round has a slice of its own.
	for l := b.parents[n]; l != nil && ok; l = b.parents[l] {
		if code := round(l); code != nil && !(code.Pos() <= obj.Pos() && obj.Pos() <= code.End()) {
			ok = !b.changesIn(l, obj)
		}
	}
	return ok
}

// newRightAfter recognises `batches = append(batches, batch)` with `batch = nil` or another new slice in the next statement.
func (b *body) newRightAfter(n ast.Node, obj types.Object) bool {
	s, ok := n.(ast.Stmt)
	for ; !ok && n != nil; s, ok = n.(ast.Stmt) {
		n = b.parents[n]
	}
	if _, plain := s.(*ast.AssignStmt); !plain {
		return false
	}
	var code []ast.Stmt
	switch p := b.parents[s].(type) {
	case *ast.BlockStmt:
		code = p.List
	case *ast.CaseClause:
		code = p.Body
	}
	i := slices.Index(code, s)
	if i < 0 || i+1 == len(code) {
		return false
	}
	next, ok := code[i+1].(*ast.AssignStmt)
	if !ok || next.Tok != token.ASSIGN || len(next.Lhs) != 1 || len(next.Rhs) != 1 || !b.isFresh(next.Rhs[0]) {
		return false
	}
	id, ok := ast.Unparen(next.Lhs[0]).(*ast.Ident)
	ok = ok && b.info.ObjectOf(id) == obj
	return ok && !b.changesIn(s, obj)
}

// takesOver says whether an expression is a part of a slice that this function made itself, or appends to that,
// and nobody uses the old slice any more, because the result takes its place or is returned.
func (b *body) takesOver(e ast.Expr) bool {
	call, _ := ast.Unparen(e).(*ast.CallExpr)
	part := e
	if call != nil && b.builtinName(call) == "append" {
		part = call.Args[0]
	}
	obj := b.base(part)
	if obj == nil || !b.vars[obj].owned {
		return false
	}
	top, p := b.around(e)
	// An append may write before or after the rest of the statement is worked out. So nothing there may read the slice.
	blind := func(es []ast.Expr) bool {
		return !slices.ContainsFunc(es, func(x ast.Expr) bool { return x != top && !b.blind(x, obj) })
	}
	switch p := p.(type) {
	case *ast.ReturnStmt:
		return blind(p.Results)
	case *ast.AssignStmt:
		if p.Tok != token.ASSIGN && p.Tok != token.DEFINE || len(p.Lhs) != len(p.Rhs) || call != nil && !blind(p.Rhs) {
			return false
		}
		i := slices.Index(p.Rhs, top)
		for j, l := range p.Lhs {
			id, ok := ast.Unparen(l).(*ast.Ident)
			if is := ok && b.info.ObjectOf(id) == obj; is != (j == i) {
				return false
			}
			if at, item := ast.Unparen(l).(*ast.IndexExpr); item && !(b.blind(at.X, obj) && b.blind(at.Index, obj)) || !item && !ok && !b.blind(l, obj) {
				return false
			}
		}
		return true
	case *ast.RangeStmt:
		// Behind the end of the whole slice there is nothing that anybody sees, until something else is appended.
		return call != nil && b.isPlain(part) && p.X == top && p.Tok != token.ASSIGN && !b.changesIn(p.Body, obj)
	}
	return false
}

// blind says whether working out an expression surely reads no slice that could share items with this one. A function literal can
// do that without naming it. So this only knows what is fine, and not what isn't.
func (b *body) blind(e ast.Expr, obj types.Object) bool {
	all := func(es ...ast.Expr) bool {
		return !slices.ContainsFunc(es, func(x ast.Expr) bool { return !b.blind(x, obj) })
	}
	// Another slice that was made here, or a parameter that stays what it is.
	other := func(e ast.Expr) bool {
		id, ok := ast.Unparen(e).(*ast.Ident)
		if !ok {
			return false
		}
		o := b.info.ObjectOf(id)
		v, known := b.vars[o]
		return known && o != obj && (v.owned || o.Pos() < b.start && !b.assignedAgain(o))
	}
	tv := b.info.About(e)
	if tv.Value != nil || tv.IsNil() {
		return true
	}
	plain := func() bool { return tv.IsValue() && !b.typeOf(e).has(kSlice) }
	switch e := e.(type) {
	case *ast.ParenExpr:
		return all(e.X)
	case *ast.Ident:
		return other(e) || plain()
	case *ast.UnaryExpr:
		return all(e.X)
	case *ast.BinaryExpr:
		return all(e.X, e.Y)
	case *ast.SelectorExpr:
		return plain() && (b.info.Selections[e] == nil || all(e.X))
	case *ast.IndexExpr:
		return plain() && all(e.X, e.Index)
	case *ast.CompositeLit:
		for _, x := range e.Elts {
			if kv, ok := x.(*ast.KeyValueExpr); ok {
				x = kv.Value
			}
			if !all(x) {
				return false
			}
		}
		return true
	case *ast.CallExpr:
		if name := b.builtinName(e); name != "" {
			return slices.Contains([]string{"len", "min", "max"}, name) && all(e.Args...)
		}
		if !b.info.About(e.Fun).IsType() {
			// A literal takes the variables around it with it, and those of other literals that it calls.
			to := callee(b.info.Uses, e)
			if k := b.kept[to]; k != nil {
				return all(e.Args...) && !slices.ContainsFunc(k.takes, func(o types.Object) bool { return b.vars[o].t.has(kSlice) })
			}
			if _, ok := to.(*types.Func); !ok {
				return false
			}
			whole, _ := name(e.Fun)
			if sel, ok := whole.(*ast.SelectorExpr); ok {
				if s := b.info.Selections[sel]; s != nil && (s.Kind() != types.MethodVal || !all(sel.X)) {
					return false
				}
			}
		}
		return all(e.Args...)
	}
	return false
}

// Loops and choices

func (b *body) over(s *ast.RangeStmt) []E {
	// A list has an end. A number can be too large to get there.
	if basic, ok := under(b.info.TypeOf(s.X)).(*types.Basic); ok && basic.Info()&types.IsInteger != 0 && b.info.About(s.X).Value == nil {
		b.en.loops = true
	}
	var out []E
	// give assigns to the variables of the loop, at the start of each round.
	give := func(values ...value) []E {
		to := []ast.Expr{s.Key, s.Value}
		return b.store(to, nil, func(i int, t *T) E {
			if !same(t, values[i].t) {
				b.refuse(to[i], "this loop variable has a type that is not supported here")
			}
			return values[i].e
		})
	}
	key := func() *T {
		if blankOrNil(s.Key) {
			return b.typeOf(s.X)
		}
		return b.placeType(s.Key)
	}
	if isMap(b.info.TypeOf(s.X)) {
		b.refuse(s, "looping over a map is not supported, because Go does it in any order")
	}
	if basic, ok := under(b.info.TypeOf(s.X)).(*types.Basic); ok && basic.Info()&types.IsInteger != 0 {
		t := key()
		n, i := b.fresh("n"), b.fresh("i")
		var most E
		if v := b.info.About(s.X).Value; v != nil {
			most = b.constant(v, t, s.X).e
			b.settle(s.X)
		} else {
			most = b.as(s.X, t)
		}
		start := give(value{e: variable(i), t: t})
		return []E{
			b.let(n, t, most), b.let(i, t, bv(0, t)),
			{"while": op("bv.lt", variable(i), variable(n)), "body": append(start, b.loop(s.Body)...), "step": []E{{"set": i, "value": op("bv.add", variable(i), bv(1, t))}}},
		}
	}
	all, n, i, k := "", b.fresh("n"), b.fresh("i"), b.fresh("k")
	var t *T
	if id, ok := ast.Unparen(s.X).(*ast.Ident); ok && b.changed[b.info.ObjectOf(id)] {
		// The loop reads the live items, but goes on for as many as there were at the start.
		v, known := b.vars[b.info.ObjectOf(id)]
		if !known || b.replaced(s.Body, b.info.ObjectOf(id)) || s.Tok == token.ASSIGN {
			b.refuse(s.X, "looping over a slice that the loop itself appends to or replaces is not supported yet")
		}
		all, t = v.name, v.t
		b.look(id)
	} else if b.typeOf(s.X).k == kArray && !b.info.generic(s.X) && !b.isPlain(s.X) && blankOrNil(s.Value) {
		// The length is constant, so Go doesn't look at such an array at all, and not even a bad index in it matters.
		if s.Value != nil || !unread(s.X) {
			b.refuse(s.X, "looping over this array is only supported once it has a name")
		}
		t = b.typeOf(s.X)
		b.settle(s.X)
	} else {
		if blankOrNil(s.Value) {
			b.sized(s.X)
		}
		xs := b.expr(s.X)
		all, t = b.fresh("all"), xs.t
		switch t.k {
		case kSlice, kArray, kText:
		case kString:
			b.wantTexts(s.X)
		default:
			b.refuse(s.X, "looping over this type is not supported yet")
		}
		out = append(out, b.let(all, t, xs.e))
	}
	most := integer(t.n)
	if t.k != kArray {
		most = E{"len": variable(all)}
	}
	out = append(out,
		E{"let": n, "type": "int", "value": most},
		E{"let": i, "type": "int", "value": integer(0)},
	)
	next := []E{{"set": i, "value": op("int.add", variable(i), integer(1))}}
	if !blankOrNil(s.Key) {
		// The same count as a Go `int`.
		out = append(out, b.let(k, tGoInt, bv(0, tGoInt)))
		next = append(next, E{"set": k, "value": op("bv.add", variable(k), bv(1, tGoInt))})
	}
	item := value{e: E{"index": variable(i), "of": variable(all)}, t: t.of}
	if t.k != kText {
		start := give(value{e: variable(k), t: tGoInt}, item)
		return append(out, E{"while": op("int.lt", variable(i), variable(n)), "body": append(start, b.loop(s.Body)...), "step": next})
	}
	// Go goes from one character to the next. Here each byte has a round, and does nothing if it belongs to the character before it.
	rest := b.fresh("rest")
	left := func(e E) E { return E{"set": rest, "value": e} }
	item = asInt(b.text(s.X, "rune", "", variable(all), variable(i), variable(rest)), tRune)
	start := append([]E{left(b.text(s.X, "width", "", variable(all), variable(i)))}, give(value{e: variable(k), t: tGoInt}, item)...)
	body := []E{when(le(variable(rest), integer(0)), append(start, b.loop(s.Body)...)...)}
	return append(out, E{"let": rest, "type": "int", "value": integer(0)},
		E{"while": op("int.lt", variable(i), variable(n)), "body": body, "step": append(next, left(sub(variable(rest), integer(1))))})
}

func blankOrNil(e ast.Expr) bool { return e == nil || blank(e) }

func (b *body) isPlain(e ast.Expr) bool {
	_, ok := ast.Unparen(e).(*ast.Ident)
	return ok
}

// sized refuses an array of a generic type if only its length counts and Go might not evaluate it. Go 1.24 doesn't, so a bad index in it goes
// unnoticed. Go 1.27 does.
func (b *body) sized(e ast.Expr) {
	if b.info.generic(e) && !b.isPlain(e) && b.typeOf(e).k == kArray && version.Compare(b.env.GOVERSION, "go1.27") < 0 {
		b.refuse(e, "%s can skip this array, because only its length counts. Give it a name first", b.env.GOVERSION)
	}
}

// unread says whether Go surely leaves out an array of a constant length that nobody uses. It doesn't if there is a call or a receive in it.
func unread(e ast.Expr) bool {
	ok := true
	ast.Inspect(e, func(n ast.Node) bool {
		switch n := n.(type) {
		case nil, *ast.Ident, *ast.BasicLit, *ast.CompositeLit, *ast.KeyValueExpr, *ast.ParenExpr, *ast.ArrayType, *ast.Ellipsis, *ast.SelectorExpr, *ast.IndexExpr, *ast.BinaryExpr:
		case *ast.UnaryExpr:
			ok = ok && n.Op != token.ARROW
		default:
			ok = false
		}
		return ok
	})
	return ok
}

// replaced says whether a statement gives the variable a new slice, by appending or otherwise.
func (b *body) replaced(in ast.Node, obj types.Object) (found bool) {
	b.changes(in, func(o types.Object, _ ast.Node, whole bool) { found = found || whole && o == obj })
	return found
}

func (b *body) choose(s *ast.SwitchStmt) []E {
	out := b.branch(s.Init)
	var on *value
	if s.Tag != nil {
		v := b.expr(s.Tag)
		name := b.fresh("on")
		tag := []E{b.let(name, v.t, v.e)}
		// It always comes before the cases.
		b.arrange(tag)
		_, line := b.place(s.Pos())
		inLine(line, tag)
		out = append(out, tag...)
		on = &value{e: variable(name), t: v.t}
	}
	last := []E{}
	// With a `break` in the middle, it becomes a loop that runs once. There, `continue` would mean something else.
	once := breaks(s.Body, token.BREAK)
	if once && breaks(s.Body, token.CONTINUE) {
		b.refuse(s, "`continue` and a `break` from the middle of a case in one `switch` are not supported yet")
	}
	leaves := "switch"
	if once {
		leaves = "loop"
	}
	b.leaves = append(b.leaves, leaves)
	type part struct {
		test E
		body []E
	}
	var parts []part
	for _, c := range s.Body.List {
		c := c.(*ast.CaseClause)
		b.look(c)
		code := c.Body
		if n := len(code); n > 0 {
			if end, ok := code[n-1].(*ast.BranchStmt); ok && end.Tok == token.BREAK && end.Label == nil {
				b.look(end)
				code = code[:n-1]
			}
		}
		if c.List == nil {
			last = b.block(code)
			continue
		}
		var test E
		for _, x := range c.List {
			var hit E
			if on == nil {
				hit = b.expr(x).e
			} else if b.isNil(x) {
				if on.t.k != kError {
					b.refuse(x, "comparing with `nil` is only supported for `error`")
				}
				hit = E{"is": "nil", "of": on.e}
			} else {
				hit = b.equal(*on, b.expr(x), x)
			}
			if test == nil {
				test = hit
			} else {
				test = or(test, hit)
			}
		}
		parts = append(parts, part{test, b.block(code)})
	}
	b.leaves = b.leaves[:len(b.leaves)-1]
	for _, p := range slices.Backward(parts) {
		last = []E{{"if": p.test, "then": p.body, "else": last}}
	}
	if once {
		last = []E{{"while": yes, "body": append(last, E{"break": true}), "step": []E{}}}
	}
	return append(out, last...)
}

// breaks says whether the cases of a `switch` have a `break` that leaves it, but not as their last statement, or a `continue` for a loop around it.
func breaks(cases *ast.BlockStmt, what token.Token) (found bool) {
	for _, c := range cases.List {
		code := c.(*ast.CaseClause).Body
		for i, s := range code {
			ast.Inspect(s, func(n ast.Node) bool {
				switch n := n.(type) {
				case *ast.ForStmt, *ast.RangeStmt, *ast.FuncLit:
					return false
				case *ast.SwitchStmt, *ast.TypeSwitchStmt, *ast.SelectStmt:
					return what == token.CONTINUE
				case *ast.BranchStmt:
					found = found || n.Tok == what && n.Label == nil && (what == token.CONTINUE || i < len(code)-1 || n != s)
				}
				return true
			})
		}
	}
	return found
}
