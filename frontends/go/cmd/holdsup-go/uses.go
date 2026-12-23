package main

import (
	"go/ast"
	"go/build/constraint"
	"go/parser"
	"go/token"
	"go/types"
	"os"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
)

// What a proof needs to know about the build: the versions of other modules, and the settings that decide which files a package has.

// declared is where the code of a package gives something its name.
type declared struct {
	pkg  *pkg
	node ast.Node
}

// uses finds the packages with anything that some code reaches by name.
func (p *project) uses(q *pkg, code ast.Node) map[string]bool {
	if p.nodes == nil {
		p.nodes = map[types.Object]declared{}
		for _, q := range p.pkgs {
			for _, f := range q.files {
				for _, d := range f.Decls {
					switch d := d.(type) {
					case *ast.FuncDecl:
						p.nodes[q.info.Defs[d.Name]] = declared{q, d}
					case *ast.GenDecl:
						for _, s := range d.Specs {
							switch s := s.(type) {
							case *ast.TypeSpec:
								p.nodes[q.info.Defs[s.Name]] = declared{q, s}
							case *ast.ValueSpec:
								for _, id := range s.Names {
									p.nodes[q.info.Defs[id]] = declared{q, s}
									if d.Tok == token.CONST {
										p.nodes[q.info.Defs[id]] = declared{q, d} // Its value can stand further up.
									}
								}
							}
						}
					}
				}
			}
		}
	}
	out := map[string]bool{q.path: true}
	// Of a package that uses C, only the types are known. So anything that it needs counts.
	var all func(path string)
	all = func(path string) {
		if l := p.listed[path]; l != nil && !l.Standard && !out[path] {
			out[path] = true
			for _, to := range l.Imports {
				all(to)
			}
		}
	}
	seen := map[ast.Node]bool{}
	var walk func(q *pkg, code ast.Node)
	walk = func(q *pkg, code ast.Node) {
		if seen[code] {
			return
		}
		seen[code] = true
		ast.Inspect(code, func(n ast.Node) bool {
			id, ok := n.(*ast.Ident)
			if !ok {
				return true
			}
			obj := q.info.Uses[id]
			switch o := obj.(type) {
			case *types.Func:
				obj = o.Origin()
			case *types.Var:
				obj = o.Origin()
			}
			if obj == nil || obj.Pkg() == nil {
				return true
			}
			if p.pkgs[obj.Pkg().Path()] == nil {
				all(obj.Pkg().Path())
			} else {
				out[obj.Pkg().Path()] = true
			}
			if d, ok := p.nodes[obj]; ok {
				walk(d.pkg, d.node)
			}
			return true
		})
	}
	walk(q, code)
	return out
}

// about notes how the packages that a contract needs are built.
func (p *project) about(notes map[string]bool, used map[string]bool) {
	tags := map[string]bool{}
	workspace := p.env.GOWORK != "" && p.env.GOWORK != "off"
	for path := range used {
		l := p.listed[path]
		if l == nil || l.Standard || path == "holdsup" {
			continue
		}
		for t := range l.buildTags() {
			tags[t] = true
		}
		m := l.Module
		if m == nil || m.Main && sameDir(m.Dir, p.dir) {
			continue
		}
		is, from := m.Version, m.Replace
		if from != nil {
			is = strings.TrimSpace(from.Path + " " + from.Version)
		}
		if m.Main {
			is, _ = filepath.Rel(p.dir, m.Dir)
			is = filepath.ToSlash(is)
		}
		text := m.Path + " is " + is
		if workspace {
			text += ", with go.work"
		}
		notes[text] = false
	}
	notes[p.builtFor(tags)] = false
}

// fromGo are the tags that Go sets by itself, and `ignore`, which by custom nobody sets.
var fromGo = strings.Fields(`aix android darwin dragonfly freebsd hurd illumos ios js linux nacl netbsd openbsd plan9 solaris unix wasip1 windows zos
	386 amd64 amd64p32 arm arm64 arm64be armbe loong64 mips mips64 mips64le mips64p32 mips64p32le mipsle ppc ppc64 ppc64le riscv riscv64 s390 s390x sparc sparc64 wasm
	asan cgo gc gccgo ignore msan race`)

// builtFor names what decides which files a package has, and what `runtime.GOOS` is.
func (p *project) builtFor(tags map[string]bool) string {
	out := "the code is built for " + p.env.GOOS + "/" + p.env.GOARCH
	on := map[string]bool{"cgo": p.env.CGO_ENABLED == "1"}
	given := ""
	for _, f := range words(p.env.GOFLAGS) {
		name, value, some := strings.Cut(strings.TrimLeft(f, "-"), "=")
		if yes, err := strconv.ParseBool(value); err == nil || !some {
			on[name] = yes || !some
		}
		if name == "tags" {
			given = value
		}
	}
	if given != "" {
		out += ", with the tags " + given
	}
	with := func(is bool, what string) {
		if is {
			out += ", with " + what
		} else {
			out += ", without " + what
		}
	}
	for _, t := range []string{"cgo", "race", "msan", "asan"} {
		if tags[t] {
			with(on[t], t)
		}
	}
	var off []string
	for t := range tags {
		if !slices.Contains(strings.FieldsFunc(given, func(r rune) bool { return r == ',' || r == ' ' }), t) && !slices.Contains(fromGo, t) && !strings.Contains(t, ".") {
			off = append(off, t)
		}
	}
	slices.Sort(off)
	switch len(off) {
	case 0:
	case 1:
		out += ", without the tag " + off[0]
	default:
		out += ", without the tags " + strings.Join(off, ", ")
	}
	has := func(start string) bool {
		for t := range tags {
			if strings.HasPrefix(t, start) {
				return true
			}
		}
		return false
	}
	if arch := strings.TrimSuffix(p.env.GOARCH, "le"); has(p.env.GOARCH+".") || has(arch+".") {
		name := "GO" + strings.ToUpper(arch)
		level := map[string]string{"GOAMD64": p.env.GOAMD64, "GOARM64": p.env.GOARM64, "GOMIPS64": p.env.GOMIPS64, "GOPPC64": p.env.GOPPC64, "GORISCV64": p.env.GORISCV64}[name]
		with(true, name+"="+level)
	}
	if has("goexperiment.") {
		with(p.env.GOEXPERIMENT != "", strings.TrimSuffix("GOEXPERIMENT="+p.env.GOEXPERIMENT, "="))
	}
	if has("go1.") || has("goexperiment.") {
		out += ", by " + p.env.GOVERSION
	}
	return out
}

// buildTags are those that decide which files the package has. A name such as `a_linux.go` only depends on the system.
func (l *listed) buildTags() map[string]bool {
	if l.tags != nil {
		return l.tags
	}
	l.tags = map[string]bool{}
	var walk func(constraint.Expr)
	walk = func(e constraint.Expr) {
		switch e := e.(type) {
		case *constraint.TagExpr:
			l.tags[e.Tag] = true
		case *constraint.NotExpr:
			walk(e.X)
		case *constraint.AndExpr:
			walk(e.X)
			walk(e.Y)
		case *constraint.OrExpr:
			walk(e.X)
			walk(e.Y)
		}
	}
	for _, name := range slices.Concat(l.GoFiles, l.CgoFiles, l.IgnoredGoFiles) {
		if strings.HasSuffix(name, "_test.go") {
			continue
		}
		src, err := os.ReadFile(filepath.Join(l.Dir, name))
		if err != nil {
			continue // one of ours
		}
		f, _ := parser.ParseFile(token.NewFileSet(), name, src, parser.ImportsOnly|parser.ParseComments|parser.SkipObjectResolution)
		if f == nil {
			continue
		}
		if slices.ContainsFunc(f.Imports, func(i *ast.ImportSpec) bool { return i.Path.Value == `"C"` }) {
			l.tags["cgo"] = true
		}
		for _, g := range f.Comments {
			for _, c := range g.List {
				if g.Pos() < f.Package && (constraint.IsGoBuild(c.Text) || constraint.IsPlusBuild(c.Text)) {
					if e, err := constraint.Parse(c.Text); err == nil {
						walk(e)
					}
				}
			}
		}
	}
	return l.tags
}
