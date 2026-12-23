// Package start keeps how the program was started, from before any other code can change it.
//
// It only imports `syscall`. Go sets up packages in the order of their names, but each one after those that it imports. So this one comes
// before `os`, which nearly every package needs that changes the environment or the folder.
package start

import "syscall"

var (
	Environment = syscall.Environ()
	Folder, _   = syscall.Getwd()
)
