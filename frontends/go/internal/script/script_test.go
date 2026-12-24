package script

import "testing"

func TestIs(t *testing.T) {
	for path, want := range map[string]bool{
		`C:\npm\holdsup.cmd`: true, `C:\npm\HOLDSUP.Bat`: true, `C:\npm\holdsup.cmd. .`: true, `C:\npm\holdsup.bat `: true, "/a/holdsup.CMD": true,
		`C:\bin\holdsup.exe`: false, "/usr/bin/holdsup": false, `C:\x.cmd\holdsup.exe`: false, `C:\bin\holdsup-cmd`: false, "": false,
	} {
		if Is(path) != want {
			t.Errorf("%q: %v", path, !want)
		}
	}
}
