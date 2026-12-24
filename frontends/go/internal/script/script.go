// Package script knows which programs Windows runs with cmd.exe. That reads the arguments once more, so a folder called `x&calc&y` runs `calc`.
package script

import "strings"

// Is says whether this full path is such a program. Windows leaves out dots and spaces at the end of a name.
func Is(path string) bool {
	path = strings.ToLower(strings.TrimRight(path, ". "))
	return strings.HasSuffix(path, ".cmd") || strings.HasSuffix(path, ".bat")
}
