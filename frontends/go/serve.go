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
	"strconv"
	"time"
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
				fmt.Fprintln(os.Stderr, "the function used more than 1 GB of memory")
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
	returned := func(texts bool) any {
		switch len(results) {
		case 0:
			return nil
		case 1:
			return encode(results[0], texts)
		}
		return list(len(results), func(i int) reflect.Value { return results[i] }, texts)
	}
	reply = map[string]any{"allowed": true, "returned": returned(c.entry.Texts), "rules": rules}
	if c.entry.Texts {
		reply["shown"] = returned(false)
	}
	return reply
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
		v.SetString(text(raw))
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

func list(n int, at func(int) reflect.Value, texts bool) []any {
	out := make([]any, n)
	for i := range out {
		out[i] = encode(at(i), texts)
	}
	return out
}

// encode makes JSON of a value. With `texts`, a string becomes the list of its bytes.
func encode(v reflect.Value, texts bool) any {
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
		if s := v.String(); texts {
			return list(len(s), func(i int) reflect.Value { return reflect.ValueOf(s[i]) }, texts)
		}
		return v.String()
	case reflect.Slice, reflect.Array:
		return list(v.Len(), v.Index, texts)
	case reflect.Struct:
		out := map[string]any{}
		for i := range v.NumField() {
			out[v.Type().Field(i).Name] = encode(v.Field(i), texts)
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
