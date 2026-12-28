package main

import (
	"crypto/sha256"
	"encoding/json"
	"fmt"
	"go/version"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"slices"
	"strings"

	"github.com/derpx06/holdsup/frontends/go/internal/script"
)

// A go.mod can ask for a newer Go than the installed one, and then Go gets that by itself. But this program was built by the installed one,
// whose go/types doesn't know the newer language, or what the newer compiler writes. So the newer Go has to build it once more.

// readBy gives the program that can read these files, or "" if this one can.
func readBy(library string, files []string) (string, error) {
	if g, _ := exec.LookPath("go"); script.Is(g) {
		return "", fmt.Errorf("`go` has to be go.exe itself, not the script %s. Put the folder of go.exe before it in PATH", g)
	}
	dirs, _ := modules(files)
	most, root := plain(runtime.Version()), ""
	for dir := range dirs {
		var env struct{ GOVERSION, GOROOT string }
		p := &project{dir: dir}
		out, err := p.run("env", "-json", "GOVERSION", "GOROOT")
		if err != nil || json.Unmarshal(out, &env) != nil {
			continue // `load` says what is wrong.
		}
		if v := plain(env.GOVERSION); v != most && (!version.IsValid(v) || version.Compare(v, most) > 0) {
			most, root = v, env.GOROOT
		}
	}
	if root == "" {
		return "", nil
	}
	cache, err := os.UserCacheDir()
	if err != nil {
		return "", err
	}
	program := filepath.Join(cache, "holdsup", fmt.Sprintf("holdsup-go-%x", sha256.Sum256([]byte(library+"\n"+most)))[:23]+filepath.Ext(os.Args[0]))
	made := fmt.Sprintf("%s-%d%s", program, os.Getpid(), filepath.Ext(os.Args[0]))
	defer os.Remove(made)
	// Go leaves a program alone that is up to date.
	if old, err := os.ReadFile(program); err == nil {
		if err := os.WriteFile(made, old, 0o755); err != nil {
			return "", err
		}
	}
	c := exec.Command(filepath.Join(root, "bin", "go"), "build", "-C", library, "-o", made, "./cmd/holdsup-go")
	// The settings are for the project.
	c.Env = slices.DeleteFunc(os.Environ(), func(v string) bool {
		name, _, _ := strings.Cut(v, "=")
		return slices.Contains([]string{"GOROOT", "GOOS", "GOARCH", "GOEXPERIMENT"}, name)
	})
	c.Env = append(c.Env, "GOTOOLCHAIN=local", "GOFLAGS=", "GOENV=off", "GOWORK=off")
	if out, err := c.CombinedOutput(); err != nil {
		return "", fmt.Errorf("the project uses %s, which can't build holdsup's own program: %s", most, strings.TrimSpace(string(out)+" "+err.Error()))
	}
	return program, replace(made, program)
}

// plain leaves out the experiments that a Go was built with, as in `go1.27.4-X:nodwarf5`.
func plain(v string) string {
	v, _, _ = strings.Cut(v, "-X:")
	v, _, _ = strings.Cut(v, " X:")
	return v
}
