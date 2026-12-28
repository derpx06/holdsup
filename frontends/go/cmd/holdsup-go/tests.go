package main

import (
	"bytes"
	"fmt"
	"go/ast"
	"go/build/constraint"
	"go/parser"
	"go/token"
	"go/types"
	"maps"
	"os"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
)

// The `_test.go` files of a package are a part of it when `go test` builds it. They can give its code another meaning:
// a declaration can hide one of Go's own names, such as `max`, and a new method can hide another one, or be called when something is printed.
// Whatever else they do, such as changing a variable in `init`, is looked for where that matters.

// tests is what the test files of a package declare that can do this. Each name comes with its file.
type tests struct {
	hides   map[string]string
	methods map[string]map[types.Object]string
	// Types with a method from a test file.
	typed map[types.Object]string
	// What is wrong with the declarations outside of functions, once somebody has looked.
	other  *refusal
	looked bool
}

func (p *project) tests(q *pkg) *tests {
	if q.tests != nil {
		return q.tests
	}
	t := &tests{hides: map[string]string{}, methods: map[string]map[types.Object]string{}, typed: map[types.Object]string{}}
	q.tests = t
	l := p.listed[q.path]
	if l.Standard || q.types == nil {
		return t
	}
	aliases := map[string]ast.Expr{}
	var fns []*ast.FuncDecl
	for _, name := range l.TestGoFiles {
		// Go can't build a test from a file with a mistake.
		f, _ := parser.ParseFile(p.fset, filepath.Join(l.Dir, name), nil, parser.SkipObjectResolution)
		if f == nil {
			continue
		}
		declare := func(id *ast.Ident) {
			if types.Universe.Lookup(id.Name) != nil {
				t.hides[id.Name] = name
			}
		}
		for _, d := range f.Decls {
			switch d := d.(type) {
			case *ast.FuncDecl:
				if d.Recv != nil {
					fns = append(fns, d)
				} else {
					declare(d.Name)
				}
			case *ast.GenDecl:
				for _, s := range d.Specs {
					switch s := s.(type) {
					case *ast.TypeSpec:
						declare(s.Name)
						if s.Assign.IsValid() {
							aliases[s.Name.Name] = s.Type
						}
					case *ast.ValueSpec:
						for _, id := range s.Names {
							declare(id)
						}
					}
				}
			}
		}
	}
	for _, fn := range fns {
		var id *ast.Ident
		// Aliases never lead in circles in code that Go accepts.
		for e, i := fn.Recv.List[0].Type, 0; e != nil && i < 100; i++ {
			if star, ok := ast.Unparen(e).(*ast.StarExpr); ok {
				e = star.X
				continue
			}
			if _, id = name(e); id == nil {
				break
			}
			e = aliases[id.Name]
		}
		if id == nil {
			continue
		}
		obj := q.types.Scope().Lookup(id.Name)
		if obj == nil {
			continue // a type of the test itself
		}
		if named, ok := types.Unalias(obj.Type()).(*types.Named); ok {
			obj = named.Obj()
		}
		if t.methods[fn.Name.Name] == nil {
			t.methods[fn.Name.Name] = map[types.Object]string{}
		}
		t.typed[obj] = filepath.Base(p.fset.Position(fn.Pos()).Filename)
		t.methods[fn.Name.Name][obj] = t.typed[obj]
	}
	return t
}

const other = "`go test` runs something else than this: "

// sameInTests refuses a function that means something else in the program that `go test` builds.
func (lw *lowerer) sameInTests(d *decl) {
	q := d.pkg
	at := func(f *ast.File) bool { return f.FileStart <= d.fn.Pos() && d.fn.Pos() <= f.FileEnd }
	if slices.ContainsFunc(q.proofs, func(pr *proof) bool { return at(pr.file) }) {
		return // Go never builds a proof file into a test.
	}
	t := lw.tests(q)
	look := func(root ast.Node) {
		ast.Inspect(root, func(n ast.Node) bool {
			switch n := n.(type) {
			case *ast.Ident:
				if file := t.hides[n.Name]; file != "" && q.info.Uses[n] != nil && q.info.Uses[n].Parent() == types.Universe {
					panic(refusal{n.Pos(), fmt.Sprintf(other+"%s has a `%s` of its own. Give that another name", file, n.Name)})
				}
			case *ast.SelectorExpr:
				lw.sameMethod(q.info, n)
			}
			return true
		})
	}
	// The types, constants and variables of the whole package count for each of its functions.
	if !t.looked {
		t.looked = true
		for _, f := range q.files {
			if slices.ContainsFunc(q.proofs, func(pr *proof) bool { return pr.file == f }) {
				continue
			}
			for _, g := range f.Decls {
				if _, ok := g.(*ast.GenDecl); ok && t.other == nil {
					t.other = catch(g, func() { look(g) })
				}
			}
		}
	}
	if t.other != nil {
		panic(*t.other)
	}
	look(d.fn)
}

// sameMethod refuses a field or method that a test file hides with a method of its own. The tests of a package can also use the packages that need it.
func (p *project) sameMethod(info *types.Info, e *ast.SelectorExpr) {
	s := info.Selections[e]
	if s == nil {
		return
	}
	for _, q := range p.pkgs {
		for obj, file := range p.tests(q).methods[e.Sel.Name] {
			if embeds(s.Recv(), obj, nil) {
				panic(refusal{e.Pos(), fmt.Sprintf(other+"%s gives `%s` a method `%s`. Give that another name", file, obj.Name(), e.Sel.Name)})
			}
		}
	}
}

// embeds says whether a type is the one with this name, or gets fields and methods from it.
func embeds(t types.Type, name types.Object, above []types.Type) bool {
	if p, ok := types.Unalias(t).(*types.Pointer); ok {
		t = p.Elem()
	}
	if named, ok := types.Unalias(t).(*types.Named); ok && named.Obj() == name {
		return true
	}
	s, ok := types.Unalias(t).Underlying().(*types.Struct)
	if !ok || slices.Contains(above, t) {
		return false
	}
	for f := range s.Fields() {
		if f.Embedded() && embeds(f.Type(), name, append(above, t)) {
			return true
		}
	}
	return false
}

// methodless says whether neither the type nor a pointer to it has methods. A test file can add some.
func (b *body) methodless(e ast.Expr) bool {
	t := b.info.TypeOf(e)
	known(t)
	if named, ok := types.Unalias(t).(*types.Named); ok && named.Obj().Pkg() != nil {
		if q := b.pkgs[named.Obj().Pkg().Path()]; q != nil && b.tests(q).typed[named.Obj()] != "" {
			b.refuse(e, other+"%s gives `%s` a method, which can print it in another way. Declare that outside of the test", b.tests(q).typed[named.Obj()], named.Obj().Name())
		}
	}
	return types.NewMethodSet(types.NewPointer(t)).Len() == 0
}

// dropped finds files that look as if they were checked, but aren't: contracts next to a proof file, and tests of them there or in a folder above.
func (p *project) dropped() []E {
	out := []E{}
	folders := map[string]bool{}
	for _, pr := range p.proofs {
		folders[filepath.Dir(pr.path)] = true
	}
	for _, dir := range slices.Collect(maps.Keys(folders)) {
		for up := dir; up != p.dir && up != filepath.Dir(up); {
			up = filepath.Dir(up)
			folders[up] = folders[up]
		}
	}
	for dir, own := range folders {
		files, _ := os.ReadDir(dir)
		for _, f := range files {
			path := filepath.Join(dir, f.Name())
			// Go never reads names like these.
			if !strings.HasSuffix(path, ".go") || f.Name()[0] == '.' || f.Name()[0] == '_' {
				continue
			}
			src, err := os.ReadFile(path)
			if err != nil || !bytes.Contains(src, []byte("holdsup")) {
				continue
			}
			fset := token.NewFileSet()
			g, _ := parser.ParseFile(fset, path, src, parser.ImportsOnly|parser.ParseComments)
			if g == nil {
				continue
			}
			for _, i := range g.Imports {
				why := ""
				switch to, _ := strconv.Unquote(i.Path.Value); {
				case (to == public || to == "holdsup") && own && bytes.Contains(src, []byte("Contract")) && !strings.HasSuffix(path, ending):
					why = "this file imports holdsup, but no contract in it is checked, because its name doesn't end with `" + ending + "`"
				case to == public+"/holdsuptest" && tagged(g):
					why = "`go test` doesn't run what is in this file, because of its build tag `holdsup`. Only files with contracts need that. Take it out, or move the test to a file without it"
				default:
					continue
				}
				out = append(out, E{"file": path, "line": fset.Position(i.Pos()).Line, "message": why})
			}
		}
	}
	// A package with C isn't read from its source, so a contract that a helper there declares would go unread.
	for _, l := range p.listed {
		if l.Standard || l.Module == nil || !l.Module.Main || len(l.CgoFiles) == 0 || folders[l.Dir] {
			continue
		}
		for _, name := range slices.Concat(l.GoFiles, l.CgoFiles) {
			path := filepath.Join(l.Dir, name)
			src, err := os.ReadFile(path)
			if err != nil || !bytes.Contains(src, []byte("Contract")) {
				continue
			}
			fset := token.NewFileSet()
			g, _ := parser.ParseFile(fset, path, src, parser.ImportsOnly)
			if g == nil {
				continue
			}
			for _, i := range g.Imports {
				if to, _ := strconv.Unquote(i.Path.Value); to == public || to == "holdsup" {
					out = append(out, E{"file": path, "line": fset.Position(i.Pos()).Line, "message": "this package uses C, and holdsup can't read a contract that is declared there, so none of it is checked: declare it in a file `*" + ending + "`"})
				}
			}
		}
	}
	return out
}

// tagged says whether a file is only built with the tag `holdsup`.
func tagged(f *ast.File) bool {
	for _, g := range f.Comments {
		for _, c := range g.List {
			if x, err := constraint.Parse(c.Text); err == nil && c.Pos() < f.Package && !x.Eval(func(tag string) bool { return tag != "holdsup" }) {
				return true
			}
		}
	}
	return false
}
