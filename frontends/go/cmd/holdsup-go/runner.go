package main

import (
	"bufio"
	"crypto/rand"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"io"
	"os"
	"os/exec"
	"strings"

	"github.com/derpx06/holdsup/frontends/go"
)

// program is what `load` tells about one package: the program built for it, and the contracts it can run.
type program struct {
	Path    string
	Entries map[string]holdsup.Entry
}

type child struct {
	program *program
	cmd     *exec.Cmd
	in      io.WriteCloser
	out     *bufio.Reader
	mark    string
}

// serve passes requests on to the program built for the package that they are about.
func serve() {
	in := bufio.NewReader(os.Stdin)
	var programs []program
	var now *child
	for {
		line, err := in.ReadBytes('\n')
		if err != nil {
			return
		}
		var request struct {
			Op, Contract string
			Manifest     struct{ Programs []program }
		}
		if err := json.Unmarshal(line, &request); err != nil {
			reply(E{"error": err.Error()})
			continue
		}
		switch request.Op {
		case "load":
			programs = request.Manifest.Programs
			reply(E{"ok": true})
		case "call":
			var want *program
			for i := range programs {
				if _, ok := programs[i].Entries[request.Contract]; ok {
					want = &programs[i]
				}
			}
			if want == nil {
				reply(E{"error": "no contract " + request.Contract})
				continue
			}
			if now == nil || now.program != want {
				if now != nil {
					now.in.Close()
					now.cmd.Wait()
				}
				if now, err = start(want); err != nil {
					reply(E{"error": err.Error()})
					now = nil
					continue
				}
			}
			answer, err := now.ask(line)
			if err != nil {
				// The function took its process down. Do the same, so that holdsup sees it.
				now.cmd.Wait()
				os.Exit(1)
			}
			os.Stdout.WriteString(answer)
		default:
			reply(E{"error": "unknown request " + request.Op})
		}
	}
}

func reply(e E) {
	text, _ := json.Marshal(e)
	fmt.Println(string(text))
}

func start(p *program) (*child, error) {
	mark := make([]byte, 16)
	rand.Read(mark)
	c := &child{program: p, cmd: exec.Command(p.Path), mark: hex.EncodeToString(mark)}
	c.cmd.Env = []string{"HOLDSUP_MARK=" + c.mark}
	c.cmd.Stderr = &lastWords{}
	in, err := c.cmd.StdinPipe()
	if err != nil {
		return nil, err
	}
	out, err := c.cmd.StdoutPipe()
	if err != nil {
		return nil, err
	}
	c.in, c.out = in, bufio.NewReader(out)
	if err := c.cmd.Start(); err != nil {
		return nil, err
	}
	entries, _ := json.Marshal(p.Entries)
	_, err = fmt.Fprintf(in, "%s\n", entries)
	return c, err
}

// lastWords passes on what a program prints, up to the list of all goroutines that Go prints when it dies. That would hide the verdict.
type lastWords struct {
	line []byte
	list bool
}

func (w *lastWords) Write(p []byte) (int, error) {
	for _, c := range p {
		w.line = append(w.line, c)
		if c != '\n' && len(w.line) < 1000 {
			continue
		}
		text := string(w.line)
		w.list = w.list || text == "runtime stack:\n" || strings.HasPrefix(text, "goroutine ") && strings.HasSuffix(text, "]:\n")
		if !w.list {
			os.Stderr.WriteString(text)
		}
		w.line = w.line[:0]
	}
	return len(p), nil
}

// ask waits for the reply, and sends whatever else was printed to standard error.
func (c *child) ask(line []byte) (string, error) {
	if _, err := c.in.Write(line); err != nil {
		return "", err
	}
	for {
		s, err := c.out.ReadString('\n')
		if text, ok := strings.CutPrefix(s, c.mark); ok && err == nil {
			return text, nil
		}
		if s != "\n" {
			os.Stderr.WriteString(s)
		}
		if err != nil {
			return "", err
		}
	}
}
