// Package holdsuptest runs contracts as ordinary Go tests:
//
//	func TestContracts(t *testing.T) {
//		holdsuptest.Check(t, "./...")
//	}
//
// Each rule is a subtest. Only a proof passes, unless Accept says otherwise.
package holdsuptest

import (
	"bytes"
	"cmp"
	"encoding/json"
	"errors"
	"flag"
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"runtime/debug"
	"slices"
	"strconv"
	"strings"
	"sync"
	"testing"

	"github.com/derpx06/holdsup/frontends/go/holdsuptest/internal/start"
	"github.com/derpx06/holdsup/frontends/go/internal/script"
)

// Accept lets rules pass that are not proven: BOUNDED, TESTED or UNKNOWN. A broken rule never passes.
type Accept string

const (
	Bounded Accept = "BOUNDED"
	Tested  Accept = "TESTED"
	Unknown Accept = "UNKNOWN"
)

// The real places that a Check of this test program has looked into.
var checked sync.Map

func under(path string) string {
	if filepath.IsAbs(path) {
		return path
	}
	return filepath.Join(started, path)
}

func checkedBefore(file string) (found bool) {
	real, err := filepath.EvalSymlinks(under(file))
	if err != nil {
		return false
	}
	checked.Range(func(place, _ any) bool {
		rest, err := filepath.Rel(place.(string), real)
		found = err == nil && rest != ".." && !strings.HasPrefix(rest, ".."+string(filepath.Separator))
		return !found
	})
	return found
}

// Check proves the contracts in every `*holdsup_test.go` under path, a file or folder. A folder includes the folders in it,
// with or without `/...` behind it.
// It needs holdsup's engine, on PATH or where the environment variable HOLDSUP_BIN says.
//
// It checks again every time: Go never shows an old result of a test that calls this.
func Check(t *testing.T, path string, accept ...Accept) {
	t.Helper()
	if t.Name() == "" {
		panic("holdsuptest.Check needs the `t` that `go test` gives to a test. With any other one, a broken rule would pass")
	}
	args := []string{"check", "--json", "--language", "go"}
	for _, a := range accept {
		args = append(args, "--accept", string(a))
	}
	if folder, all := strings.CutSuffix(path, "..."); all && folder != "" && !strings.HasSuffix(folder, "/") || strings.Contains(folder, "...") {
		t.Fatalf("for Go, `%s` also means other folders whose names start like this. For one folder and all in it, write `%s/...`", path, strings.TrimRight(folder, "./"+string(filepath.Separator)))
	} else {
		path = folder
	}
	if path == "" || path[0] == '-' {
		path = "./" + path
	}
	bin := variable("HOLDSUP_BIN")
	if bin == "" {
		bin = onPath("holdsup")
	} else if filepath.Base(bin) != bin && !filepath.IsAbs(bin) {
		bin = filepath.Join(started, bin)
	}
	// Windows adds an ending to a name without one.
	if full, err := exec.LookPath(bin); err == nil {
		bin = full
	}
	if script.Is(bin) {
		t.Fatalf("HOLDSUP_BIN has to be holdsup.exe itself, not a script: %s", bin)
	}
	if err := noOldResults(); err != nil {
		t.Fatalf("Go could remember this result, and miss a change in the code. Use `go test -count=1`\n%v", err)
	}
	build, err := sameBuild()
	if err != nil {
		t.Fatal(err)
	}
	env := append(slices.Clone(environment), build...)
	files, err := proofs(path)
	if err != nil {
		t.Fatal(err)
	}
	var stderr bytes.Buffer
	cmd := exec.Command(bin, append(append(args, path), files...)...)
	cmd.Stderr = &stderr
	cmd.Env, cmd.Dir = env, started
	out, err := cmd.Output()
	var stopped *exec.ExitError
	if err != nil && !errors.As(err, &stopped) {
		t.Fatalf("holdsup's engine was not found. Get it with `pip install holdsup` or `npm install -g holdsup`, or set HOLDSUP_BIN to where it is.\n%v", err)
	}
	var report struct {
		Schema  int
		Results []struct {
			ID, Message string
			OK          bool
		}
		Errors []struct {
			File, Message string
			Line          int
		}
	}
	if json.Unmarshal(out, &report) != nil {
		t.Fatalf("holdsup stopped without a result: %s", strings.TrimSpace(stderr.String()))
	}
	if report.Schema != 1 {
		t.Fatal("this version of holdsup prints results that this package can't read")
	}
	for _, e := range report.Errors {
		t.Errorf("%s:%d: %s", e.File, e.Line, e.Message)
	}
	if len(report.Results)+len(report.Errors) == 0 {
		t.Error("holdsup found no contracts")
	}
	for line := range strings.Lines(stderr.String()) {
		// Go builds the packages behind such a link for the code that uses them, but `./...` leaves them out.
		if strings.Contains(line, "is not checked, because that is a link out of the project") {
			if _, file, _ := strings.Cut(line, "`"); !checkedBefore(file[:max(0, strings.LastIndex(file, "`"))]) {
				t.Errorf("%s. Check that folder first, in the same test: holdsuptest.Check(t, \"./rates/...\")", strings.TrimSpace(line))
			}
		} else if strings.Contains(line, "is not checked, because") {
			t.Log(strings.TrimSpace(line))
		}
	}
	if real, err := filepath.EvalSymlinks(under(path)); err == nil {
		checked.Store(real, true)
	}
	for _, r := range report.Results {
		// A `/` would make more levels of tests, and `-run TestContracts/never-negative` would find nothing.
		t.Run(strings.ReplaceAll(r.ID, "/", ":"), func(t *testing.T) {
			if !r.OK {
				t.Fatal(r.Message)
			}
			t.Log(r.Message)
		})
	}
}

const ending = "holdsup_test.go"

// How and where this program was started. The code of the test can change all of it later, and Go reads its settings from several places.
var (
	environment = atStart()
	started     = folder()
	goCommand   = exec.Command(onPath("go"), "env", "GOFLAGS", "GOWORK")
)

// atStart gives the environment that this program got. Linux still has it, even if a package that comes before `start` has changed it.
func atStart() []string {
	if all, err := os.ReadFile("/proc/self/environ"); err == nil && len(all) > 0 {
		return strings.Split(strings.TrimSuffix(string(all), "\x00"), "\x00")
	}
	return start.Environment
}

// variable is the value that a variable had at the start.
func variable(name string) (value string) {
	for _, v := range environment {
		if n, is, _ := strings.Cut(v, "="); n == name || runtime.GOOS == "windows" && strings.EqualFold(n, name) {
			value = is
		}
	}
	return value
}

// folder gives the folder of this program by the name that the shell or Go has for it, which can go through a link.
func folder() string {
	named, err := os.Stat(variable("PWD"))
	is, err2 := os.Stat(start.Folder)
	if err == nil && err2 == nil && filepath.IsAbs(variable("PWD")) && os.SameFile(named, is) {
		return variable("PWD")
	}
	return start.Folder
}

// throughLink gives a folder that the system named the name that goes through the same link as `started`, if it does. Go names the modules of a
// go.work after the name of its folder, and builds other programs for other names.
func throughLink(folder string) string {
	link, is := started, start.Folder
	for link != is && filepath.Base(link) == filepath.Base(is) && filepath.Dir(link) != link && filepath.Dir(is) != is {
		link, is = filepath.Dir(link), filepath.Dir(is)
	}
	if rest, ok := strings.CutPrefix(folder, is); ok && link != is && (rest == "" || os.IsPathSeparator(rest[0])) {
		named, err := os.Stat(link + rest)
		if real, err2 := os.Stat(folder); err == nil && err2 == nil && os.SameFile(named, real) {
			return link + rest
		}
	}
	return folder
}

func onPath(name string) string {
	for _, dir := range filepath.SplitList(variable("PATH")) {
		if program, err := exec.LookPath(filepath.Join(dir, name)); err == nil && filepath.IsAbs(program) {
			return program
		}
	}
	return name
}

// proofs lists the proof files in a folder and all below it, and refuses contracts in other files. The engine leaves out folders that other tools
// write into, such as `build`, but for Go those are packages like any other. That includes modules in there, which `go test ./...` would leave out.
func proofs(path string) ([]string, error) {
	at := path
	if !filepath.IsAbs(path) && !os.IsPathSeparator(path[0]) {
		at = start.Folder + string(filepath.Separator) + path // This name has no links in it, so `..` is what it seems.
	}
	if i, err := os.Stat(at); err != nil || !i.IsDir() {
		return nil, nil // The engine says what is wrong, if anything is.
	}
	var out []string
	top := at + string(filepath.Separator)
	return out, filepath.WalkDir(top, func(file string, f os.DirEntry, err error) error {
		if err != nil {
			return err
		}
		name := f.Name()
		if f.IsDir() {
			_, own := os.Stat(filepath.Join(filepath.Dir(file), "go.mod"))
			if file != top && (name[0] == '.' || name[0] == '_' || name == "testdata" || name == "vendor" && own == nil) {
				return filepath.SkipDir // as `...` does
			}
			return nil
		}
		if name[0] == '.' || name[0] == '_' || !strings.HasSuffix(name, ".go") {
			return nil
		}
		rel, err := filepath.Rel(at, file)
		// Joined like the engine does it, which must see that a file it has found is the same one.
		named := path + "/" + filepath.ToSlash(rel)
		if strings.HasSuffix(name, ending) {
			out = append(out, named)
			return err
		}
		if hasContract(file) {
			return fmt.Errorf("%s: this file imports holdsup, but no contract in it is checked, because its name doesn't end with `%s`", named, ending)
		}
		return nil
	})
}

func hasContract(file string) bool {
	src, err := os.ReadFile(file)
	if err != nil || !bytes.Contains(src, []byte("Contract")) {
		return false
	}
	f, _ := parser.ParseFile(token.NewFileSet(), file, src, parser.ImportsOnly)
	return f != nil && slices.ContainsFunc(f.Imports, func(i *ast.ImportSpec) bool {
		path, _ := strconv.Unquote(i.Path.Value)
		return path == "github.com/derpx06/holdsup/frontends/go" || path == "holdsup"
	})
}

// sameBuild gives the environment in which the engine sees the code that this test was built from. The engine builds the test again, to make sure.
func sameBuild() ([]string, error) {
	// Some settings can be in a file of the go command, and setting GOFLAGS would hide those.
	ask := func(folder string) (flags, work string, err error) {
		c := *goCommand
		c.Env, c.Dir = append(slices.Clone(environment), "PWD="+folder), folder
		out, err := c.Output()
		if err != nil {
			return "", "", fmt.Errorf("can't ask `go` for its settings: %w", err)
		}
		flags, work, _ = strings.Cut(string(out), "\n")
		return strings.TrimSpace(flags), strings.TrimSpace(work), nil
	}
	flags, work, err := ask(started)
	if err != nil {
		return nil, err
	}
	given, folder := goTest()
	folder = throughLink(folder)
	env := []string{}
	if folder != "" && folder != started {
		// Each folder can have another go.work above it.
		_, other, err := ask(folder)
		if err != nil {
			return nil, err
		}
		if other != work {
			env = append(env, "GOWORK="+cmp.Or(other, "off"))
		}
	}
	info, ok := debug.ReadBuildInfo()
	if !ok || len(info.Settings) == 0 {
		return nil, errors.New("this test doesn't know with which settings it was built. Run it with `go test`")
	}
	name := strings.TrimSuffix(info.Path, ".test")
	if name == info.Path || name == "command-line-arguments" {
		return nil, errors.New("`go test` was given the names of files, so holdsup can't know which others belong to the package. Give it the package, such as `go test .`")
	}
	build := []string{}
	compiler := 0
	for _, a := range given {
		switch name, _, _ := strings.Cut(strings.TrimLeft(a, "-"), "="); {
		case !strings.HasPrefix(a, "-"):
		case name == "mod":
			flags += " " + a
		case name == "coverpkg" || name == "ldflags":
			build = append(build, a) // With -trimpath, a test doesn't know its -ldflags.
		case name == "gcflags":
			compiler++
		case slices.Contains([]string{"modfile", "overlay", "toolexec", "compiler", "gccgoflags"}, name):
			return nil, fmt.Errorf("`go test` was given -%s, which decides what code is built, and holdsup can't follow that. For -modfile, use GOFLAGS", name)
		}
	}
	if compiler > 1 {
		return nil, errors.New("`go test` was given more than one -gcflags, and a test only knows the last one. Use one, with only -N and -l")
	}
	// What isn't mentioned is off, even if GOFLAGS has it.
	flags += " -tags= -race=false -msan=false -asan=false"
	for _, s := range info.Settings {
		switch {
		case s.Key == "-tags" || s.Key == "-race" || s.Key == "-msan" || s.Key == "-asan":
			flags += " " + s.Key + "=" + s.Value
		case s.Key == "-gcflags":
			for _, f := range strings.Fields(strings.Trim(s.Value, `"`)) {
				if f = f[strings.Index(f, "=")+1:]; f != "-N" && f != "-l" {
					return nil, fmt.Errorf("`go test` was given -gcflags=%s, which can change what the program does. Only -N and -l are fine", s.Value)
				}
			}
			build = append(build, s.Key+"="+s.Value)
		case s.Key == "-ldflags" || s.Key == "-asmflags" || s.Key == "-trimpath":
			build = append(build, s.Key+"="+s.Value)
		case strings.HasPrefix(s.Key, "GO") || s.Key == "CGO_ENABLED":
			env = append(env, s.Key+"="+s.Value)
		}
	}
	if mode := testing.CoverMode(); mode != "" {
		build = append(build, "-covermode="+mode)
	}
	if f := flag.Lookup("test.fuzz"); f != nil && f.Value.String() != "" {
		build = append(build, "-fuzz="+f.Value.String()) // Go builds the package in another way for that.
	}
	program, err := os.Executable()
	if err != nil {
		return nil, err
	}
	about, err := json.Marshal(map[string]any{"Program": program, "Package": name, "Dir": started, "Flags": build})
	return append(env, "GOFLAGS="+flags, "HOLDSUP_GO_TEST="+string(about)), err
}

// goTest gives the arguments and the folder of the `go test` that runs this program, where the system can tell. With -exec, there are programs in between.
// The build ID says what this program was made from, but a package that is only checked, and not a part of it, can have been built in another way.
func goTest() (args []string, folder string) {
	for pid, i := os.Getppid(), 0; pid > 0 && i < 20 && args == nil; i++ {
		var line []string
		id := strconv.Itoa(pid)
		pid = 0
		if all, err := os.ReadFile("/proc/" + id + "/cmdline"); err == nil {
			line = strings.Split(string(all), "\x00")
			status, _ := os.ReadFile("/proc/" + id + "/status")
			if _, above, ok := strings.Cut(string(status), "\nPPid:"); ok {
				fmt.Sscan(above, &pid)
			}
		} else if all, err := exec.Command("ps", "-ww", "-o", "ppid=", "-o", "args=", "-p", id).Output(); err == nil {
			if line = strings.Fields(string(all)); len(line) > 0 {
				pid, _ = strconv.Atoi(line[0])
				line = line[1:]
			}
		}
		if len(line) > 0 && strings.HasPrefix(filepath.Base(line[0]), "go") && slices.Contains(line, "test") {
			args = line
			if at, err := os.Readlink("/proc/" + id + "/cwd"); err == nil {
				folder = at
			} else if out, err := exec.Command("lsof", "-a", "-d", "cwd", "-p", id, "-Fn").Output(); err == nil {
				if _, at, ok := strings.Cut(string(out), "\nn"); ok {
					folder = strings.TrimSpace(at)
				}
			}
		}
	}
	for i, a := range args {
		if a == "-args" || a == "--args" {
			return args[:i], folder
		}
		// The value can be the next argument.
		if name := strings.TrimLeft(a, "-"); name != a && (name == "mod" || name == "coverpkg" || name == "ldflags") && i+1 < len(args) {
			args[i], args[i+1] = "-"+name+"="+args[i+1], ""
		}
	}
	return args, folder
}

// noOldResults makes `go test` run this test again next time. Go remembers a test that passed, and only looks for changes in files that the
// test itself opened. It doesn't see what the engine reads. So the list of those files, which Go gets through a flag, is made unreadable.
func noOldResults() error {
	f := flag.Lookup("test.testlogfile")
	if f == nil || f.Value.String() == "" {
		return nil // Then Go doesn't remember it anyway.
	}
	list, err := os.OpenFile(f.Value.String(), os.O_WRONLY, 0)
	if err != nil {
		return err
	}
	// The list still grows from its start, and never gets this long. Go only accepts one that ends with a new line.
	_, err = list.WriteAt([]byte("holdsup"), 16<<20)
	return errors.Join(err, list.Close())
}
