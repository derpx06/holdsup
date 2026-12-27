package main

import (
	"bytes"
	"go/ast"
	"go/build"
	"go/build/constraint"
	"go/printer"
	"go/scanner"
	"go/token"
	"go/types"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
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

// borrowed finds the constants, variables and types that a rule takes from other files, and the code in its own file that does so. The logic of the
// rule has their values as they are now, so the gate has to know that they can change.
//
// Without `follow`, the ones in the same file count as well, and nothing else is looked at.
func (p *project) borrowed(q *pkg, rule ast.Node, follow bool) (uses []string, own string) {
	p.declarations()
	here := p.fset.File(rule.Pos())
	var texts []string
	seen := map[ast.Node]bool{}
	signature := map[ast.Node]bool{}
	var walk func(code ast.Node)
	walk = func(code ast.Node) {
		if seen[code] {
			return
		}
		seen[code] = true
		texts = append(texts, p.plain(code))
		ast.Inspect(code, func(n ast.Node) bool {
			if fields, ok := n.(*ast.FieldList); ok && fields != nil {
				ast.Inspect(fields, func(n ast.Node) bool { signature[n] = true; return true })
			}
			id, ok := n.(*ast.Ident)
			if !ok {
				return true
			}
			obj := q.info.Uses[id]
			if obj == nil || obj.Pkg() == nil || obj.Pkg().Path() == "holdsup" || obj.Parent() != obj.Pkg().Scope() {
				return true
			}
			if l := p.listed[obj.Pkg().Path()]; l != nil && l.Standard {
				return true
			}
			if d, ok := p.nodes[obj]; ok && p.fset.File(d.node.Pos()) == here && follow {
				walk(d.node)
				return true
			}
			switch obj.(type) {
			case *types.TypeName:
				// `len(Table{})` and `^Money(0)` are numbers from the type. A parameter only brings one with the length of an array.
				if !signature[id] || hasArray(obj.Type(), map[types.Type]bool{}) {
					uses = append(uses, obj.Pkg().Path()+"."+obj.Name())
				}
			case *types.Const, *types.Var:
				uses = append(uses, obj.Pkg().Path()+"."+obj.Name())
			}
			return true
		})
	}
	walk(rule)
	slices.Sort(uses)
	slices.Sort(texts[1:])
	return slices.Compact(uses), strings.Join(texts, "\n")
}

// hasArray says whether there is an array somewhere in a type.
func hasArray(t types.Type, seen map[types.Type]bool) bool {
	if seen[t] {
		return false
	}
	seen[t] = true
	switch t := t.Underlying().(type) {
	case *types.Array:
		return true
	case *types.Slice:
		return hasArray(t.Elem(), seen)
	case *types.Pointer:
		return hasArray(t.Elem(), seen)
	case *types.Map:
		return hasArray(t.Key(), seen) || hasArray(t.Elem(), seen)
	case *types.Struct:
		for i := 0; i < t.NumFields(); i++ {
			if hasArray(t.Field(i).Type(), seen) {
				return true
			}
		}
	}
	return false
}

// plain is code without comments and with the same spaces everywhere, apart from those in texts.
func (p *project) plain(code ast.Node) string {
	var src bytes.Buffer
	printer.Fprint(&src, p.fset, code)
	var s scanner.Scanner
	s.Init(token.NewFileSet().AddFile("", -1, src.Len()), src.Bytes(), nil, 0)
	var out []string
	for end := false; ; {
		_, t, text := s.Scan()
		if end && t != token.RBRACE && t != token.RPAREN && t != token.EOF {
			out = append(out, ";")
		}
		if t == token.EOF {
			return strings.Join(out, " ")
		}
		if end = t == token.SEMICOLON; !end {
			if text == "" {
				text = t.String()
			}
			out = append(out, text)
		}
	}
}

// declarations notes where everything of the project is declared.
func (p *project) declarations() {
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
}

// uses finds the packages with anything that some code reaches by name.
func (p *project) uses(q *pkg, code ast.Node) map[string]bool {
	p.declarations()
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
		for t := range p.buildTags(l) {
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
		if at, err := filepath.Rel(p.dir, l.Dir); err == nil && strings.Contains("/"+filepath.ToSlash(at), "/vendor/") {
			// This copy was read, not the one that go.mod names.
			if at = filepath.ToSlash(at); !strings.HasPrefix(at, "../") {
				at = "./" + at
			}
			if from != nil && from.Version == "" {
				is = at
			} else {
				is += ", from " + at
			}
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

// level is a tag for a version, an experiment or a kind of processor. Go sets these by itself, too.
var level = regexp.MustCompile(`^(go1\.\d+|goexperiment\.\w+|boringcrypto|(386|amd64|arm|arm64|mips|mipsle|mips64|mips64le|ppc64|ppc64le|riscv64|wasm)\.(v?\d[\w.]*|sse2|softfloat|hardfloat|power\d+|rva\d+u64|satconv|signext))$`)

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
		if !slices.Contains(strings.FieldsFunc(given, func(r rune) bool { return r == ',' || r == ' ' }), t) && !slices.Contains(fromGo, t) && !level.MatchString(t) {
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
		is := map[string]string{"GOAMD64": p.env.GOAMD64, "GOARM64": p.env.GOARM64, "GOMIPS64": p.env.GOMIPS64, "GOPPC64": p.env.GOPPC64, "GORISCV64": p.env.GORISCV64}[name]
		with(true, name+"="+is)
	}
	if has("goexperiment.") || has("boringcrypto") {
		with(p.env.GOEXPERIMENT != "", strings.TrimSuffix("GOEXPERIMENT="+p.env.GOEXPERIMENT, "="))
	}
	if has("go1.") || has("goexperiment.") || has("boringcrypto") {
		out += ", by " + p.env.GOVERSION
	}
	return out
}

// buildTags are those that decide which files the package has, and which flags its C code gets.
func (p *project) buildTags(l *listed) map[string]bool {
	if l.tags != nil {
		return l.tags
	}
	l.tags = map[string]bool{}
	c := build.Default
	c.GOOS, c.GOARCH = p.env.GOOS, p.env.GOARCH
	c.ReadDir = func(dir string) ([]fs.FileInfo, error) {
		files, err := os.ReadDir(dir)
		var out []fs.FileInfo
		for _, f := range files {
			if info, err := f.Info(); err == nil && !strings.HasSuffix(f.Name(), "_test.go") {
				out = append(out, info)
			}
		}
		return out, err
	}
	// What is wrong with the package, `go list` has said.
	if found, _ := c.ImportDir(l.Dir, 0); found != nil {
		for _, t := range found.AllTags {
			l.tags[t] = true
		}
	}
	for _, name := range l.CgoFiles {
		src, _ := os.ReadFile(filepath.Join(l.Dir, name))
		for _, m := range cgoLine.FindAllStringSubmatch(string(src), -1) {
			// As go/build does it.
			start := "// +build "
			if strings.ContainsAny(m[1], "&|()") {
				start = "//go:build "
			}
			if e, err := constraint.Parse(start + m[1]); err == nil {
				e.Eval(func(t string) bool { l.tags[t] = true; return true })
			}
		}
	}
	return l.tags
}

// cgoLine finds the condition in a line such as `#cgo prod,!race CFLAGS: -DN=1`.
var cgoLine = regexp.MustCompile(`(?m)^[ \t/*]*#cgo[ \t]+([^:\n]*[^:\s])[ \t]+[\w-]+[ \t]*:`)
