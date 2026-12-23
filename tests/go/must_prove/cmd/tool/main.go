// Command tool shows that a package that can't be imported can still be checked.
package main

import (
	"fmt"
	"os"
)

func init() { fmt.Print("printed before the first request") }

func pages(items, size int) int {
	fmt.Fprint(os.Stderr)
	return items / size
}

func pagesQuiet(items, size int) int {
	return (items + size - 1) / size
}

func main() {
	fmt.Println(pages(10, 3), pagesQuiet(10, 3))
	os.Exit(3)
}
