package main

import (
	"os"
	"os/exec"
	"path/filepath"
	"testing"
)

func TestMain(m *testing.M) {
	if os.Getenv("HOLDSUP_WAIT") != "" {
		os.Stdout.WriteString("runs\n")
		os.Stdin.Read(make([]byte, 1))
		return
	}
	os.Exit(m.Run())
}

func write(t *testing.T, at string, content []byte) string {
	t.Helper()
	if err := os.WriteFile(at, content, 0o755); err != nil {
		t.Fatal(err)
	}
	return at
}

func names(t *testing.T, dir string) (out []string) {
	t.Helper()
	all, err := os.ReadDir(dir)
	if err != nil {
		t.Fatal(err)
	}
	for _, f := range all {
		out = append(out, f.Name())
	}
	return out
}

func TestReplaceARunningProgram(t *testing.T) {
	dir := t.TempDir()
	self, err := os.Executable()
	if err != nil {
		t.Fatal(err)
	}
	program, err := os.ReadFile(self)
	if err != nil {
		t.Fatal(err)
	}
	at, made := write(t, filepath.Join(dir, "a[1].exe"), program), filepath.Join(dir, "made")
	c := exec.Command(at)
	c.Env = append(os.Environ(), "HOLDSUP_WAIT=1")
	in, _ := c.StdinPipe()
	out, _ := c.StdoutPipe()
	if err := c.Start(); err != nil {
		t.Fatal(err)
	}
	if _, err := out.Read(make([]byte, 5)); err != nil {
		t.Fatal(err)
	}
	for _, content := range []string{string(program), "new", "new", "newer"} {
		if err := replace(write(t, made, []byte(content)), at); err != nil {
			t.Fatal(err)
		}
		if now, _ := os.ReadFile(at); string(now) != content {
			t.Fatalf("%d bytes are there, but %d should be", len(now), len(content))
		}
	}
	in.Close()
	if err := c.Wait(); err != nil {
		t.Fatal(err)
	}
	if err := replace(write(t, made, []byte("last")), at); err != nil {
		t.Fatal(err)
	}
	if got := names(t, dir); len(got) != 1 {
		t.Fatal("something was left: ", got)
	}
}

// A folder with a file in it can't be replaced on any system, only get another name.
func TestReplaceWhatCanOnlyBeRenamed(t *testing.T) {
	dir := t.TempDir()
	at := filepath.Join(dir, "a")
	if err := os.Mkdir(at, 0o755); err != nil {
		t.Fatal(err)
	}
	write(t, filepath.Join(at, "used"), nil)
	if err := put(at, []byte("new")); err != nil {
		t.Fatal(err)
	}
	if now, _ := os.ReadFile(at); string(now) != "new" {
		t.Fatalf("%q is there", now)
	}
	if got := names(t, dir); len(got) != 2 {
		t.Fatal("not only the new and the old one: ", got)
	}
}
