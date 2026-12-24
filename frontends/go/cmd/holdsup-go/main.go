// Command holdsup-go reads Go for holdsup, and runs it. `crates/cli/src/launch.rs` builds and starts it.
//
//	holdsup-go LIBRARY frontend ROOT PROOF_FILE...   prints the VIR module for the proof files
//	holdsup-go LIBRARY runner                        speaks protocol/PROTOCOL.md
//	holdsup-go LIBRARY buildid PROGRAM ...           prints the build ID of a program, in place of running it
package main

import (
	"encoding/json"
	"fmt"
	"os"
	"os/exec"
	"strings"
)

// E is a piece of VIR, as JSON.
type E = map[string]any

func main() {
	if len(os.Args) == 3 && os.Args[2] == "runner" {
		serve()
		return
	}
	// Go can't measure the coverage of the files that we add. asBuilt turns it on again where it matters.
	if flags := os.Getenv("GOFLAGS"); strings.Contains(flags, "-cover") {
		os.Setenv("GOFLAGS", flags+" -cover=false")
	}
	if len(os.Args) > 3 && os.Args[2] == "buildid" {
		out, err := exec.Command("go", "tool", "buildid", os.Args[3]).Output()
		if err != nil {
			fmt.Fprintln(os.Stderr, "no build ID:", err)
			os.Exit(1)
		}
		fmt.Print("\n", idMark, string(out))
		return
	}
	if len(os.Args) < 4 || os.Args[2] != "frontend" {
		fmt.Fprintln(os.Stderr, "usage: holdsup-go LIBRARY frontend ROOT PROOF_FILE... | holdsup-go LIBRARY runner")
		os.Exit(2)
	}
	program, err := readBy(os.Args[1], os.Args[4:])
	if program != "" {
		c := exec.Command(program, os.Args[1:]...)
		c.Stdout, c.Stderr = os.Stdout, os.Stderr
		if err := c.Run(); err != nil {
			os.Exit(1)
		}
		return
	}
	if err := json.NewEncoder(os.Stdout).Encode(translate(os.Args[1], os.Args[3], os.Args[4:], err)); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}
