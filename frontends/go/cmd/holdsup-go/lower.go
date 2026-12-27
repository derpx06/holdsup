package main

import (
	"fmt"
	"go/ast"
	"go/constant"
	"go/parser"
	"go/token"
	"go/types"
	"math"
	"math/big"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strings"
	"unicode/utf8"
)

// Translates Go functions to VIR (docs/VIR.md). Whatever it can't translate exactly, it refuses.

// refusal is the panic that stops the translation of a function.
type refusal struct {
	pos token.Pos
	why string
}

var (
	yes = E{"bool": true}
	no  = E{"bool": false}
)

func op(name string, args ...E) E { return E{"op": name, "args": args} }
func not(e E) E                   { return op("bool.not", e) }
func cond(c, a, b E) E            { return E{"cond": []E{c, a, b}} }
func and(a, b E) E                { return E{"and": []E{a, b}} }
func or(a, b E) E                 { return E{"or": []E{a, b}} }
func variable(name string) E      { return E{"var": name} }
func integer(n int) E             { return E{"int": fmt.Sprint(n)} }
func num(x float64) E             { return E{"f64": fmt.Sprintf("0x%016x", math.Float64bits(x))} }
func bv(n int64, t *T) E          { return bigBv(fmt.Sprint(n), t) }
func bigBv(n string, t *T) E {
	low, bits := new(big.Int), t.bits
	if t.signed {
		bits--
		low.Lsh(big.NewInt(-1), uint(bits))
	}
	if v, ok := new(big.Int).SetString(n, 10); !ok || v.Cmp(low) < 0 || v.Cmp(new(big.Int).Lsh(big.NewInt(1), uint(bits))) >= 0 {
		panic(fmt.Sprintf("%s does not fit in %d bits", n, t.bits))
	}
	return E{"bv": n, "bits": t.bits, "signed": t.signed}
}
func cast(e E, t *T) E {
	return E{"op": "bv.cast", "args": []E{e}, "bits": t.bits, "signed": t.signed}
}

func (lw *lowerer) str(s string) E {
	return E{"variant": lw.strings.add(s), "value": E{"unit": true}, "type": lw.vir(tString)}
}
func (lw *lowerer) err(which string) E {
	return E{"variant": which, "value": E{"unit": true}, "type": lw.vir(tError)}
}
func (lw *lowerer) array(t *T, items ...E) E {
	if items == nil {
		items = []E{}
	}
	most := capacity
	if t.k == kArray {
		most = t.n
	}
	return E{"array": items, "elem": lw.vir(t.of), "max": most}
}

// The engine gets strings as JSON, where two of these would look the same.
const notText = "the string %q is not valid UTF-8, which is not supported"

// value is a translated expression.
type value struct {
	e E
	t *T
	// The same whole number as an `int`, if that is simpler than reading it from `e`. Always set for constants and lengths.
	n       E
	literal bool
}

type decl struct {
	pkg *pkg
	fn  *ast.FuncDecl
	cgo bool // whether the file has C in it
}

type lowerer struct {
	*project
	root      string
	decls     map[*types.Func]*decl
	done      map[*types.Func][]*entry
	given     map[string]string // of all projects
	names     map[string]int
	functions []E
	refusals  []E
	strings   *stringSet
	helpers   map[string]string
	funcs     map[string]*funcs
	round     int  // counts the contracts
	texts     bool // whether strings are texts now, see texts.go
	count     int
	// The compiler may turn x*y + z into one operation that rounds once.
	fuses bool
	arch  string
}

// entry is a translated function, or one whose signature could be translated.
type entry struct {
	name  string
	targs []types.Type
	texts bool
	// For which contract this was, and whether that matters.
	round    int
	hasFuncs bool
	params   []param
	result   *T
	// Why it can't even be called.
	failed *refusal
	// What can't be known from the code. True if it is about the size of a type.
	notes map[string]bool
	calls []*entry
	loops bool
	// Whether something in it needs strings to be texts.
	wantsTexts bool
	// Whether the only slice in the result is one that the function made itself.
	own bool
	// Calls for which Go leaves open whether something that can panic comes first.
	open []*entry
}

type param struct {
	name string
	t    *T
}

func (en *entry) note(s string) { en.notes[s] = false }

// all visits the entry and everything it calls.
func (en *entry) all(visit func(*entry)) {
	seen := map[*entry]bool{}
	var walk func(*entry)
	walk = func(e *entry) {
		if !seen[e] {
			seen[e] = true
			visit(e)
			for _, c := range e.calls {
				walk(c)
			}
		}
	}
	walk(en)
}

// mayNotEnd says whether a call may take for ever.
func mayNotEnd(en *entry) bool { return en.any(func(c *entry) bool { return c.loops }) }

func (en *entry) any(test func(*entry) bool) (found bool) {
	en.all(func(e *entry) { found = found || test(e) })
	return found
}

func (lw *lowerer) place(pos token.Pos) (string, int) {
	at := lw.fset.PositionFor(pos, false) // where it really is, whatever a `//line` says
	return lw.relative(at.Filename), at.Line
}

func (lw *lowerer) relative(file string) string {
	rest := ""
	for name := file; name != filepath.Dir(name); name = filepath.Dir(name) {
		if dir := lw.given[name]; dir != "" {
			file = dir + rest
			break
		}
		rest = strings.TrimPrefix(file, filepath.Dir(name))
	}
	// The engine calls `../sub/a.go` that, and compares the names.
	if rel, ok := strings.CutPrefix(file, lw.root+string(filepath.Separator)); ok {
		file = rel
	} else if rel, err := filepath.Rel(lw.root, file); err == nil && !strings.HasPrefix(rel, "..") {
		file = rel
	}
	return filepath.ToSlash(file)
}

func (lw *lowerer) refused(name string, r *refusal) {
	file, line := lw.place(r.pos)
	lw.refusals = append(lw.refusals, E{"function": name, "file": file, "line": line, "reason": r.why})
}

// catch runs f, and returns the refusal that stopped it. A mistake of ours in one function must not stop the others.
func catch(at ast.Node, f func()) (r *refusal) {
	defer func() {
		switch e := recover().(type) {
		case nil:
		case refusal:
			r = &e
		case mistake:
			panic(e)
		default:
			r = &refusal{at.Pos(), fmt.Sprintf("this can't be read, because of a bug in holdsup: %v", e)}
		}
	}()
	f()
	return nil
}

// addPackage makes the functions of a package available to callers.
func (lw *lowerer) addPackage(q *pkg) {
	for _, f := range q.files {
		cgo := slices.Contains(q.cgo, f)
		for _, d := range f.Decls {
			if fn, ok := d.(*ast.FuncDecl); ok {
				if obj, ok := q.info.Defs[fn.Name].(*types.Func); ok {
					lw.decls[obj] = &decl{q, fn, cgo}
				}
			}
		}
	}
}

func (lw *lowerer) body(info *types.Info, en *entry, root ast.Node, targs map[*types.TypeParam]types.Type) *body {
	b := &body{lowerer: lw, en: en, looked: map[ast.Node]bool{}, called: map[token.Pos]bool{}, ran: map[token.Pos]bool{}, info: newFacts(info, targs), vars: map[types.Object]local{}, kept: map[types.Object]*kept{}, local: map[types.Object]*table{}, outer: map[types.Object]bool{}, root: root, changed: map[types.Object]bool{}, parents: map[ast.Node]ast.Node{}}
	var stack []ast.Node
	ast.Inspect(root, func(n ast.Node) bool {
		if n == nil {
			stack = stack[:len(stack)-1]
			return true
		}
		if len(stack) > 0 {
			b.parents[n] = stack[len(stack)-1]
		}
		stack = append(stack, n)
		return true
	})
	switch f := root.(type) {
	case *ast.FuncDecl:
		if f.Body != nil {
			b.start = f.Body.Pos()
		}
	case *ast.FuncLit:
		b.start = f.Body.Pos()
	}
	b.findChanged(root)
	return b
}

// function translates a function once for each set of type arguments.
func (lw *lowerer) function(obj *types.Func, targs []types.Type, at ast.Node) *entry {
	obj = obj.Origin()
	d := lw.decls[obj]
	if d == nil {
		if obj.Pkg() != nil && lw.listed[obj.Pkg().Path()] != nil && len(lw.listed[obj.Pkg().Path()].CgoFiles) > 0 {
			panic(refusal{at.Pos(), fmt.Sprintf("`%s` is in another package that uses cgo, which holdsup can't read", obj.FullName())})
		}
		panic(refusal{at.Pos(), fmt.Sprintf("`%s` is not supported", obj.FullName())})
	}
	for _, en := range lw.done[obj] {
		if en.texts == lw.texts && (en.round == lw.round || !en.any(func(c *entry) bool { return c.hasFuncs })) && slices.EqualFunc(en.targs, targs, types.Identical) {
			return en
		}
	}
	file, line := lw.place(d.fn.Pos())
	name := fmt.Sprintf("%s#%s@%d", file, obj.Name(), line)
	if len(targs) > 0 {
		name += fmt.Sprint(targs)
	}
	// Two functions can have the same name and place: on one line, or in a package that two modules use.
	if lw.names[name]++; lw.names[name] > 1 {
		name = fmt.Sprintf("%s.%d", name, lw.names[name])
	}
	en := &entry{name: name, targs: targs, texts: lw.texts, round: lw.round, notes: map[string]bool{}}
	lw.done[obj] = append(lw.done[obj], en)
	sig := obj.Signature()
	tparams := slices.Concat(slices.Collect(sig.RecvTypeParams().TypeParams()), slices.Collect(sig.TypeParams().TypeParams()))
	if len(tparams) != len(targs) {
		en.failed = &refusal{d.fn.Pos(), "a generic function needs its type arguments here"}
		return en
	}
	known := map[*types.TypeParam]types.Type{}
	for i := range targs {
		known[tparams[i]] = targs[i]
	}
	var b *body
	en.failed = catch(d.fn, func() {
		if d.cgo {
			panic(refusal{d.fn.Pos(), fmt.Sprintf("`%s` is in a file with `import \"C\"`, which holdsup can't read. Move it to another file", obj.Name())})
		}
		b = lw.body(d.pkg.info, en, d.fn, known)
		lw.sameInTests(d)
		if d.fn.Body == nil {
			b.refuse(d.fn, "`%s` has no body to read", obj.Name())
		}
		vars := slices.Collect(sig.Params().Variables())
		if sig.Recv() != nil {
			vars = append([]*types.Var{sig.Recv()}, vars...)
		}
		for _, v := range vars {
			p := param{b.fresh(v.Name()), b.typ(v.Type(), d.fn)}
			en.params = append(en.params, p)
			b.vars[v] = local{p.name, p.t, false}
		}
		en.result = b.typ(sig.Results(), d.fn)
	})
	if en.failed != nil {
		return en
	}
	why := catch(d.fn, func() {
		lw.emit(en, file, line, b.inside(sig, d.fn.Body))
		// The values that it takes from the code are in there as they are now.
		if uses, own := lw.borrowed(d.pkg, d.fn, false); len(uses) > 0 {
			lw.functions[len(lw.functions)-1]["reads"] = own
		}
	})
	en.wantsTexts = why.wantsTexts()
	if inGo[obj.Pkg().Path()] {
		en.failed = why
		en.loops = false // Go's own functions always end
	} else if why != nil {
		lw.refused(name, why)
	}
	return en
}

// inside translates what stands between the braces of a function.
func (b *body) inside(sig *types.Signature, code *ast.BlockStmt) []E {
	var out []E
	if n := sig.Results().Len(); n > 0 && sig.Results().At(0).Name() != "" {
		for v := range sig.Results().Variables() {
			out = append(out, b.declare(v, b.typ(v.Type(), code), nil, true))
			b.results = append(b.results, v)
		}
	}
	out = append(out, b.block(code.List)...)
	b.complete(code)
	b.en.own = !b.shares
	return append(out, b.end())
}

func (lw *lowerer) emit(en *entry, file string, line int, code []E) {
	params := []any{}
	for _, p := range en.params {
		params = append(params, []any{p.name, lw.vir(p.t)})
	}
	lw.functions = append(lw.functions, E{"name": en.name, "file": file, "line": line, "params": params, "result": lw.vir(en.result), "body": code})
}

type local struct {
	name string
	t    *T
	// A slice that nothing else can refer to.
	owned bool
}

// body translates the inside of one function.
type body struct {
	*lowerer
	en   *entry
	info *facts
	root ast.Node
	vars map[types.Object]local
	// Variables that hold a function, and never another one.
	kept map[types.Object]*kept
	// Maps that are only read.
	local map[types.Object]*table
	// Variables of the function around a function literal.
	outer   map[types.Object]bool
	results []types.Object // when they have names
	// Slices that are appended to or written into.
	changed map[types.Object]bool
	parents map[ast.Node]ast.Node
	start   token.Pos // of the code, behind the parameters
	shares  bool      // whether this function can give a slice that somebody else has
	// What `break` leaves: "loop" or "switch".
	leaves []string
	// What was translated of the source, and whether that settles all that is inside it.
	looked map[ast.Node]bool
	// Calls of Go functions that were translated, and those that the result still has. Named by where they end.
	called, ran map[token.Pos]bool
}

func (b *body) refuse(at ast.Node, format string, args ...any) {
	panic(refusal{at.Pos(), fmt.Sprintf(format, args...)})
}

func (lw *lowerer) fresh(name string) string {
	lw.count++
	return fmt.Sprintf("%s$%d", name, lw.count)
}

// end is what follows a function's last statement.
func (b *body) end() E {
	if b.en.result.k == kUnit {
		return E{"return": E{"unit": true}}
	}
	// Go only accepts functions that never get here.
	return E{"gap": "the function can end without returning a value"}
}

func simple(e E) bool {
	for _, k := range []string{"var", "bv", "int", "f64", "bool", "unit"} {
		if _, ok := e[k]; ok {
			return e["op"] == nil
		}
	}
	return false
}

// share uses the value of e more than once without working it out more than once.
func (lw *lowerer) share(e E, use func(E) E) E {
	if simple(e) {
		return use(e)
	}
	name := lw.fresh("tmp")
	return E{"let_in": name, "value": e, "in": use(variable(name))}
}

// Expressions

func (b *body) typeOf(e ast.Expr) *T {
	t := b.info.TypeOf(e)
	if t == nil {
		b.refuse(e, "the type of this is not known")
	}
	if u, ok := t.(*types.Basic); ok && u.Info()&types.IsUntyped != 0 && u.Info()&types.IsNumeric != 0 {
		t = b.untyped(u, b.info.About(e).Value)
	}
	return b.typ(t, e)
}

// untyped is the type that the compiler gives to what go/types leaves without one, such as the count in `x << (1 << b)`. See idealType
// in cmd/compile/internal/noder.
func (b *body) untyped(t *types.Basic, v constant.Value) types.Type {
	switch {
	case t.Kind() == types.UntypedRune:
		return types.Typ[types.Int32]
	case v == nil:
		return types.Typ[types.Uint]
	case constant.ToInt(v).Kind() != constant.Int:
		return t
	case constant.Sign(v) < 0:
		return types.Typ[types.Int]
	}
	return types.Typ[types.Uint]
}

func (b *body) isNil(e ast.Expr) bool {
	is := b.info.About(e).IsNil()
	if is {
		b.settle(e)
	}
	return is
}

// as translates e where Go wants a value of type t.
func (b *body) as(e ast.Expr, t *T) E {
	if b.isNil(e) {
		if t.k != kSlice && t.k != kError && t.k != kFunc {
			b.refuse(e, "`nil` is not supported here")
		}
		return b.zero(t)
	}
	v := b.expr(e)
	if !same(v.t, t) {
		b.refuse(e, "turning this value into an `error` or another interface is not supported yet")
	}
	return v.e
}

func (b *body) constant(v constant.Value, t *T, at ast.Node) value {
	switch t.k {
	case kBool:
		return value{e: E{"bool": constant.BoolVal(v)}, t: t}
	case kInt:
		n := constant.ToInt(v).ExactString()
		return value{e: bigBv(n, t), t: t, n: E{"int": n}, literal: true}
	case kFloat:
		x, _ := constant.Float64Val(constant.ToFloat(v))
		return value{e: num(x), t: t}
	case kString:
		s := constant.StringVal(v)
		if !utf8.ValidString(s) {
			b.wantTexts(at) // The others are names, and JSON has no broken ones.
		}
		return value{e: b.str(s), t: t}
	case kText:
		s := constant.StringVal(v)
		if len(s) > textMost {
			b.refuse(at, "a string of more than %d bytes can't be put together with others yet", textMost)
		}
		return value{e: b.written(s), t: t}
	}
	b.refuse(at, "this constant is not supported")
	return value{}
}

func (b *body) expr(e ast.Expr) value {
	tv := b.info.About(e)
	if tv.Value != nil {
		b.settle(e)
		return b.constant(tv.Value, b.typeOf(e), e)
	}
	b.look(e)
	switch e := e.(type) {
	case *ast.ParenExpr:
		return b.expr(e.X)
	case *ast.Ident:
		return b.ident(e)
	case *ast.UnaryExpr:
		return b.unary(e)
	case *ast.BinaryExpr:
		return b.binary(e, e.Op, e.X, e.Y)
	case *ast.CallExpr:
		return b.call(e)
	case *ast.IndexExpr:
		return b.index(e)
	case *ast.SliceExpr:
		return b.slice(e)
	case *ast.SelectorExpr:
		return b.selector(e)
	case *ast.CompositeLit:
		return b.composite(e)
	case *ast.FuncLit:
		return b.literal(e, b.keep(e, "func"))
	case *ast.StarExpr:
		b.refuse(e, "pointers are not supported yet")
	case *ast.TypeAssertExpr:
		b.refuse(e, "type assertions are not supported yet")
	}
	b.refuse(e, "this expression is not supported yet")
	return value{}
}

func (b *body) ident(e *ast.Ident) value {
	obj := b.info.ObjectOf(e)
	if builder(obj) {
		b.refuse(e, onlyBuilder)
	}
	if v, ok := b.vars[obj]; ok {
		if b.changed[obj] && v.t.k == kSlice {
			b.checkShared(e)
		}
		return value{e: variable(v.name), t: v.t}
	}
	if k := b.kept[obj]; k != nil {
		return b.literal(k.lit, k)
	}
	switch obj := obj.(type) {
	case *types.Var:
		return b.packageVar(e, obj)
	case *types.Func:
		return b.named(e)
	}
	b.refuse(e, "`%s` is not supported here", e.Name)
	return value{}
}

// checkShared makes sure that a slice which changes can't be seen through a second name. What is not known to be harmless is refused.
func (b *body) checkShared(e *ast.Ident) {
	n, p := b.around(e)
	// A part of it is as good as the whole.
	for s, ok := p.(*ast.SliceExpr); ok && s.X == n; s, ok = p.(*ast.SliceExpr) {
		n, p = b.around(s)
	}
	switch p := p.(type) {
	case *ast.BinaryExpr:
		return // Go only compares a slice with `nil`.
	case *ast.RangeStmt:
		// The loop is the only one to see this part of it.
		if p.X == n && !b.changesIn(p, b.info.ObjectOf(e)) {
			return
		}
	case *ast.AssignStmt:
		if b.takesOver(n.(ast.Expr)) || b.givesAway(e) || b.swaps(e) {
			return
		}
	case *ast.IndexExpr:
		if p.X == n {
			return
		}
	case *ast.CallExpr:
		if tv := b.info.About(p.Fun); tv.IsBuiltin() {
			name := b.builtinName(p)
			// Appending all items of a slice copies them.
			if name == "len" || name == "append" && p.Ellipsis.IsValid() && p.Args[1] == n || name == "copy" && p.Args[1] == n {
				return
			}
			if name == "append" && p.Args[0] == n && b.takesOver(p) {
				return
			}
		} else if to, ok := under(b.info.TypeOf(p)).(*types.Basic); b.isClone(p) || ok && tv.IsType() && to.Info()&types.IsString != 0 {
			return // `string(bs)` is a copy, too.
		} else if !tv.IsType() && slices.Contains(p.Args, n) && !b.holdsOn(p) {
			// A function never changes its parameters here, and the result can't hold on to them.
			return
		}
	default:
		// Nothing changes any more once it is returned, alone or as a part of a literal.
		for {
			switch p.(type) {
			case *ast.ReturnStmt:
				return
			case *ast.ParenExpr, *ast.CompositeLit, *ast.KeyValueExpr:
				p = b.parents[p]
				continue
			}
			break
		}
	}
	if b.unchangedFrom(e, b.info.ObjectOf(e)) {
		return
	}
	b.refuse(e, "`%s` is changed in this function and also shared, which is not supported yet", e.Name)
}

// around skips the parentheses of an expression. It gives the outermost one, and what that is a part of.
func (b *body) around(e ast.Expr) (ast.Expr, ast.Node) {
	for {
		p, ok := b.parents[e].(*ast.ParenExpr)
		if !ok {
			return e, b.parents[e]
		}
		e = p
	}
}

// packageVar allows the one common use of package-level variables: errors that are made once and never assigned again.
func (b *body) packageVar(at ast.Expr, obj *types.Var) value {
	if obj.Pkg() != nil && obj.Parent() == obj.Pkg().Scope() {
		if q := b.pkgs[obj.Pkg().Path()]; q != nil && q.types == obj.Pkg() && types.Identical(obj.Type(), types.Universe.Lookup("error").Type()) && b.fixedError(q, obj) {
			b.trust(obj)
			return value{e: b.err("error"), t: tError}
		}
	}
	if t := b.packageTable(obj); t != nil {
		of := b.typ(obj.Type(), at)
		return value{e: b.data(t, t.from, of), t: of}
	}
	b.refuse(at, "`%s` is a variable outside this function, which could change between calls", obj.Name())
	return value{}
}

// trust notes what can't be known about a variable that never changes in the code that is read.
func (b *body) trust(obj *types.Var) {
	name := obj.Pkg().Name() + "." + obj.Name()
	if obj.Exported() {
		b.en.note("no other package assigns to " + name)
	} else {
		b.en.note("no package that this one doesn't import changes " + name + " with go:linkname")
	}
}

// fixedError says whether a package-level variable holds an error from its declaration, and nothing in the program changes it.
func (p *project) fixedError(q *pkg, obj *types.Var) bool {
	if known, ok := p.fixed[obj]; ok {
		return known
	}
	made := false
	for _, f := range q.files {
		ast.Inspect(f, func(n ast.Node) bool {
			if n, ok := n.(*ast.ValueSpec); ok {
				for i, name := range n.Names {
					if q.info.Defs[name] == obj && len(n.Values) == len(n.Names) {
						call, ok := ast.Unparen(n.Values[i]).(*ast.CallExpr)
						if !ok {
							continue
						}
						fn, _ := callee(q.info.Uses, call).(*types.Func)
						made = fn != nil && (fn.FullName() == "errors.New" || fn.FullName() == "fmt.Errorf") && !slices.ContainsFunc(call.Args, func(a ast.Expr) bool { return q.info.Types[a].Value == nil })
					}
				}
			}
			return true
		})
	}
	p.fixed[obj] = made && !p.reassigned(q, obj)
	return p.fixed[obj]
}

func (p *project) reassigned(q *pkg, obj *types.Var) bool {
	for _, other := range p.pkgs {
		if slices.ContainsFunc(other.files, func(f *ast.File) bool {
			return assigns(f, func(id *ast.Ident, _ bool) bool { return other.info.Uses[id] == obj })
		}) {
			return true
		}
	}
	return p.untyped(q, func(f *ast.File) bool {
		return assigns(f, func(id *ast.Ident, define bool) bool { return maybe(id, obj) && !define })
	}) || p.linked(obj)
}

// untyped looks for something in the files of a package that aren't type-checked. One that can't be read has everything.
func (p *project) untyped(q *pkg, has func(*ast.File) bool) bool {
	l := p.listed[q.path]
	return slices.ContainsFunc(slices.Concat(l.TestGoFiles, l.XTestGoFiles), func(name string) bool {
		f, err := parser.ParseFile(token.NewFileSet(), filepath.Join(l.Dir, name), nil, 0)
		return err != nil || has(f)
	})
}

// maybe says whether a name in a file without types could be this package-level variable. The parser knows those that are declared in the file.
func maybe(id *ast.Ident, obj *types.Var) bool { return id.Name == obj.Name() && id.Obj == nil }

// linked says whether something other than Go code could change a package-level variable.
func (p *project) linked(obj *types.Var) bool {
	// The linker can give a variable a second name, and assembly knows all of them.
	name := `(^|[^\pL\pN_])` + regexp.QuoteMeta(obj.Name()) + `($|[^\pL\pN_])` // `\b` only knows ASCII
	linked, named := regexp.MustCompile(`//go:linkname[^\n]*`+name), regexp.MustCompile(name)
	for _, l := range p.listed {
		if l.Standard {
			continue
		}
		has := func(files []string, what *regexp.Regexp) bool {
			return slices.ContainsFunc(files, func(name string) bool {
				if pr := p.proofs[name]; pr != nil {
					return what.Match(pr.src)
				}
				src, err := os.ReadFile(filepath.Join(l.Dir, name))
				return err != nil || what.Match(src)
			})
		}
		if has(slices.Concat(l.GoFiles, l.CgoFiles, l.TestGoFiles, l.XTestGoFiles), linked) || has(l.others(), named) {
			return true
		}
	}
	return false
}

// assigns says whether a file assigns to a variable, or takes its address. `is` gets a name, and whether `:=` stands behind it.
func assigns(f *ast.File, is func(id *ast.Ident, define bool) bool) (found bool) {
	look := func(define bool, places ...ast.Expr) {
		for _, e := range places {
			switch e := ast.Unparen(e).(type) {
			case *ast.Ident:
				found = found || is(e, define)
			case *ast.SelectorExpr:
				found = found || is(e.Sel, define)
			}
		}
	}
	ast.Inspect(f, func(n ast.Node) bool {
		switch n := n.(type) {
		case *ast.AssignStmt:
			look(n.Tok == token.DEFINE, n.Lhs...)
		case *ast.RangeStmt:
			look(n.Tok == token.DEFINE, n.Key, n.Value)
		case *ast.UnaryExpr:
			if n.Op == token.AND {
				look(false, n.X)
			}
		}
		return true
	})
	return found
}

func (b *body) unary(e *ast.UnaryExpr) value {
	switch e.Op {
	case token.AND:
		b.refuse(e, "pointers are not supported yet")
	case token.ARROW:
		b.refuse(e, "channels are not supported")
	}
	v := b.expr(e.X)
	switch {
	case e.Op == token.NOT && v.t.k == kBool:
		return value{e: not(v.e), t: v.t}
	case e.Op == token.ADD:
		return value{e: v.e, t: v.t}
	case e.Op == token.SUB && v.t.k == kInt:
		return value{e: op("bv.neg", v.e), t: v.t}
	case e.Op == token.SUB && v.t.k == kFloat:
		return value{e: op("f64.neg", v.e), t: v.t}
	case e.Op == token.XOR && v.t.k == kInt:
		return value{e: op("bv.not", v.e), t: v.t}
	}
	b.refuse(e, "this operator is not supported here")
	return value{}
}

var arithmetic = map[token.Token]string{
	token.ADD: "add", token.SUB: "sub", token.MUL: "mul", token.QUO: "div", token.REM: "rem",
	token.AND: "and", token.OR: "or", token.XOR: "xor",
}

// binary translates x op y.
func (b *body) binary(at ast.Node, o token.Token, x, y ast.Expr) value {
	switch o {
	case token.EQL, token.NEQ:
		var e E
		if b.isNil(x) || b.isNil(y) {
			if b.isNil(x) {
				x = y
			}
			v := b.expr(x)
			switch v.t.k {
			case kError, kFunc:
				e = E{"is": "nil", "of": v.e}
			case kSlice:
				e = cond(op("int.eq", E{"len": v.e}, integer(0)), E{"gap": "whether an empty slice is `nil` isn't known here. Use `len`", "type": "bool"}, no)
			default:
				b.refuse(at, "comparing with `nil` is only supported for `error`, slices and functions")
			}
		} else {
			l, r := b.expr(x), b.expr(y)
			e = b.equal(l, r, at)
		}
		if o == token.NEQ {
			e = not(e)
		}
		return value{e: e, t: tBool}
	}
	l, r := b.expr(x), b.expr(y)
	return b.combine(at, o, l, r, y)
}

// combine is l op r, for all operators but `==` and `!=`. `at` is the whole expression, or the statement in `x op= y`.
func (b *body) combine(at ast.Node, o token.Token, l, r value, y ast.Expr) value {
	switch o {
	case token.LAND:
		return value{e: and(l.e, r.e), t: tBool}
	case token.LOR:
		return value{e: or(l.e, r.e), t: tBool}
	case token.LSS, token.LEQ, token.GTR, token.GEQ:
		return value{e: b.less(o, l, r, at), t: tBool}
	case token.SHL, token.SHR:
		return b.shift(o, l, r, y)
	}
	if !same(l.t, r.t) {
		b.refuse(at, "the two sides have different types")
	}
	switch l.t.k {
	case kInt:
		if o == token.AND_NOT {
			return value{e: op("bv.and", l.e, op("bv.not", r.e)), t: l.t}
		}
		return value{e: op("bv."+arithmetic[o], l.e, r.e), t: l.t}
	case kFloat:
		if (o == token.MUL || o == token.QUO && !b.staysQuotient(at, y)) && !b.rounded(at) {
			// Go turns x/8 into x*0.125, also if it only finds out later that it is always 8.
			b.en.note("the program is built for amd64 below GOAMD64=v3, where Go never fuses x*y + z or x/8 + z into one operation")
			if b.fuses {
				b.refuse(at, "on %s, Go may join this product or quotient with an addition and round only once. Write `float64(x %s y)` to rule that out", b.arch, o)
			}
		}
		return value{e: op("f64."+arithmetic[o], l.e, r.e), t: l.t}
	case kString, kText:
		b.wantTexts(at)
		return asText(b.glue(at, l.e, r.e))
	}
	b.refuse(at, "this operator is not supported here")
	return value{}
}

// staysQuotient says whether Go never makes a product of x / y, so that there is nothing to fuse, also where the function is inlined. It only
// does so for a constant y of which it can write down 1/y exactly (`reciprocalExact64` in its generic.rules), and works out constant / constant.
func (b *body) staysQuotient(at ast.Node, y ast.Expr) bool {
	number := func(e ast.Expr) constant.Value {
		v := b.info.About(e).Value
		if call, ok := ast.Unparen(e).(*ast.CallExpr); ok && v == nil && len(call.Args) == 1 && b.info.About(call.Fun).IsType() {
			v = b.info.About(call.Args[0]).Value // T(2) isn't a constant if T is a type parameter.
		}
		if v == nil {
			return nil
		}
		return constant.ToFloat(v)
	}
	if whole, ok := at.(*ast.BinaryExpr); ok && number(whole.X) != nil {
		return true
	}
	if v := number(y); v != nil {
		by, _ := constant.Float64Val(v)
		part, _ := math.Frexp(by)
		return math.Abs(part) != 0.5
	}
	return false
}

// rounded says whether a conversion stands directly around the expression that rules out fusing it. One to `uint64` may subtract 2^63 first.
func (b *body) rounded(n ast.Node) bool {
	for {
		switch p := b.parents[n].(type) {
		case *ast.ParenExpr:
			n = p
		case *ast.CallExpr:
			to := b.info.About(p.Fun)
			if !to.IsType() {
				return false
			}
			u, ok := under(to.Type).(*types.Basic)
			return ok && (u.Info()&types.IsUnsigned == 0 || b.sizes.Sizeof(u) < 8)
		default:
			return false
		}
	}
}

// ints gives both sides as `int`, if one of them is a length and that saves a conversion.
func ints(l, r value) (E, E, bool) {
	if l.n != nil && !l.literal || r.n != nil && !r.literal {
		return l.int(), r.int(), true
	}
	return nil, nil, false
}

func (v value) int() E {
	if v.n != nil {
		return v.n
	}
	return op("bv.to_int", v.e)
}

func (b *body) less(o token.Token, l, r value, at ast.Node) E {
	if l.t.k == kString || l.t.k == kText {
		b.wantTexts(at)
		if o == token.LSS || o == token.GEQ {
			before := b.text(at, "before", "", l.e, r.e)
			return map[bool]E{true: before, false: not(before)}[o == token.LSS]
		}
		before := b.share(l.e, func(x E) E { return b.text(at, "before", "", r.e, x) })
		return map[bool]E{true: before, false: not(before)}[o == token.GTR]
	}
	if l.t.k != kInt && l.t.k != kFloat || !same(l.t, r.t) {
		b.refuse(at, "comparing the order of these values is not supported")
	}
	if l.t.k == kFloat {
		switch o {
		case token.LSS:
			return op("f64.lt", l.e, r.e)
		case token.LEQ:
			return op("f64.le", l.e, r.e)
		}
		// The left side is still worked out first.
		name := map[token.Token]string{token.GTR: "f64.lt", token.GEQ: "f64.le"}[o]
		return b.share(l.e, func(x E) E { return op(name, r.e, x) })
	}
	kind, x, y := "bv", l.e, r.e
	if a, c, ok := ints(l, r); ok {
		kind, x, y = "int", a, c
	}
	switch o {
	case token.LSS:
		return op(kind+".lt", x, y)
	case token.LEQ:
		return op(kind+".le", x, y)
	case token.GTR:
		return not(op(kind+".le", x, y))
	}
	return not(op(kind+".lt", x, y))
}

func (b *body) equal(l, r value, at ast.Node) E {
	if !same(l.t, r.t) {
		b.refuse(at, "comparing values of different types is not supported")
	}
	switch l.t.k {
	case kBool:
		return op("bool.eq", l.e, r.e)
	case kInt:
		if x, y, ok := ints(l, r); ok {
			return op("int.eq", x, y)
		}
		return op("bv.eq", l.e, r.e)
	case kFloat:
		return op("f64.eq", l.e, r.e)
	case kString:
		if s, ok := r.e["variant"]; ok {
			return E{"is": s, "of": l.e}
		}
		if s, ok := l.e["variant"]; ok {
			return E{"is": s, "of": r.e}
		}
		return E{"call": "same$string", "args": []E{l.e, r.e}}
	case kText:
		return b.sameText(at, l.e, r.e)
	case kStruct, kArray:
		return b.share(l.e, func(x E) E {
			return b.share(r.e, func(y E) E {
				out := yes
				part := func(t *T, get func(E) E) {
					e := b.equal(value{e: get(x), t: t}, value{e: get(y), t: t}, at)
					if out["bool"] == true {
						out = e
					} else {
						out = and(out, e)
					}
				}
				for _, f := range l.t.fields {
					part(f.t, func(e E) E { return E{"field": f.name, "of": e} })
				}
				for i := range l.t.n {
					part(l.t.of, func(e E) E { return E{"index": integer(i), "of": e} })
				}
				return out
			})
		})
	}
	b.refuse(at, "comparing two errors is not supported. Compare one with `nil`")
	return nil
}

// stop is an expression that fails, for panics in the middle of one.
func (lw *lowerer) stop(t *T) E { return E{"unwrap": E{"none": lw.vir(t)}} }

func (b *body) shift(o token.Token, x, count value, at ast.Node) value {
	if x.t.k != kInt || count.t.k != kInt {
		b.refuse(at, "this shift is not supported")
	}
	name := map[token.Token]string{token.SHL: "bv.shl", token.SHR: "bv.shr"}[o]
	want := &T{k: kInt, bits: x.t.bits}
	// Go 1.27 takes such a count for a negative one in `x >> n & 1 << 3`, if it knows it while compiling.
	const wrong = "Go's compiler can get a right shift by 2^63 or more wrong"
	risky := o == token.SHR && x.t.signed && count.t.bits == 64 && !count.t.signed
	if count.literal {
		// Go has checked that it isn't negative.
		n, _ := new(big.Int).SetString(count.n["int"].(string), 10)
		if risky && n.BitLen() == 64 {
			b.refuse(at, wrong)
		}
		if !n.IsInt64() || n.Int64() > int64(want.bits) {
			n = big.NewInt(int64(want.bits))
		}
		return value{e: op(name, x.e, bigBv(n.String(), want)), t: x.t}
	}
	wide := &T{k: kInt, bits: count.t.bits}
	return value{e: b.share(x.e, func(l E) E {
		return b.share(count.e, func(c E) E {
			n := cast(c, wide)
			if wide.bits > want.bits {
				// A large count must not lose the bits that make it large.
				n = cond(op("bv.lt", n, bv(int64(want.bits), wide)), cast(n, want), bv(int64(want.bits), want))
			} else {
				n = cast(n, want)
			}
			shifted := op(name, l, n)
			if count.t.signed {
				return cond(op("bv.lt", c, bv(0, count.t)), b.stop(x.t), shifted)
			}
			if risky {
				return cond(op("bv.lt", c, bigBv("9223372036854775808", count.t)), shifted, E{"gap": wrong, "type": b.vir(x.t)})
			}
			return shifted
		})
	}), t: x.t}
}
