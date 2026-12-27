//go:build go1.24

package holdsup

import (
	"bufio"
	"encoding/json"
	"fmt"
	"math"
	"os"
	"path"
	"path/filepath"
	"reflect"
	"runtime/metrics"
	"slices"
	"strconv"
	"strings"
	"time"
	"unicode"
	"unicode/utf8"
	"unsafe"
)

// Entry tells the program under test where a contract was declared, and in which order its inputs are passed.
type Entry struct {
	File        string
	First, Last int
	Inputs      []string
	// Whether the checker wants the bytes of the strings in a result.
	Texts bool
}

const memoryLimit = 1 << 30

// Serve answers the checker's requests with the real functions, until its input closes. It is only called by the program
// that the checker builds. See protocol/PROTOCOL.md; the first line here is a map of ids to entries, and every reply
// starts with a mark, because the code under test may print to standard output too.
func Serve() {
	mark := os.Getenv("HOLDSUP_MARK")
	lines := make(chan []byte)
	go func() {
		in := bufio.NewReader(os.Stdin)
		for {
			line, err := in.ReadBytes('\n')
			if err != nil {
				// The checker is gone. A function that never returns must not outlive it.
				os.Exit(0)
			}
			lines <- line
		}
	}()
	go func() {
		used := []metrics.Sample{{Name: "/memory/classes/heap/objects:bytes"}}
		for ; ; time.Sleep(10 * time.Millisecond) {
			if metrics.Read(used); used[0].Value.Uint64() > memoryLimit {
				fmt.Fprintln(os.Stderr, "out of memory: the function used more than 1 GB") // The checker looks for the first words.
				os.Exit(2)
			}
		}
	}()
	found, err := match(<-lines)
	for line := range lines {
		reply := map[string]any{}
		if err != nil {
			reply["error"] = err.Error()
		} else {
			reply = answer(found, line)
		}
		text, err := json.Marshal(reply)
		if err != nil {
			text, _ = json.Marshal(map[string]any{"error": err.Error()})
		}
		fmt.Fprintf(os.Stdout, "\n%s%s\n", mark, text)
	}
}

type found struct {
	recorded
	entry Entry
}

func match(line []byte) (map[string]found, error) {
	var entries map[string]Entry
	if err := json.Unmarshal(line, &entries); err != nil {
		return nil, err
	}
	out := map[string]found{}
	for id, e := range entries {
		n := 0
		for _, c := range contracts {
			if path.Base(filepath.ToSlash(c.file)) == e.File && e.First <= c.line && c.line <= e.Last {
				out[id] = found{c, e}
				n++
			}
		}
		if n != 1 {
			return nil, fmt.Errorf("%s was declared %d times when the program ran", id, n)
		}
	}
	return out, nil
}

func answer(all map[string]found, line []byte) (reply map[string]any) {
	defer func() {
		if e := recover(); e != nil {
			reply = map[string]any{"error": fmt.Sprint(e)}
		}
	}()
	var request struct {
		Contract string
		Inputs   map[string]json.RawMessage
	}
	if err := json.Unmarshal(line, &request); err != nil {
		panic(err)
	}
	c, ok := all[request.Contract]
	if !ok {
		panic("no contract " + request.Contract)
	}
	t := c.fn.Type()
	// Fresh values each time, so that code which changes its inputs can't affect the rules.
	inputs := func() []reflect.Value {
		out := make([]reflect.Value, len(c.entry.Inputs))
		for i, name := range c.entry.Inputs {
			out[i] = reflect.New(t.In(i)).Elem()
			decode(out[i], request.Inputs[name])
		}
		return out
	}
	for _, r := range c.spec.Requires {
		if !holds(r, inputs()) {
			return map[string]any{"allowed": false}
		}
	}
	results, failure := call(c.fn, inputs())
	if failure != nil {
		return map[string]any{"allowed": true, "threw": *failure, "may_fail": c.spec.MayPanic != nil && holds(c.spec.MayPanic, inputs())}
	}
	rules := map[string]bool{}
	for name, r := range c.spec.Ensures {
		rules[name] = holds(r, append(append([]reflect.Value{}, results...), inputs()...))
	}
	returned := func(as texts) any {
		switch len(results) {
		case 0:
			return nil
		case 1:
			return encode(results[0], as)
		}
		return list(len(results), func(i int) reflect.Value { return results[i] }, as)
	}
	if c.entry.Texts {
		return map[string]any{"allowed": true, "returned": returned(asBytes), "shown": returned(inQuotes), "rules": rules}
	}
	return map[string]any{"allowed": true, "returned": returned(asNames), "rules": rules}
}

// call says why the function failed, if it did. In old modules `panic(nil)` can't be told apart by what recover returns.
func call(fn reflect.Value, args []reflect.Value) (results []reflect.Value, failure *string) {
	done := false
	defer func() {
		if e := recover(); !done {
			text := fmt.Sprint(e)
			if err, ok := e.(error); ok {
				text = err.Error()
			}
			failure = &text
		}
	}()
	if fn.Type().IsVariadic() {
		results = fn.CallSlice(args)
	} else {
		results = fn.Call(args)
	}
	done = true
	return results, nil
}

func holds(rule any, args []reflect.Value) bool {
	out, failure := call(reflect.ValueOf(rule), args)
	return failure == nil && out[0].Bool()
}

func check(err error) {
	if err != nil {
		panic(err)
	}
}

func text(raw json.RawMessage) string {
	var s string
	if json.Unmarshal(raw, &s) != nil {
		return string(raw)
	}
	return s
}

func decode(v reflect.Value, raw json.RawMessage) {
	switch v.Kind() {
	case reflect.Bool:
		v.SetBool(string(raw) == "true")
	case reflect.Int, reflect.Int8, reflect.Int16, reflect.Int32, reflect.Int64:
		n, err := strconv.ParseInt(text(raw), 10, v.Type().Bits())
		check(err)
		v.SetInt(n)
	case reflect.Uint, reflect.Uint8, reflect.Uint16, reflect.Uint32, reflect.Uint64:
		n, err := strconv.ParseUint(text(raw), 10, v.Type().Bits())
		check(err)
		v.SetUint(n)
	case reflect.Float64:
		x, err := strconv.ParseFloat(text(raw), 64)
		check(err)
		v.SetFloat(x)
	case reflect.String:
		if raw[0] != '[' {
			v.SetString(text(raw))
			break
		}
		// Any string at all comes as its bytes, because JSON has no broken characters.
		var bytes []byte
		check(json.Unmarshal(raw, &bytes))
		v.SetString(string(bytes))
	case reflect.Slice, reflect.Array:
		var items []json.RawMessage
		check(json.Unmarshal(raw, &items))
		if v.Kind() == reflect.Slice {
			v.Set(reflect.MakeSlice(v.Type(), len(items), len(items)))
		}
		for i, item := range items {
			decode(v.Index(i), item)
		}
	case reflect.Struct:
		var fields map[string]json.RawMessage
		check(json.Unmarshal(raw, &fields))
		for i := range v.NumField() {
			f := v.Field(i)
			// Reflection refuses to set a field that isn't exported.
			decode(reflect.NewAt(f.Type(), unsafe.Pointer(f.UnsafeAddr())).Elem(), fields[v.Type().Field(i).Name])
		}
	default:
		panic("can't make a " + v.Type().String())
	}
}

func list(n int, at func(int) reflect.Value, as texts) []any {
	out := make([]any, n)
	for i := range out {
		out[i] = encode(at(i), as)
	}
	return out
}

// texts says what a string in a result becomes.
type texts int

const (
	asNames texts = iota
	asBytes
	inQuotes // for people
)

// quoted is a text that can't look like something else, as in crates/engine/src/texts.rs.
func quoted(s string) string {
	out := []byte{'"'}
	for i, r := range s {
		_, size := utf8.DecodeRuneInString(s[i:])
		// Marks on the letter before, letters that show nothing, and the scripts from right to left.
		odd := unicode.IsMark(r) || slices.Contains([]rune{0x115F, 0x1160, 0x2800, 0x3164, 0xFFA0}, r) || 0x590 <= r && r <= 0x8FF ||
			0xFB1D <= r && r <= 0xFDFF || 0xFE70 <= r && r <= 0xFEFF || 0x10800 <= r && r <= 0x10FFF || 0x1E800 <= r && r <= 0x1EFFF
		switch {
		case r == utf8.RuneError && size == 1:
			out = fmt.Appendf(out, "\\x%02x", s[i])
		case strings.ContainsRune("\n\r\t\"\\", r):
			q := strconv.Quote(string(r))
			out = append(out, q[1:len(q)-1]...)
		case unicode.IsPrint(r) && !odd:
			out = utf8.AppendRune(out, r)
		case r < 0x10000:
			out = fmt.Appendf(out, "\\u%04x", r)
		default:
			out = fmt.Appendf(out, "\\U%08x", r)
		}
	}
	return string(append(out, '"'))
}

// encode makes JSON of a value.
func encode(v reflect.Value, as texts) any {
	switch v.Kind() {
	case reflect.Bool:
		return v.Bool()
	case reflect.Int, reflect.Int8, reflect.Int16, reflect.Int32, reflect.Int64:
		if n := v.Int(); -1<<53 <= n && n <= 1<<53 {
			return n
		}
		return strconv.FormatInt(v.Int(), 10)
	case reflect.Uint, reflect.Uint8, reflect.Uint16, reflect.Uint32, reflect.Uint64:
		if n := v.Uint(); n <= 1<<53 {
			return n
		}
		return strconv.FormatUint(v.Uint(), 10)
	case reflect.Float64:
		switch x := v.Float(); {
		case math.IsNaN(x):
			return "NaN"
		case math.IsInf(x, 1):
			return "Infinity"
		case math.IsInf(x, -1):
			return "-Infinity"
		case x == 0 && math.Signbit(x):
			return "-0"
		default:
			return json.Number(strconv.FormatFloat(x, 'g', -1, 64))
		}
	case reflect.String:
		s := v.String()
		switch as {
		case asBytes:
			return list(len(s), func(i int) reflect.Value { return reflect.ValueOf(s[i]) }, as)
		case inQuotes:
			return quoted(s)
		}
		return s
	case reflect.Slice, reflect.Array:
		return list(v.Len(), v.Index, as)
	case reflect.Struct:
		out := map[string]any{}
		for i := range v.NumField() {
			out[v.Type().Field(i).Name] = encode(v.Field(i), as)
		}
		return out
	case reflect.Interface:
		// Only `error` gets this far.
		if v.IsNil() {
			return "nil"
		}
		return "error"
	}
	panic("a result of type " + v.Type().String() + " can't be compared")
}
