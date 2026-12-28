package main

import (
	"bytes"
	"encoding/json"
	"fmt"
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"maps"
	"math"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"time"
	"unicode/utf8"

	"github.com/derpx06/holdsup/frontends/go"
)

// mistake is the panic for a contract that is written wrongly.
type mistake struct {
	pos token.Pos
	why string
}

func wrong(at ast.Node, format string, args ...any) {
	panic(mistake{at.Pos(), fmt.Sprintf(format, args...)})
}

func translate(library, root string, files []string, err error) E {
	out := &output{errors: []E{}, sources: []string{}, contracts: []E{}}
	lw := &lowerer{root: root, decls: map[*types.Func]*decl{}, done: map[*types.Func][]*entry{}, names: map[string]int{}, given: map[string]string{}, functions: []E{}, refusals: []E{}, strings: &stringSet{names: []string{""}}, helpers: map[string]string{}}
	programs := []program{}
	fail := func(file string, line int, why string) {
		out.errors = append(out.errors, E{"file": lw.relative(file), "line": line, "message": why})
	}
	testRoot := ""
	if err == nil {
		testRoot, err = asBuilt(library, os.Getenv("HOLDSUP_GO_TEST"))
	}
	if err != nil {
		fail(files[0], 1, err.Error())
		files = nil
	}
	dirs, lost := modules(files)
	for _, f := range lost {
		fail(f, 1, "there is no go.mod above this file, so Go can't build it")
	}
	fset := token.NewFileSet()
	first := 0
	for _, dir := range slices.Sorted(maps.Keys(dirs)) {
		p, roots, err := load(library, dir, dirs[dir], fset, first)
		first += len(dirs[dir])
		if err == nil {
			err = p.sameVersions(testRoot, roots)
		}
		if err != nil {
			fail(filepath.Join(dir, "go.mod"), 1, err.Error())
			continue
		}
		out.sources = append(out.sources, filepath.Join(dir, "go.mod"))
		lw.project = p
		maps.Copy(lw.given, p.given)
		lw.arch = p.env.GOARCH
		lw.fuses = p.env.GOARCH != "amd64" || p.env.GOAMD64 != "" && p.env.GOAMD64 != "v1" && p.env.GOAMD64 != "v2"
		if p.env.GOARCH == "amd64" {
			lw.arch += " with GOAMD64=" + p.env.GOAMD64
		}
		found := map[string]bool{}
		all := seen{map[*ast.Ident]bool{}, map[types.Object]bool{}}
		for _, path := range roots {
			p.pkg(path)
		}
		for _, q := range p.pkgs {
			lw.addPackage(q)
		}
		out.sources = append(out.sources, p.sources()...)
		for _, path := range roots {
			q := p.pkg(path)
			for _, e := range q.errors {
				at := e.Fset.Position(e.Pos)
				if at.Filename == "" {
					at.Filename, at.Line = filepath.Join(dir, "go.mod"), 1
					if len(q.proofs) > 0 {
						at.Filename = q.proofs[0].path
					}
				}
				if m := p.listed[path].Module; m != nil && strings.Contains(e.Msg, "requires go1.") {
					e.Msg += fmt.Sprintf(", and the module's go.mod says `go %s`", m.GoVersion)
				}
				if strings.Contains(e.Msg, "in argument to holdsup.Int (overflows)") {
					e.Msg += ". Use `holdsup.Uint`"
				}
				fail(at.Filename, at.Line, e.Msg)
			}
			for _, pr := range q.proofs {
				found[pr.name] = true
			}
			if len(q.errors) > 0 {
				continue
			}
			r := &reader{lowerer: lw, out: out, pkg: q, entries: map[string]holdsup.Entry{}, ids: map[string]int{}, seen: all}
			for _, pr := range q.proofs {
				r.file(pr)
			}
			if len(r.entries) == 0 {
				continue
			}
			bin, err := p.build(path)
			if err != nil {
				fail(q.proofs[0].path, 1, err.Error())
				continue
			}
			programs = append(programs, program{bin, r.entries})
		}
		(&reader{lowerer: lw, out: out, seen: all}).unread()
		for _, d := range p.dropped() {
			fail(d["file"].(string), d["line"].(int), d["message"].(string))
			out.sources = append(out.sources, d["file"].(string))
		}
		for name, pr := range p.proofs {
			if why := p.lost[filepath.Dir(pr.path)]; why != "" {
				fail(pr.path, 1, why)
			} else if !found[name] {
				fail(pr.path, 1, "Go doesn't build this file as a part of its package. Use the package's own name after `package`, and no build tag but `holdsup`")
			}
		}
	}
	lw.functions = append(lw.functions, lw.sameString(), lw.lenString())
	lw.tooDeep()
	slices.Sort(out.sources)
	return E{
		"module":  E{"vir": 1, "language": "go", "frontend": "holdsup-go 0.1.0", "functions": lw.functions, "contracts": out.contracts, "refusals": lw.refusals},
		"errors":  out.errors,
		"sources": slices.Compact(out.sources),
		"setup":   E{"op": "load", "manifest": E{"programs": programs}},
	}
}

type output struct {
	errors, contracts []E
	sources           []string
}

// oneOf is true if the test is, for one of the strings. It goes by halves, because the core can't read what is nested too deeply.
func oneOf(names []string, test func(string) E) E {
	if len(names) == 1 {
		return test(names[0])
	}
	half := len(names) / 2
	return or(oneOf(names[:half], test), oneOf(names[half:], test))
}

// byString is one value for each string that `of` can be.
func byString(names []string, of E, value func(string) E) E {
	if len(names) == 1 {
		return value(names[0])
	}
	half := len(names) / 2
	first := oneOf(names[:half], func(n string) E { return E{"is": n, "of": of} })
	return cond(first, byString(names[:half], of, value), byString(names[half:], of, value))
}

// tooDeep takes out the functions that the core can't read. It would refuse the whole module.
func (lw *lowerer) tooDeep() {
	lw.functions = slices.DeleteFunc(lw.functions, func(f E) bool {
		text, err := json.Marshal(f)
		if err != nil {
			panic(err)
		}
		depth, most, quoted := 0, 0, false
		for i := 0; i < len(text); i++ {
			switch c := text[i]; {
			case quoted && c == '\\':
				i++
			case c == '"':
				quoted = !quoted
			case quoted:
			case c == '{' || c == '[':
				depth++
				most = max(most, depth)
			case c == '}' || c == ']':
				depth--
			}
		}
		if most <= 1900 {
			return false
		}
		lw.refusals = append(lw.refusals, E{"function": f["name"], "file": f["file"], "line": f["line"], "reason": "this is nested too deeply. Split a long `switch`, `else if` or expression into several functions, or use a map"})
		return true
	})
}

// sameString compares two strings of which neither is a constant.
func (lw *lowerer) sameString() E {
	out := oneOf(lw.strings.names, func(n string) E {
		return and(E{"is": n, "of": variable("a")}, E{"is": n, "of": variable("b")})
	})
	t := lw.vir(tString)
	return E{"name": "same$string", "file": "", "line": 0, "params": []any{[]any{"a", t}, []any{"b", t}}, "result": "bool", "body": []E{{"return": out}}}
}

func (lw *lowerer) lenString() E {
	out := byString(lw.strings.names, variable("s"), func(n string) E { return bv(int64(len(n)), tGoInt) })
	return E{"name": "len$string", "file": "", "line": 0, "params": []any{[]any{"s", lw.vir(tString)}}, "result": lw.vir(tGoInt), "body": []E{{"return": out}}}
}

// reader finds the contracts of one package.
type reader struct {
	*lowerer
	out     *output
	pkg     *pkg
	entries map[string]holdsup.Entry
	ids     map[string]int
	seen
}

// seen is shared by all packages of a project.
type seen struct {
	// Where a contract, or a variable with a part of one, was named and understood.
	read map[*ast.Ident]bool
	// These variables.
	followed map[types.Object]bool
}

func isLibrary(obj types.Object, name string) bool {
	// Files that aren't proof files keep the import of the library that the program has.
	return obj != nil && obj.Pkg() != nil && (obj.Pkg().Path() == "holdsup" || obj.Pkg().Path() == public) && obj == obj.Pkg().Scope().Lookup(name)
}

func (r *reader) file(pr *proof) {
	r.meanings(pr)
	for _, d := range pr.file.Decls {
		g, ok := d.(*ast.GenDecl)
		if !ok || g.Tok != token.VAR {
			continue
		}
		for _, s := range g.Specs {
			s := s.(*ast.ValueSpec)
			if len(s.Names) != 1 || len(s.Values) != 1 || s.Names[0].Name != "_" {
				continue
			}
			if call, ok := s.Values[0].(*ast.CallExpr); ok && isLibrary(callee(r.pkg.info.Uses, call), "Contract") {
				_, id := name(call.Fun)
				r.read[id] = true
				r.contract(call, pr)
			}
		}
	}
}

// meanings refuses what a proof file declares if the package's own code would then mean something else than without that file.
func (r *reader) meanings(pr *proof) {
	const change = "`%s` is declared in a proof file, where it changes what the code of the package means. Give it another name"
	inProof := func(pos token.Pos) bool {
		return slices.ContainsFunc(r.pkg.proofs, func(p *proof) bool { return p.file.FileStart <= pos && pos <= p.file.FileEnd })
	}
	for _, d := range pr.file.Decls {
		if fn, ok := d.(*ast.FuncDecl); ok && fn.Recv != nil {
			recv := r.pkg.info.Defs[fn.Name].(*types.Func).Signature().Recv().Type()
			if p, ok := recv.(*types.Pointer); ok {
				recv = p.Elem()
			}
			if named, ok := types.Unalias(recv).(*types.Named); !ok || !inProof(named.Obj().Pos()) {
				r.mistake(mistake{fn.Name.Pos(), fmt.Sprintf(change, fn.Name.Name)})
			}
		}
	}
	for _, name := range types.Universe.Names() {
		if obj := r.pkg.types.Scope().Lookup(name); obj != nil && pr.file.FileStart <= obj.Pos() && obj.Pos() <= pr.file.FileEnd {
			r.mistake(mistake{obj.Pos(), fmt.Sprintf(change, name)})
		}
	}
}

// unread finds contracts that nobody read, and other code that could change a part of one that was.
func (r *reader) unread() {
	for _, path := range slices.Sorted(maps.Keys(r.pkgs)) {
		q := r.pkgs[path]
		if len(q.errors) > 0 {
			continue
		}
		for _, f := range q.files {
			ast.Inspect(f, func(n ast.Node) bool {
				id, ok := n.(*ast.Ident)
				if !ok || r.read[id] {
					return true
				}
				switch obj := q.info.Uses[id]; {
				case isLibrary(obj, "Contract"):
					r.mistake(mistake{id.Pos(), "a contract must be declared at the top level of a file `*holdsup_test.go`, as `var _ = holdsup.Contract(...)`"})
				case r.followed[obj]:
					r.mistake(mistake{id.Pos(), fmt.Sprintf("`%s` is a part of a contract, so it can't be used elsewhere, where it could be changed. Write it in place", id.Name)})
				}
				return true
			})
		}
	}
}

func (r *reader) mistake(m mistake) {
	file, line := r.place(m.pos)
	r.out.errors = append(r.out.errors, E{"file": file, "line": line, "message": m.why})
}

func (r *reader) contract(call *ast.CallExpr, pr *proof) {
	defer func() {
		if e := recover(); e != nil {
			m, ok := e.(mistake)
			if !ok {
				m = mistake{call.Pos(), fmt.Sprintf("this contract can't be read, because of a bug in holdsup: %v", e)}
			}
			r.mistake(m)
		}
	}()
	fn, info := call.Args[0], r.pkg.info
	label := types.ExprString(fn)
	file, line := r.place(call.Pos())
	id := file + "#" + label
	first := id
	functions, refusals, helpers := len(r.functions), len(r.refusals), maps.Clone(r.helpers)
	r.funcs = map[string]*funcs{}
	r.round++
	if r.ids[id]++; r.ids[id] > 1 {
		id = fmt.Sprintf("%s.%d", id, r.ids[id])
	}
	spec, ok := ast.Unparen(call.Args[1]).(*ast.CompositeLit)
	if !ok {
		wrong(call.Args[1], "write the contract in place, as `holdsup.Spec{...}`")
	}
	parts := map[string]ast.Expr{}
	for _, x := range spec.Elts {
		kv, ok := x.(*ast.KeyValueExpr)
		if !ok {
			wrong(x, "write the name of each part, as in `Inputs: ...`")
		}
		parts[kv.Key.(*ast.Ident).Name] = kv.Value
	}
	sig, ok := info.TypeOf(fn).(*types.Signature)
	obj, named := callee(info.Uses, &ast.CallExpr{Fun: fn}).(*types.Func)
	if !ok || !named {
		wrong(fn, "the first argument must be the name of a function")
	}

	// Ranges, in the order of the parameters.
	names := r.parameters(fn, obj, sig)
	given := r.entriesOf(parts["Inputs"], "Inputs")
	for _, k := range slices.Sorted(maps.Keys(given)) {
		if !slices.Contains(names, k) {
			wrong(given[k], "`%s` has no parameter called `%s`. Its parameters are: %s", label, k, strings.Join(names, ", "))
		}
	}
	for _, n := range names {
		if given[n] == nil {
			wrong(call, "there is no range for `%s`", n)
		}
	}

	// The contract's own code: ranges can be narrower than types.
	own := &entry{name: id + "$call", notes: map[string]bool{}}
	b := r.body(r.pkg.info, own, call, nil)
	inputs := []any{}
	var domains []domain
	longest := 0
	var en *entry
	var ts []*T
	// A method of an embedded struct takes only that part.
	var part []int
	whole, _ := name(fn)
	if sel, ok := whole.(*ast.SelectorExpr); ok && info.Selections[sel] != nil {
		part = info.Selections[sel].Index()
		part = part[:len(part)-1]
	}
	failed := catch(call, func() {
		for v := range sig.Params().Variables() {
			ts = append(ts, b.typ(v.Type(), fn))
		}
		en = r.function(obj, r.instance(b, fn, obj, sig), fn)
		if en.failed != nil {
			panic(*en.failed)
		}
		if b.typ(sig.Results(), fn).has(kFunc) || slices.ContainsFunc(ts, func(t *T) bool { return t.has(kFunc) }) {
			b.refuse(fn, "a function that takes or gives a function can't have a contract yet. Write one for a function that calls it")
		}
		if sel, ok := whole.(*ast.SelectorExpr); ok {
			r.sameMethod(info, sel)
		}
		if parts["MayPanic"] != nil && en.any(func(c *entry) bool { return slices.ContainsFunc(c.open, mayNotEnd) }) {
			b.refuse(fn, "Go leaves open whether a panic or a call that may not end comes first in this function. Give the call's result a name first")
		}
	})
	if en != nil && en.failed == nil && len(ts) == len(names) {
		for i, n := range names {
			d := r.domain(given[n], sig.Params().At(i).Type(), ts[i])
			domains = append(domains, d)
			inputs = append(inputs, []any{n, d.vir})
			longest = max(longest, d.longest)
		}
	}
	if failed == nil {
		own.calls = append(own.calls, en)
		own.result = en.result
		failed = catch(call, func() {
			args := []E{}
			for i, d := range domains {
				p := b.fresh(names[i])
				own.params = append(own.params, param{p, nil})
				args = append(args, r.widen(variable(p), d, ts[i], given[names[i]]))
			}
			if len(part) > 0 {
				args[0] = b.path(value{e: args[0], t: ts[0]}, part).e
			}
			fnFile, fnLine := r.place(r.decls[obj.Origin()].fn.Pos())
			// The solver has far less to do if each call has texts that are known.
			var each func(i, calls int, args []E) E
			each = func(i, calls int, args []E) E {
				if i == len(args) {
					return E{"return": E{"call": en.name, "args": args}, "line": fnLine}
				}
				n := len(domains[i].names)
				if ts[i].k != kText || n == 0 || calls*n > 16 {
					return each(i+1, calls, args)
				}
				var out E
				for _, s := range domains[i].names {
					args := slices.Clone(args)
					args[i] = r.written(s)
					next := each(i+1, calls*n, args)
					if out != nil {
						next = E{"if": E{"is": s, "of": variable(own.params[i].name)}, "then": []E{next}, "else": []E{out}, "line": fnLine}
					}
					out = next
				}
				return out
			}
			r.wrapper(own, domains, fnFile, fnLine, []E{each(0, 1, args)})
		})
	}
	if failed != nil {
		r.refused(own.name, failed)
	}

	entries := []*entry{own}
	own.wantsTexts = failed.wantsTexts()
	rule := func(group, name string, e ast.Expr, results bool) E {
		vir := fmt.Sprintf("%s$%s$%s", id, group, name)
		lit, ok := ast.Unparen(e).(*ast.FuncLit)
		if !ok {
			wrong(e, "write this rule in place, as a function literal")
		}
		r.checkRule(lit, sig, names, results)
		rn := &entry{name: vir, notes: map[string]bool{}, result: tBool}
		entries = append(entries, rn)
		why := failed
		if why == nil {
			why = catch(lit, func() { r.rule(rn, lit, sig, domains, ts, en.result, results) })
		}
		if why != nil {
			rn.wantsTexts = why.wantsTexts()
			r.refused(vir, why)
		}
		var shown ast.Node = lit
		if len(lit.Body.List) == 1 {
			if ret, ok := lit.Body.List[0].(*ast.ReturnStmt); ok && len(ret.Results) == 1 {
				shown = ret.Results[0]
			}
		}
		at, end := r.fset.Position(shown.Pos()).Offset, r.fset.Position(shown.End()).Offset
		out := E{"name": name, "function": vir, "text": string(bytes.Join(bytes.Fields(pr.src[at:end]), []byte(" ")))}
		if uses, own := r.borrowed(r.pkg, lit, true); len(uses) > 0 {
			out["uses"], out["own"] = uses, own
		}
		return out
	}
	group := func(part string, results bool) []E {
		out := []E{}
		if parts[part] != nil {
			rules := r.entriesOf(parts[part], part)
			for _, n := range r.order(parts[part]) {
				out = append(out, rule(part, n, rules[n], results))
			}
		}
		return out
	}
	requires, ensures := group("Requires", false), group("Ensures", true)
	if len(ensures) == 0 && parts["MayPanic"] == nil && parts["Ensures"] != nil {
		wrong(parts["Ensures"], "`Ensures` is empty, so there is nothing to promise")
	}
	var mayFail any
	if parts["MayPanic"] != nil {
		mayFail = rule("MayPanic", "MayPanic", parts["MayPanic"], false)
	}
	r.callFuncs(file, line)
	if !r.texts && slices.ContainsFunc(entries, func(e *entry) bool { return e.any(func(c *entry) bool { return c.wantsTexts }) }) {
		// All that was made for this contract goes away again.
		r.functions, r.refusals, r.helpers = r.functions[:functions], r.refusals[:refusals], helpers
		for fn, made := range r.done {
			r.done[fn] = slices.DeleteFunc(made, func(en *entry) bool { return en.round == r.round })
		}
		r.ids[first]--
		r.texts = true
		defer func() { r.texts = false }()
		r.contract(call, pr)
		return
	}
	// A person approves what the contract itself says. All else can change with the code or the computer.
	notes, says := map[string]bool{}, map[string]bool{}
	for _, e := range entries {
		e.all(func(c *entry) { maps.Copy(notes, c.notes) })
		maps.Copy(says, e.notes)
	}
	r.about(notes, r.uses(r.pkg, call))
	trusted, here := []string{}, []string{}
	for _, n := range slices.Sorted(maps.Keys(notes)) {
		if says[n] {
			trusted = append(trusted, n)
		} else {
			here = append(here, n)
		}
	}
	r.out.contracts = append(r.out.contracts, E{
		"id": id, "function": own.name, "label": label, "target": obj.FullName(), "file": file, "line": line,
		"inputs": inputs, "requires": requires, "ensures": ensures, "may_fail": mayFail,
		"unroll":     r.number(parts["Unroll"], max(16, int64(longest)), "Unroll"),
		"timeout_ms": r.number(parts["Timeout"], int64(10*time.Second), "Timeout") / int64(time.Millisecond),
		"trusted":    trusted,
		"here":       here,
	})
	if parts["Inputs"] != nil {
		if uses, own := r.borrowed(r.pkg, parts["Inputs"], true); len(uses) > 0 {
			made := r.out.contracts[len(r.out.contracts)-1]
			made["uses"], made["own"] = uses, own
		}
	}
	r.entries[id] = holdsup.Entry{File: pr.name, First: r.fset.Position(call.Pos()).Line, Last: r.fset.Position(call.End()).Line, Inputs: names, Texts: r.texts}
}

// wrapper writes a function that takes the contract's ranges instead of Go types.
func (r *reader) wrapper(en *entry, domains []domain, file string, line int, code []E) {
	params := []any{}
	for i, p := range en.params {
		t := any(nil)
		if n := i - (len(en.params) - len(domains)); n >= 0 {
			t = domains[n].t
		} else {
			t = r.vir(p.t)
		}
		params = append(params, []any{p.name, t})
	}
	r.functions = append(r.functions, E{"name": en.name, "file": file, "line": line, "params": params, "result": r.vir(en.result), "body": code})
}

func (r *reader) number(e ast.Expr, otherwise int64, name string) int64 {
	if e == nil {
		return otherwise
	}
	v := r.pkg.info.Types[e].Value
	n, ok := int64(0), false
	if v != nil {
		n, ok = constant.Int64Val(constant.ToInt(v))
	}
	if !ok || n <= 0 {
		wrong(e, "`%s` must be a constant above zero", name)
	}
	return n
}

// instance gives the type arguments of the function that a contract is about.
func (r *reader) instance(b *body, fn ast.Expr, obj *types.Func, sig *types.Signature) []types.Type {
	own := b.typeArgs(fn, fn)
	if recv := obj.Signature().Recv(); recv != nil {
		if _, pointer := types.Unalias(recv.Type()).(*types.Pointer); pointer {
			b.refuse(fn, "`%s` has a pointer receiver, which is not supported yet", obj.Name())
		}
		return append(b.receiverArgs(obj, fn), own...)
	}
	return own
}

// parameters are the names that a contract uses for a function's inputs.
func (r *reader) parameters(fn ast.Expr, obj *types.Func, sig *types.Signature) []string {
	origin := obj.Signature()
	vars := slices.Collect(origin.Params().Variables())
	if origin.Recv() != nil {
		if sig.Params().Len() != len(vars)+1 {
			wrong(fn, "write a method as `Type.%s`", obj.Name())
		}
		vars = append([]*types.Var{origin.Recv()}, vars...)
	}
	out := []string{}
	for _, v := range vars {
		if v.Name() == "" || v.Name() == "_" {
			wrong(fn, "`%s` has a parameter without a name, so a contract can't give it a range", obj.Name())
		}
		out = append(out, v.Name())
	}
	return out
}

// checkRule makes sure that a rule takes the results and the inputs. Go can't check that, because a rule can have any type.
func (r *reader) checkRule(lit *ast.FuncLit, sig *types.Signature, names []string, results bool) {
	got := r.pkg.info.TypeOf(lit).(*types.Signature)
	var want []*types.Var
	if results {
		want = slices.Collect(sig.Results().Variables())
	}
	want = append(want, slices.Collect(sig.Params().Variables())...)
	ok := got.Params().Len() == len(want) && !got.Variadic() && got.Results().Len() == 1 && types.Identical(got.Results().At(0).Type(), types.Typ[types.Bool])
	for i := 0; ok && i < len(want); i++ {
		ok = types.Identical(got.Params().At(i).Type(), want[i].Type())
	}
	if ok {
		// The names of inputs are part of what a person reads, so they can't be swapped.
		for i, n := range names {
			have := got.Params().At(len(want) - len(names) + i).Name()
			if have != n && have != "_" && have != "" {
				wrong(lit, "this rule calls the input `%s` by another name, `%s`", n, have)
			}
		}
		return
	}
	var text []string
	for i, v := range want {
		n := "result"
		if k := i - (len(want) - len(names)); k >= 0 {
			n = names[k]
		} else if sig.Results().Len() > 1 {
			n = fmt.Sprintf("result%d", i+1)
		}
		text = append(text, n+" "+types.TypeString(v.Type(), types.RelativeTo(r.pkg.types)))
	}
	wrong(lit, "this rule must be written as `func(%s) bool`", strings.Join(text, ", "))
}

func (r *reader) rule(rn *entry, lit *ast.FuncLit, sig *types.Signature, domains []domain, ts []*T, result *T, results bool) {
	b := r.body(r.pkg.info, rn, lit, nil)
	vars := slices.Collect(r.pkg.info.TypeOf(lit).(*types.Signature).Params().Variables())
	var out []E
	if results {
		all := b.fresh("result")
		rn.params = append(rn.params, param{all, result})
		for i := range sig.Results().Len() {
			v := value{e: variable(all), t: result}
			if result.k == kTuple {
				v = b.path(v, []int{i})
			}
			out = append(out, b.declare(vars[i], v.t, v.e, false))
		}
		vars = vars[sig.Results().Len():]
	}
	for i, v := range vars {
		p := b.fresh("in")
		rn.params = append(rn.params, param{p, nil})
		out = append(out, b.declare(v, ts[i], r.widen(variable(p), domains[i], ts[i], lit), false))
	}
	out = append(out, b.inside(r.pkg.info.TypeOf(lit).(*types.Signature), lit.Body)...)
	file, line := r.place(lit.Pos())
	r.wrapper(rn, domains, file, line, out)
}

// Ranges

type domain struct {
	vir, t  any // as in a contract, and the type of its values
	names   []string
	parts   []domain // of a struct, or the one of a list's items
	longest int
}

// origin follows a name to the range it was declared with.
func (r *reader) origin(e ast.Expr) ast.Expr {
	for range 20 {
		id, ok := ast.Unparen(e).(*ast.Ident)
		if !ok {
			break
		}
		obj := r.pkg.info.Uses[id]
		r.read[id], r.followed[obj] = true, true
		var next ast.Expr
		for _, pr := range r.pkg.proofs {
			for _, d := range pr.file.Decls {
				if g, ok := d.(*ast.GenDecl); ok && g.Tok == token.VAR {
					for _, s := range g.Specs {
						s := s.(*ast.ValueSpec)
						for i, n := range s.Names {
							if r.pkg.info.Defs[n] == obj && len(s.Values) == len(s.Names) {
								next = s.Values[i]
							}
						}
					}
				}
			}
		}
		if next == nil {
			break
		}
		e = next
	}
	return ast.Unparen(e)
}

// entriesOf reads a map literal such as `holdsup.Inputs{...}`.
func (r *reader) entriesOf(e ast.Expr, name string) map[string]ast.Expr {
	out := map[string]ast.Expr{}
	if e == nil {
		return out
	}
	lit, ok := r.origin(e).(*ast.CompositeLit)
	if !ok {
		wrong(e, "write this in place, as `holdsup.%s{...}`", name)
	}
	for _, x := range lit.Elts {
		kv := x.(*ast.KeyValueExpr)
		v := r.pkg.info.Types[kv.Key].Value
		if v == nil {
			wrong(kv, "this name must be a constant")
		}
		s := constant.StringVal(v)
		if !utf8.ValidString(s) {
			wrong(kv, notText, s)
		}
		out[s] = kv.Value
	}
	return out
}

// order gives the names of a map literal as they are written.
func (r *reader) order(e ast.Expr) []string {
	var out []string
	for _, x := range r.origin(e).(*ast.CompositeLit).Elts {
		out = append(out, constant.StringVal(r.pkg.info.Types[x.(*ast.KeyValueExpr).Key].Value))
	}
	return out
}

// anyText reads `holdsup.Texts{...}`, every string up to a length.
func (r *reader) anyText(at ast.Expr, lit *ast.CompositeLit) domain {
	limits := map[string]int64{"Max": -1, "Last": 0xFF}
	for _, x := range lit.Elts {
		kv, ok := x.(*ast.KeyValueExpr)
		if !ok {
			wrong(x, "write the name of each limit, as in `holdsup.Texts{Max: 20}`")
		}
		v := r.pkg.info.Types[kv.Value].Value
		if v == nil {
			wrong(kv.Value, "this must be a constant")
		}
		name := kv.Key.(*ast.Ident).Name
		n, ok := constant.Int64Val(constant.ToInt(v))
		if letter := name == "First" || name == "Last"; letter && (n < 0 || n > 0x7F) {
			wrong(kv.Value, "`First` and `Last` can only be ASCII, up to '\\x7f', because any other character has several bytes. Without them, every string is allowed, and `Requires` can say more")
		} else if !letter && (!ok || n < 0 || n > 1000) {
			wrong(kv.Value, "sizes must be whole numbers from 0 to 1000")
		}
		if name == "Last" && n == 0 {
			wrong(kv.Value, "in Go, `Last: 0` is the same as no `Last` at all, so leave it out, or say in `Requires` which strings are allowed")
		}
		limits[name] = n
	}
	if limits["First"] > limits["Last"] {
		wrong(at, "`First` comes after `Last`, so no character would be allowed")
	}
	most := limits["Max"]
	if most < 0 {
		wrong(at, "a string needs a largest length in bytes: `holdsup.Texts{Max: 20}`")
	}
	return domain{
		vir:     E{"array_of": E{"int_range": []string{fmt.Sprint(limits["First"]), fmt.Sprint(limits["Last"])}}, "min": limits["Min"], "max": most, "text": "utf-8"},
		t:       E{"array": E{"elem": "int", "max": most, "text": "utf-8"}},
		longest: int(most),
	}
}

func (r *reader) domain(at ast.Expr, goType types.Type, t *T) domain {
	from := r.origin(at)
	call, ok := from.(*ast.CallExpr)
	kind := ""
	for _, k := range []string{"Any", "Int", "Uint", "Float", "Whole", "OneOf", "Slice", "Array", "Struct"} {
		if ok && isLibrary(callee(r.pkg.info.Uses, call), k) {
			kind = k
		}
	}
	lit, _ := from.(*ast.CompositeLit)
	if named, is := types.Unalias(r.pkg.info.TypeOf(from)).(*types.Named); is && lit != nil && isLibrary(named.Obj(), "Texts") {
		kind = "Texts"
	}
	if kind == "" {
		wrong(at, "use a range from holdsup here, such as `holdsup.Int(0, 100)`")
	}
	fit := func(ok bool) {
		if !ok {
			wrong(at, "`holdsup.%s` is not a range for `%s`", kind, types.TypeString(goType, types.RelativeTo(r.pkg.types)))
		}
	}
	number := func(i int) constant.Value {
		v := r.pkg.info.Types[call.Args[i]].Value
		if v == nil {
			wrong(call.Args[i], "this must be a constant")
		}
		return v
	}
	size := func(i int) int {
		n, ok := constant.Int64Val(constant.ToInt(number(i)))
		if !ok || n < 0 || n > 1000 {
			wrong(call.Args[i], "sizes must be whole numbers from 0 to 1000")
		}
		return int(n)
	}
	plain := func(vir any) domain { return domain{vir: vir, t: r.vir(t)} }
	list := func(item domain, least, most int) domain {
		return domain{vir: E{"array_of": item.vir, "min": least, "max": most}, t: E{"array": E{"elem": item.t, "max": most}}, parts: []domain{item}, longest: max(most, item.longest)}
	}
	elem := func() types.Type {
		switch u := under(goType).(type) {
		case *types.Slice:
			return u.Elem()
		case *types.Array:
			return u.Elem()
		}
		return nil
	}
	record := func(get func(i int, name string) domain) domain {
		out := domain{}
		fields, ts := []any{}, []any{}
		for i, f := range t.fields {
			d := get(i, f.name)
			fields, ts = append(fields, []any{f.name, d.vir}), append(ts, []any{f.name, d.t})
			out.parts, out.longest = append(out.parts, d), max(out.longest, d.longest)
		}
		out.vir, out.t = E{"record_of": fields}, E{"record": ts}
		return out
	}
	switch kind {
	case "Any":
		return r.everything(at, t)
	case "Texts":
		fit(t.k == kString || t.k == kText)
		return r.anyText(at, lit)
	case "Int", "Uint":
		fit(t.k == kInt)
		lo, hi := constant.ToInt(number(0)), constant.ToInt(number(1))
		least, most := bounds(t)
		if constant.Compare(lo, token.LSS, least) || constant.Compare(most, token.LSS, hi) {
			wrong(at, "this range does not fit `%s`", types.TypeString(goType, types.RelativeTo(r.pkg.types)))
		}
		return plain(E{"bv_range": []string{lo.ExactString(), hi.ExactString()}, "bits": t.bits, "signed": t.signed})
	case "Whole":
		fit(t.k == kFloat)
		lo, hi := constant.ToInt(number(0)), constant.ToInt(number(1))
		for i, v := range []constant.Value{lo, hi} {
			if n, _ := constant.Int64Val(v); n < -1<<53 || n > 1<<53 {
				wrong(call.Args[i], "`holdsup.Whole` needs bounds no larger than 2^53")
			}
		}
		return plain(E{"f64_whole": []string{lo.ExactString(), hi.ExactString()}})
	case "Float":
		fit(t.k == kFloat)
		bits := func(i int) string {
			x, _ := constant.Float64Val(constant.ToFloat(number(i)))
			return fmt.Sprintf("0x%016x", math.Float64bits(x))
		}
		return plain(E{"f64_range": []string{bits(0), bits(1)}})
	case "OneOf":
		fit(t.k == kString || t.k == kText)
		if len(call.Args) == 0 || call.Ellipsis.IsValid() {
			wrong(at, "`holdsup.OneOf` takes one or more strings, written out")
		}
		var names []string
		for i := range call.Args {
			s := constant.StringVal(number(i))
			if !utf8.ValidString(s) {
				wrong(call.Args[i], notText, s)
			}
			if !slices.Contains(names, s) {
				names = append(names, s)
			}
			if !r.texts {
				r.strings.add(s)
			}
		}
		slices.Sort(names)
		of := []any{}
		for _, n := range names {
			of = append(of, []any{n, E{"unit_any": true}})
		}
		return domain{vir: E{"union_of": of}, t: E{"union": units(names)}, names: names}
	case "Slice":
		fit(t.k == kSlice)
		return list(r.domain(call.Args[0], elem(), t.of), size(1), size(2))
	case "Array":
		fit(t.k == kArray)
		return list(r.domain(call.Args[0], elem(), t.of), t.n, t.n)
	}
	fit(t.k == kStruct)
	given := r.entriesOf(call.Args[0], "Fields")
	for _, k := range slices.Sorted(maps.Keys(given)) {
		if !slices.ContainsFunc(t.fields, func(f field) bool { return f.name == k }) {
			wrong(given[k], "`%s` has no field called `%s`", types.TypeString(goType, types.RelativeTo(r.pkg.types)), k)
		}
	}
	return record(func(i int, name string) domain {
		if given[name] == nil {
			wrong(at, "there is no range for the field `%s`", name)
		}
		return r.domain(given[name], under(goType).(*types.Struct).Field(i).Type(), t.fields[i].t)
	})
}

func bounds(t *T) (constant.Value, constant.Value) {
	one := constant.MakeInt64(1)
	power := func(n int) constant.Value { return constant.Shift(one, token.SHL, uint(n)) }
	if t.signed {
		return constant.UnaryOp(token.SUB, power(t.bits-1), 0), constant.BinaryOp(power(t.bits-1), token.SUB, one)
	}
	return constant.MakeInt64(0), constant.BinaryOp(power(t.bits), token.SUB, one)
}

// everything is the range `holdsup.Any()`.
func (r *reader) everything(at ast.Expr, t *T) domain {
	out := domain{t: r.vir(t)}
	switch t.k {
	case kBool:
		out.vir = E{"bool_any": true}
	case kInt:
		lo, hi := bounds(t)
		out.vir = E{"bv_range": []string{lo.ExactString(), hi.ExactString()}, "bits": t.bits, "signed": t.signed}
	case kFloat:
		out.vir = E{"f64_any": true}
	case kArray:
		item := r.everything(at, t.of)
		out = domain{vir: E{"array_of": item.vir, "min": t.n, "max": t.n}, t: out.t, parts: []domain{item}, longest: t.n}
	case kStruct:
		fields := []any{}
		for _, f := range t.fields {
			d := r.everything(at, f.t)
			fields = append(fields, []any{f.name, d.vir})
			out.parts, out.longest = append(out.parts, d), max(out.longest, d.longest)
		}
		out.vir = E{"record_of": fields}
	case kString, kText:
		wrong(at, "a string needs a largest length in bytes, `holdsup.Texts{Max: 20}`, or a list of values, `holdsup.OneOf(...)`")
	case kSlice:
		wrong(at, "a slice needs a largest length: `holdsup.Slice(item, min, max)`")
	default:
		wrong(at, "this type can't be an input")
	}
	return out
}

func (d domain) oneOf() bool { return d.names != nil || slices.ContainsFunc(d.parts, domain.oneOf) }

// widen turns a value from a range into one of the Go type. They only differ in which strings are possible.
func (r *reader) widen(e E, d domain, t *T, at ast.Node) E {
	if !t.has(kString) && !t.has(kText) {
		return e
	}
	if !d.oneOf() {
		if !r.texts {
			panic(refusal{at.Pos(), needsTexts})
		}
		return e
	}
	switch t.k {
	case kString, kText:
		str := r.str
		if t.k == kText {
			str = r.written
		}
		return r.share(e, func(e E) E {
			return byString(d.names, e, str)
		})
	case kStruct:
		return r.share(e, func(e E) E {
			fields := []any{}
			for i, f := range t.fields {
				fields = append(fields, []any{f.name, r.widen(E{"field": f.name, "of": e}, d.parts[i], f.t, at)})
			}
			return E{"record": fields}
		})
	}
	panic(refusal{at.Pos(), "a list of strings can only be an input with `holdsup.Texts`, not with `holdsup.OneOf`"})
}
