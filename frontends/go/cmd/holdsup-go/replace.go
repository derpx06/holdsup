package main

import (
	"bytes"
	"fmt"
	"os"
	"path/filepath"
	"time"
)

// replace moves a finished file to its place at once, because another check could be reading or running the one that is there. Windows doesn't
// allow that, but such a file can get another name there. It goes away the next time, if nobody uses it any more.
func replace(made, at string) error {
	defer os.Remove(made)
	for try := 0; ; try++ {
		now, err := os.ReadFile(made)
		if err != nil {
			return err
		}
		if old, err := os.ReadFile(at); err == nil && bytes.Equal(old, now) {
			return nil
		}
		unused, _ := filepath.Glob(quoteGlob(at) + ".*.old")
		for _, f := range unused {
			os.Remove(f)
		}
		err = os.Rename(made, at)
		if err == nil || try == 50 {
			return err
		}
		if try > 0 {
			time.Sleep(100 * time.Millisecond)
		}
		os.Rename(at, fmt.Sprintf("%s.%d-%d.old", at, os.Getpid(), try))
	}
}
