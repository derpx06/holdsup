package main

import (
	"bytes"
	"cmp"
	"crypto/sha256"
	"encoding/json"
	"errors"
	"fmt"
	"go/ast"
	"go/importer"
	"go/parser"
	"go/token"
	"go/types"
	"io"
	"maps"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"slices"
	"sort"
	"strconv"
	"strings"
	"time"
	"unicode"
)

// public is what programs import, and what `go get` downloads. What contracts are read with is never the project's copy of it, but
// the one that comes with this program, which Go knows as `holdsup`.
const public = "github.com/derpx06/holdsup/frontends/go"

// A project is one Go module that has proof files.
//
// Nothing is written into it. The go command gets an overlay instead, in which every proof file is an ordinary file of
// its package, and `holdsup` is a package of the standard library, or of the module if Go doesn't allow that. So the real
// code is built as always, without a build tag that it could look at, and go.mod doesn't have to mention holdsup.
type project struct {
	dir  string // of go.mod
	work string // where the overlay and the programs are
	env  struct {
		GOARCH, GOAMD64, GOROOT, GOFLAGS, GOVERSION string
		// These only have to be the same in checks that share a folder.
		GOOS, GOWORK, GOEXPERIMENT, CGO_ENABLED, GOMODCACHE string
		GOARM64, GOMIPS64, GOPPC64, GORISCV64               string
	}
	sizes   types.Sizes
	fset    *token.FileSet
	overlay map[string]string
	given   map[string]string // names that Go has for proof files and their module if they go through a link, and ours
	library string            // what Go calls our package, if that isn't `holdsup`
	listed  map[string]*listed
	pkgs    map[string]*pkg
	std     types.Importer
	proofs  map[string]*proof // by the name in the overlay
	lost    map[string]string // why Go doesn't know the package of a folder
	fixed   map[*types.Var]bool
	tables  map[*types.Var]*table
	nodes   map[types.Object]declared
}

type listed struct {
	Dir, ImportPath, Name, Export string
	GoFiles, CgoFiles             []string
	SFiles, CFiles, CXXFiles      []string
	MFiles, FFiles, HFiles        []string
	SwigFiles, SwigCXXFiles       []string
	TestGoFiles, XTestGoFiles     []string
	IgnoredGoFiles, SysoFiles     []string
	IgnoredOtherFiles             []string
	Imports                       []string
	ImportMap                     map[string]string
	Standard                      bool
	Module                        *module
	Error                         *struct{ Err string }
	tags                          map[string]bool // see buildTags
}

// others are the files in other languages that Go builds or links.
func (l *listed) others() []string {
	return slices.Concat(l.SFiles, l.CFiles, l.CXXFiles, l.MFiles, l.FFiles, l.HFiles, l.SwigFiles, l.SwigCXXFiles, l.SysoFiles)
}

type module struct {
	Path, Version, GoVersion string
	Dir, GoMod               string
	Main                     bool
	Replace                  *module
}

type pkg struct {
	path   string
	types  *types.Package
	info   *types.Info
	files  []*ast.File
	cgo    []*ast.File // those that were made from a file with `import "C"`
	proofs []*proof
	errors []types.Error
	tests  *tests
}

// ending is what the names of proof files end with.
const ending = "holdsup_test.go"

type proof struct {
	path string
	name string // its base name in the overlay
	src  []byte
	file *ast.File
}

var tag = regexp.MustCompile(`(?m)^//go:build holdsup[ \t]*\r?$`)

// modules groups proof files by the nearest directory above them that has a go.mod.
func modules(files []string) (map[string][]string, []string) {
	out := map[string][]string{}
	var lost []string
next:
	for _, f := range files {
		for d := filepath.Dir(f); ; d = filepath.Dir(d) {
			if _, err := os.Stat(filepath.Join(d, "go.mod")); err == nil {
				out[d] = append(out[d], f)
				continue next
			}
			if d == filepath.Dir(d) {
				lost = append(lost, f)
				continue next
			}
		}
	}
	return out, lost
}

// inWorkspace is the name that Go has for the module's folder.
func (p *project) inWorkspace() (string, error) {
	out, err := p.run("list", "-m", "-f", "{{.Dir}}")
	name := p.dir
	for line := range strings.Lines(string(out)) {
		if d := strings.TrimSpace(line); d == p.dir {
			return d, nil
		} else if sameDir(d, p.dir) {
			name = d
		}
	}
	return name, err
}

// load reads the packages of the proof files, and all that they import. The names of proofs start counting at `first`.
func load(library, dir string, files []string, fset *token.FileSet, first int) (*project, []string, error) {
	p := &project{dir: dir, fset: fset, given: map[string]string{}, overlay: map[string]string{}, listed: map[string]*listed{}, pkgs: map[string]*pkg{}, proofs: map[string]*proof{}, fixed: map[*types.Var]bool{}, tables: map[*types.Var]*table{}}
	out, err := p.run("env", "-json", "GOARCH", "GOAMD64", "GOROOT", "GOFLAGS", "GOVERSION", "GOOS", "GOWORK", "GOEXPERIMENT", "CGO_ENABLED", "GOMODCACHE", "GOARM64", "GOMIPS64", "GOPPC64", "GORISCV64")
	if err != nil {
		return nil, nil, err
	}
	if err := json.Unmarshal(out, &p.env); err != nil {
		return nil, nil, err
	}
	if err := flagsAllowed(p.env.GOFLAGS); err != nil {
		return nil, nil, err
	}
	if p.env.GOWORK != "" && p.env.GOWORK != "off" {
		// A go.work can name this folder through a link, and Go only compares the names.
		if name, err := p.inWorkspace(); err != nil {
			return nil, nil, err
		} else if name != dir {
			files = slices.Clone(files)
			for i, f := range files {
				rel, err := filepath.Rel(dir, f)
				if err != nil {
					return nil, nil, err
				}
				files[i] = filepath.Join(name, rel)
				p.given[files[i]] = f
			}
			p.given[name] = dir
			dir, p.dir = name, name
		}
	}
	cache, err := os.UserCacheDir()
	if err != nil {
		return nil, nil, err
	}
	// Another check of the same files can run at the same time, with other settings.
	p.work = filepath.Join(cache, "holdsup", fmt.Sprintf("go-%x", sha256.Sum256(fmt.Appendln(nil, dir, strings.Join(files, "\n"), p.env)))[:19])
	if err := os.MkdirAll(p.work, 0o755); err != nil {
		return nil, nil, err
	}
	p.sizes = types.SizesFor("gc", p.env.GOARCH)
	if p.sizes == nil || p.sizes.Sizeof(types.Typ[types.Int]) != 8 {
		return nil, nil, fmt.Errorf("only targets where `int` has 64 bits are supported, and %s is not one", p.env.GOARCH)
	}
	at := filepath.Join(p.env.GOROOT, "src", "holdsup")
	// Go refuses to replace anything in its folder for modules. It also puts a newer Go there that go.mod asks for.
	if beneath(at, p.env.GOMODCACHE) {
		at = filepath.Join(dir, "zz_holdsup")
		if _, err := os.Lstat(at); err == nil {
			return nil, nil, fmt.Errorf("%s has a name that holdsup needs for itself", at)
		}
		out, err := p.run("list", "-m", "-f", "{{.Path}}\t{{.Dir}}")
		if err != nil {
			return nil, nil, err
		}
		for line := range strings.Lines(string(out)) {
			if path, d, _ := strings.Cut(strings.TrimSpace(line), "\t"); sameDir(d, dir) {
				p.library = path + "/zz_holdsup"
			}
		}
		if p.library == "" {
			return nil, nil, errors.New("Go doesn't use this module, because its go.work leaves it out")
		}
	}
	theirs, err := filepath.Glob(filepath.Join(quoteGlob(at), "*.go"))
	if err != nil {
		return nil, nil, err
	}
	for _, f := range theirs {
		p.overlay[f] = ""
	}
	for _, f := range []string{"holdsup.go", "serve.go"} {
		p.overlay[filepath.Join(at, f)] = filepath.Join(library, f)
	}
	dirs := map[string]bool{}
	for i, f := range files {
		src, err := os.ReadFile(f)
		if err != nil {
			return nil, nil, err
		}
		pr := &proof{path: f, name: fmt.Sprintf("zz_holdsup_proof%d.go", first+i), src: importing(tag.ReplaceAll(src, nil), public, "holdsup")}
		p.proofs[pr.name] = pr
		if err := p.add(f, "", nil); err != nil {
			return nil, nil, err
		}
		if err := p.add(filepath.Join(filepath.Dir(f), pr.name), pr.name, p.named(pr.src)); err != nil {
			return nil, nil, err
		}
		dirs[filepath.Dir(f)] = true
	}
	args := []string{"list", "-e", "-p", "4", "-deps", "-export", "-json=Dir,ImportPath,Name,Export,GoFiles,CgoFiles,SFiles,CFiles,CXXFiles,MFiles,FFiles,HFiles,SwigFiles,SwigCXXFiles,TestGoFiles,XTestGoFiles,IgnoredGoFiles,IgnoredOtherFiles,SysoFiles,Imports,ImportMap,Standard,Module,Error"}
	var roots []string
	for d := range dirs {
		rel, err := filepath.Rel(dir, d)
		if err != nil {
			return nil, nil, err
		}
		args = append(args, "./"+filepath.ToSlash(rel))
	}
	if err := p.list(args, dirs); err != nil {
		return nil, nil, err
	}
	if headers := freshHeaders(p.listed, p.env.GOMODCACHE); len(headers) > 0 {
		for _, h := range headers {
			if err := p.add(h, "fresh.h", freshText()); err != nil {
				return nil, nil, err
			}
		}
		if err := p.list(args, dirs); err != nil {
			return nil, nil, err
		}
	}
	for _, l := range p.listed {
		if dirs[l.Dir] {
			roots = append(roots, l.ImportPath)
		}
	}
	p.std = importer.ForCompiler(fset, "gc", func(path string) (io.ReadCloser, error) {
		if l := p.listed[path]; l != nil && l.Export != "" {
			return os.Open(l.Export)
		}
		return nil, fmt.Errorf("`%s` can't be built", path)
	})
	sort.Strings(roots)
	return p, roots, nil
}

// freshHeaders are the names of files that nobody has, one for each package that uses C. Go remembers what cgo made, and doesn't notice if a
// header outside of the package's folder has changed since. With a new file in the folder it runs cgo again, and all else stays the same.
// Go allows no such file in its folder for modules. Those never change, and every build on this computer has the same C headers for them.
func freshHeaders(listed map[string]*listed, modules string) []string {
	var out []string
	for _, l := range listed {
		if !l.Standard && len(l.CgoFiles) > 0 && !beneath(l.Dir, modules) {
			out = append(out, filepath.Join(l.Dir, freshName))
		}
	}
	return out
}

// beneath cleans both, because Go says some folders as go.mod does, on Windows also with `/`.
func beneath(path, dir string) bool {
	return dir != "" && strings.HasPrefix(filepath.Clean(path), filepath.Clean(dir)+string(filepath.Separator))
}

// named gives our package the name in this file that it has for Go.
func (p *project) named(src []byte) []byte {
	if p.library == "" {
		return src
	}
	return importing(src, "holdsup", p.library)
}

// importing gives the file with each import of `from` turned into one of `to`.
func importing(src []byte, from, to string) []byte {
	f, err := parser.ParseFile(token.NewFileSet(), "", src, parser.ImportsOnly)
	if err != nil {
		return src
	}
	for _, i := range slices.Backward(f.Imports) {
		if path, err := strconv.Unquote(i.Path.Value); err == nil && path == from {
			src = slices.Concat(src[:i.Path.Pos()-f.FileStart], []byte(strconv.Quote(to)), src[i.Path.End()-f.FileStart:])
		}
	}
	return src
}

const freshName = "zz_holdsup.h"

func freshText() []byte { return fmt.Appendf(nil, "// %d %d\n", os.Getpid(), time.Now().UnixNano()) }

// list asks Go for all packages that a check needs.
func (p *project) list(args []string, dirs map[string]bool) error {
	overlay, err := p.writeOverlay()
	if err != nil {
		return err
	}
	out, err := p.run(slices.Insert(slices.Clone(args), 1, "-overlay", overlay)...)
	if err != nil {
		return err
	}
	p.lost, p.listed = map[string]string{}, map[string]*listed{}
	for d := json.NewDecoder(bytes.NewReader(out)); ; {
		l := &listed{}
		if err := d.Decode(l); errors.Is(err, io.EOF) {
			break
		} else if err != nil {
			return err
		}
		l.HFiles = slices.DeleteFunc(l.HFiles, func(name string) bool { return name == freshName })
		if p.library != "" && l.ImportPath == "holdsup" {
			continue // The project's own copy.
		}
		if l.ImportPath == p.library {
			l.ImportPath, l.Standard, l.Module = "holdsup", true, nil
		}
		p.listed[l.ImportPath] = l
		// Go calls a package that is in no module by its folder.
		if l.Dir == "" && l.Error != nil && (l.ImportPath == "." || strings.HasPrefix(l.ImportPath, "./")) {
			p.lost[filepath.Join(p.dir, l.ImportPath)] = strings.Join(strings.Fields(l.Error.Err), " ")
		}
		// A module can have the name of a package in the standard library. Go then only says where it found both.
		for d := range dirs {
			if l.Dir == "" && l.Error != nil && strings.Contains(l.Error.Err, "("+d+")") {
				p.lost[d] = strings.Join(strings.Fields(l.Error.Err), " ")
			}
		}
	}
	return nil
}

// These flags in GOFLAGS don't change what the code means, or `go list` follows them, too.
var harmless = strings.Fields("mod modfile tags race msan asan a p v x count timeout short failfast parallel shuffle vet json cover covermode coverpkg trimpath buildvcs ldflags pgo modcacherw")

func flagsAllowed(flags string) error {
	for _, f := range words(flags) {
		name, value, _ := strings.Cut(strings.TrimLeft(f, "-"), "=")
		bad := func(f string) bool { return f != "-N" && f != "-l" }
		if slices.Contains(harmless, name) || name == "gcflags" && !slices.ContainsFunc(strings.Fields(strings.TrimPrefix(value, "all=")), bad) {
			continue
		}
		return fmt.Errorf("GOFLAGS has `%s`, which can change what the program does in a way that holdsup doesn't see. Take it out", f)
	}
	return nil
}

// words splits GOFLAGS as Go does it: quotes can stand around a whole flag.
func words(s string) []string {
	var out []string
	for {
		s = strings.TrimSpace(s)
		if s == "" {
			return out
		}
		var word string
		if q := s[:1]; q == "'" || q == `"` {
			word, s, _ = strings.Cut(s[1:], q)
		} else {
			i := strings.IndexFunc(s, unicode.IsSpace)
			if i < 0 {
				i = len(s)
			}
			word, s = s[:i], s[i:]
		}
		out = append(out, word)
	}
}

// testProgram is what the package holdsuptest says about the test that asked for this check.
type testProgram struct {
	Program, Package, Dir string
	Flags                 []string
}

// asBuilt refuses if that test is not what Go builds from the code and the settings that we read. It builds the test again, but never runs it.
// Go gives each program an ID, made from all that went into it. The result is the folder of the test's module.
func asBuilt(library, test string) (string, error) {
	if test == "" {
		return "", nil
	}
	var t testProgram
	if err := json.Unmarshal([]byte(test), &t); err != nil {
		return "", err
	}
	// Like all else from the root of the module, because GOFLAGS can have relative paths.
	root := t.Dir
	roots, _ := modules([]string{filepath.Join(t.Dir, "test")})
	for r := range roots {
		root = r
	}
	return root, t.compare(library, root)
}

func (t *testProgram) compare(library, root string) error {
	// holdsuptest has put all of them there.
	if err := flagsAllowed(os.Getenv("GOFLAGS")); err != nil {
		return err
	}
	self, err := os.Executable()
	if err != nil {
		return err
	}
	work, err := os.MkdirTemp("", "holdsup")
	if err != nil {
		return err
	}
	defer os.RemoveAll(work)
	p := &project{dir: root, work: work, overlay: map[string]string{}}
	run := p.run
	id := func(program string) (string, error) {
		out, err := run("tool", "buildid", program)
		if s := strings.TrimSpace(string(out)); err != nil || strings.Contains(s, "/") {
			return s, err
		}
		return "", errors.New("the test program has no build ID, so holdsup can't know if it was built from the code that it reads")
	}
	theirs, err := id(t.Program)
	if err != nil {
		return err
	}
	if strings.Contains(strings.Join(t.Flags, " ")+os.Getenv("GOFLAGS"), "-buildid") {
		return errors.New("-ldflags has -buildid, so holdsup can't know if the test was built from the code that it reads. Take it out")
	}
	build := append([]string{"test", "-vet=off", "-count=1", "-json=false", "-v"}, t.Flags...)
	same := func(flags ...string) (bool, error) {
		build := append(build, flags...)
		// Instead of the test, Go runs this program with the test's name.
		out, err := run(append(build, "-exec="+quote(self)+" "+quote(library)+" buildid", t.Package)...)
		if err != nil || strings.Contains(string(out), idMark+theirs+"\n") {
			return err == nil, err
		}
		// With -c or a profile, Go leaves in what a debugger needs, and that is another program.
		again := filepath.Join(work, "test.exe")
		if _, err := run(append(build, "-c", "-o", again, t.Package)...); err != nil {
			return false, err
		}
		ours, err := id(again)
		return ours == theirs, err
	}
	used, err := p.packages("-test", t.Package)
	if err != nil {
		return err
	}
	// `go test` starts a test in the folder of its package. An `init` can have changed that before the test could look.
	if l := used[t.Package]; l == nil || !sameDir(l.Dir, t.Dir) {
		return fmt.Errorf("the test `%s` doesn't run in the folder of its package, but in %s, so holdsup can't know what it should check. Run it with `go test`, and don't change the folder in an `init`", t.Package, t.Dir)
	}
	modules, err := run("env", "GOMODCACHE")
	if err != nil {
		return err
	}
	var fresh []string
	if headers := freshHeaders(used, strings.TrimSpace(string(modules))); len(headers) > 0 {
		for _, h := range headers {
			if err := p.add(h, "fresh.h", freshText()); err != nil {
				return err
			}
		}
		overlay, err := p.writeOverlay()
		if err != nil {
			return err
		}
		fresh = []string{"-overlay", overlay}
	}
	ok, err := same(fresh...)
	if ok {
		return nil
	}
	if err == nil && fresh != nil {
		if ok, _ := same(); ok {
			return fmt.Errorf("a C header has changed since Go built a part of the test `%s`, and Go doesn't notice that outside of a package's folder. Run `go clean -cache`", t.Package)
		}
	}
	if err != nil {
		return fmt.Errorf("holdsup can't build the test `%s` again, to see if it was built from the code that holdsup reads. %w", t.Package, err)
	}
	return fmt.Errorf("the test `%s` was built from other code, or with other settings, than what holdsup reads. Run `go test` with packages, not files, and without -overlay, -toolexec and a second -gcflags. Flags such as -modfile, -coverpkg and -ldflags have to be in GOFLAGS", t.Package)
}

// packages lists some packages and all that they need.
func (p *project) packages(args ...string) (map[string]*listed, error) {
	out, err := p.run(append([]string{"list", "-e", "-deps", "-json=Dir,ImportPath,CgoFiles,Standard,Module"}, args...)...)
	if err != nil {
		return nil, err
	}
	all := map[string]*listed{}
	for d := json.NewDecoder(bytes.NewReader(out)); ; {
		l := &listed{}
		if err := d.Decode(l); errors.Is(err, io.EOF) {
			return all, nil
		} else if err != nil {
			return nil, err
		}
		// A package can be there once more for a test, as `a [a.test]`.
		l.ImportPath, _, _ = strings.Cut(l.ImportPath, " ")
		all[l.ImportPath] = l
	}
}

// sameVersions refuses if the test's module builds these packages with other versions of what they need than their own module does.
func (p *project) sameVersions(root string, roots []string) error {
	if root == "" || root == p.dir {
		return nil
	}
	theirs, err := (&project{dir: root}).packages("-test", "./...")
	if err != nil {
		return err
	}
	if !slices.ContainsFunc(roots, func(path string) bool { return theirs[path] != nil && sameDir(theirs[path].Dir, p.listed[path].Dir) }) {
		return nil
	}
	for _, path := range slices.Sorted(maps.Keys(p.listed)) {
		if l, other := p.listed[path], theirs[path]; !l.Standard && other != nil && !other.Standard && !sameDir(other.Dir, l.Dir) {
			return fmt.Errorf("the module of the test, in %s, uses `%s` from %s, but this module uses it from %s. So the test runs something else than what holdsup reads. Use the same version in both, or call `Check` from a test in this module", root, path, other.Dir, l.Dir)
		}
	}
	return nil
}

const idMark = "holdsup build ID "

func quote(s string) string {
	if strings.Contains(s, `"`) {
		return "'" + s + "'"
	}
	return `"` + s + `"`
}

// sameDir compares folders, of which one name can go through a link.
func sameDir(a, b string) bool {
	x, err := os.Stat(a)
	y, err2 := os.Stat(b)
	return a == b || err == nil && err2 == nil && os.SameFile(x, y)
}

func isDir(path string) bool {
	i, err := os.Stat(path)
	return err == nil && i.IsDir()
}

// quoteGlob makes a pattern that only matches this path. On Windows, a backslash is no quote but goes between folders.
func quoteGlob(path string) string {
	if filepath.Separator != '\\' {
		path = strings.ReplaceAll(path, `\`, `\\`)
	}
	return regexp.MustCompile(`[*?\[]`).ReplaceAllString(path, `[$0]`)
}

// add puts a file with this content into the overlay, or takes the real one away if there is no content.
func (p *project) add(at, name string, content []byte) error {
	if name == "" {
		p.overlay[at] = ""
		return nil
	}
	if _, err := os.Lstat(at); err == nil {
		return fmt.Errorf("%s has a name that holdsup needs for itself", at)
	}
	p.overlay[at] = filepath.Join(p.work, name)
	return put(p.overlay[at], content)
}

// put writes a file, but leaves one alone that is the same.
func put(at string, content []byte) error {
	if old, err := os.ReadFile(at); err == nil && bytes.Equal(old, content) {
		return nil
	}
	f, err := os.CreateTemp(filepath.Dir(at), "new")
	if err != nil {
		return err
	}
	_, err = f.Write(content)
	if err = errors.Join(err, f.Close()); err != nil {
		os.Remove(f.Name())
		return err
	}
	return replace(f.Name(), at)
}

func (p *project) writeOverlay() (string, error) {
	text, err := json.Marshal(map[string]any{"Replace": p.overlay})
	if err != nil {
		return "", err
	}
	f := filepath.Join(p.work, fmt.Sprintf("overlay-%x", sha256.Sum256(text))[:24]+".json")
	return f, put(f, text)
}

func (p *project) run(args ...string) ([]byte, error) {
	c := exec.Command("go", args...)
	c.Dir = p.dir
	var stderr bytes.Buffer
	c.Stderr = &stderr
	out, err := c.Output()
	if err != nil {
		return nil, fmt.Errorf("`go %s` failed: %s", args[0], strings.TrimSpace(stderr.String()+" "+err.Error()))
	}
	return out, nil
}

// sources are the files whose edits can change a result. An ignored one can lose the build tag that keeps it out. Go's own files are left
// out: they only change with its version.
func (p *project) sources() []string {
	out := p.settings()
	for _, l := range p.listed {
		if l.Standard {
			continue
		}
		if len(l.CgoFiles) > 0 {
			// Nobody lists its C headers. This file of Go's cache is outside of the project, which makes `--changed` check it every time.
			out = append(out, l.Export)
		}
		for _, name := range slices.Concat(l.GoFiles, l.CgoFiles, l.others(), l.TestGoFiles, l.XTestGoFiles, l.IgnoredGoFiles, l.IgnoredOtherFiles) {
			if pr := p.proofs[name]; pr != nil {
				out = append(out, pr.path)
			} else if !strings.HasSuffix(name, ending) {
				out = append(out, filepath.Join(l.Dir, name))
			}
		}
	}
	return out
}

// settings are the files that decide which modules are used. The ones that aren't there are left out.
func (p *project) settings() []string {
	mod, top := filepath.Join(p.dir, "go.mod"), p.dir
	for _, f := range words(p.env.GOFLAGS) {
		if name, value, _ := strings.Cut(strings.TrimLeft(f, "-"), "="); name == "modfile" {
			mod = value
			if !filepath.IsAbs(mod) {
				mod = filepath.Join(p.dir, mod)
			}
		}
	}
	out := []string{mod, strings.TrimSuffix(mod, ".mod") + ".sum"}
	if work := p.env.GOWORK; work != "" && work != "off" {
		out, top = append(out, work, work+".sum"), filepath.Dir(work)
		// All modules in it count for the versions, also those that nothing is used from.
		if mods, err := p.run("list", "-m", "-f", "{{.GoMod}}"); err == nil {
			out = append(out, strings.Split(strings.TrimSpace(string(mods)), "\n")...)
		}
	}
	out = append(out, filepath.Join(top, "vendor", "modules.txt"))
	for _, l := range p.listed {
		if l.Module != nil && l.Module.GoMod != "" {
			out = append(out, l.Module.GoMod)
		}
	}
	return slices.DeleteFunc(out, func(f string) bool {
		_, err := os.Stat(f)
		return err != nil
	})
}

// These packages of Go are read from their source, like the user's, because they are plain Go code without assembly.
var inGo = map[string]bool{"cmp": true, "slices": true, "unicode/utf8": true}

// pkg type-checks a package from its source, once.
func (p *project) pkg(path string) *pkg {
	if q, ok := p.pkgs[path]; ok {
		return q
	}
	l := p.listed[path]
	q := &pkg{path: path, info: &types.Info{
		Types: map[ast.Expr]types.TypeAndValue{}, Defs: map[*ast.Ident]types.Object{}, Uses: map[*ast.Ident]types.Object{},
		Selections: map[*ast.SelectorExpr]*types.Selection{}, Instances: map[*ast.Ident]types.Instance{}, FileVersions: map[*ast.File]string{},
	}}
	p.pkgs[path] = q
	fail := func(err error) {
		if e, ok := err.(types.Error); ok {
			// Another file's values are of the library that the program has, and these are of the one that reads the contracts.
			if strings.Contains(e.Msg, `"`+public+`".`) && strings.Contains(e.Msg, `"holdsup".`) {
				e.Msg = "a value that another file makes with holdsup can't be used here: write the range in this file, such as `holdsup.Int(0, 100)`"
				// One such line can give two errors, and they read the same.
				if slices.ContainsFunc(q.errors, func(o types.Error) bool { return o.Msg == e.Msg && o.Pos == e.Pos }) {
					return
				}
			}
			q.errors = append(q.errors, e)
		} else {
			q.errors = append(q.errors, types.Error{Fset: p.fset, Msg: err.Error()})
		}
	}
	made, err := p.fromCgo(l)
	if err != nil {
		fail(err)
	}
	for _, name := range slices.Concat(l.GoFiles, made) {
		file := filepath.Join(l.Dir, name)
		if filepath.IsAbs(name) {
			file = name
		}
		pr := p.proofs[name]
		if pr != nil && filepath.Dir(pr.path) != l.Dir {
			pr = nil
		}
		var src any
		if ours := p.overlay[file]; ours != "" && path == "holdsup" {
			file = ours
		}
		if pr != nil {
			file, src = pr.path, pr.src
		}
		f, err := parser.ParseFile(p.fset, file, src, parser.SkipObjectResolution)
		if f != nil {
			q.files = append(q.files, f)
		}
		if err != nil {
			fail(err)
		}
		if f != nil && filepath.IsAbs(name) {
			q.cgo = append(q.cgo, f)
		}
		if pr != nil {
			pr.file = f
			q.proofs = append(q.proofs, pr)
		}
	}
	c := types.Config{Sizes: p.sizes, Error: fail, Importer: importFunc(func(path string) (*types.Package, error) {
		if to, ok := l.ImportMap[path]; ok {
			path = to
		}
		if path == "unsafe" {
			return types.Unsafe, nil
		}
		to := p.listed[path]
		if to == nil {
			return nil, fmt.Errorf("`%s` can't be found", path)
		}
		if to.Standard && !inGo[path] && (path != "holdsup" || p.library == "") || len(to.CgoFiles) > 0 {
			return p.std.Import(path)
		}
		if to.Error != nil && len(to.GoFiles) == 0 {
			return nil, errors.New(to.Error.Err)
		}
		return p.pkg(path).types, nil
	})}
	if l.Module != nil {
		// Without one, Go takes 1.16.
		c.GoVersion = "go" + cmp.Or(l.Module.GoVersion, "1.16")
	}
	q.types, _ = c.Check(path, p.fset, q.files, q.info)
	if len(q.errors) == 0 && l.Error != nil {
		fail(errors.New(l.Error.Err))
	}
	return q
}

// fromCgo gives the Go files that cgo makes from those with `import "C"`. Go builds these, and they say what is in C.
// go/types could leave out what it doesn't know. But then a comparison with a constant from C is false, and its length is 0.
func (p *project) fromCgo(l *listed) ([]string, error) {
	if len(l.CgoFiles) == 0 {
		return nil, nil
	}
	overlay, err := p.writeOverlay()
	if err != nil {
		return nil, err
	}
	out, err := p.run("list", "-overlay", overlay, "-compiled", "-json=CompiledGoFiles", l.ImportPath)
	if err != nil {
		return nil, err
	}
	var made struct{ CompiledGoFiles []string }
	if err := json.Unmarshal(out, &made); err != nil {
		return nil, err
	}
	files := slices.DeleteFunc(made.CompiledGoFiles, func(f string) bool { return !filepath.IsAbs(f) })
	if len(files) < len(l.CgoFiles) {
		return nil, errors.New("cgo can't read the files with `import \"C\"`")
	}
	return files, nil
}

type importFunc func(string) (*types.Package, error)

func (f importFunc) Import(path string) (*types.Package, error) { return f(path) }

// build makes the program that runs the real functions of a package.
func (p *project) build(path string) (string, error) {
	l := p.listed[path]
	n := fmt.Sprintf("%x", sha256.Sum256([]byte(path)))[:16]
	target := l.Dir
	var err error
	if l.Name == "main" {
		// It can't be imported, so it answers before its own `main` would run.
		err = p.add(filepath.Join(l.Dir, "zz_holdsup_serve.go"), n+"_serve.go", p.named([]byte("package main\n\nimport \"holdsup\"\n\nfunc init() { holdsup.Serve() }\n")))
	} else {
		target = filepath.Join(l.Dir, "zz_holdsup_main")
		err = p.add(filepath.Join(target, "main.go"), n+"_main.go", p.named([]byte(fmt.Sprintf("package main\n\nimport (\n\t\"holdsup\"\n\n\t_ %q\n)\n\nfunc main() { holdsup.Serve() }\n", path))))
	}
	if err != nil {
		return "", err
	}
	overlay, err := p.writeOverlay()
	if err != nil {
		return "", err
	}
	rel, err := filepath.Rel(p.dir, target)
	if err != nil {
		return "", err
	}
	bin := filepath.Join(p.work, n+".exe")
	made := fmt.Sprintf("%s.%d", bin, os.Getpid())
	defer os.Remove(made)
	if _, err := p.run("build", "-p", "4", "-ldflags=-s -w", "-overlay", overlay, "-o", made, "./"+filepath.ToSlash(rel)); err != nil {
		return "", err
	}
	return bin, replace(made, bin)
}
