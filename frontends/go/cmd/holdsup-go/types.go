package main

import (
	"encoding/json"
	"go/ast"
	"go/types"
	"reflect"
	"slices"
	"strconv"
)

type kind int

const (
	kUnit kind = iota
	kBool
	kInt
	kFloat
	kString // one of the strings that the program or a contract writes down
	kText   // any other string, as the list of its bytes, see texts.go
	kError  // nil or not nil, and nothing more
	kSlice
	kArray
	kStruct
	kTuple // several results
	kFunc  // one of several functions, see funcs.go. `fields` are its parameters, `of` its result, and n is 1 if it takes any number of them
)

// T is a Go type that can be translated exactly.
type T struct {
	k      kind
	bits   int
	signed bool
	of     *T
	n      int
	fields []field
}

type field struct {
	name string
	t    *T
}

var (
	tUnit   = &T{k: kUnit}
	tBool   = &T{k: kBool}
	tFloat  = &T{k: kFloat}
	tString = &T{k: kString}
	tText   = &T{k: kText}
	tError  = &T{k: kError}
	tGoInt  = &T{k: kInt, bits: 64, signed: true}
)

// How many items a slice built by the code can hold before the result is only bounded, and the longest array.
const (
	capacity  = 64
	arrayMost = 256
	// In bytes: one value, and what `make` asks for at once.
	valueMost = 512 << 10
	sliceMost = 16 << 20
)

func same(a, b *T) bool { return reflect.DeepEqual(a, b) }

func (t *T) has(k kind) bool {
	if t.k == kFunc {
		return k == kFunc || k == kSlice // which it could have taken with it
	}
	return t.k == k || t.of != nil && t.of.has(k) || slices.ContainsFunc(t.fields, func(f field) bool { return f.t.has(k) })
}

// strings collects every string that a value can be, in contracts that are read without texts. There are no others, because building one is refused.
// It is only complete when all code has been translated, and it is written out after that.
type stringSet struct{ names []string }

func (s *stringSet) add(name string) string {
	if !slices.Contains(s.names, name) {
		s.names = append(s.names, name)
	}
	return name
}

func (s *stringSet) MarshalJSON() ([]byte, error) { return json.Marshal(units(s.names)) }

func units(names []string) [][2]string {
	out := make([][2]string, len(names))
	for i, n := range names {
		out[i] = [2]string{n, "unit"}
	}
	return out
}

func (lw *lowerer) vir(t *T) any {
	switch t.k {
	case kUnit:
		return "unit"
	case kBool:
		return "bool"
	case kInt:
		return E{"bv": E{"bits": t.bits, "signed": t.signed}}
	case kFloat:
		return "f64"
	case kString:
		return E{"union": lw.strings}
	case kText:
		return E{"array": E{"elem": "int", "max": textMost, "text": "utf-8"}}
	case kError:
		return E{"union": units([]string{"nil", "error"})}
	case kFunc:
		return E{"union": lw.funcsOf(t)}
	case kSlice:
		return E{"array": E{"elem": lw.vir(t.of), "max": capacity}}
	case kArray:
		return E{"array": E{"elem": lw.vir(t.of), "max": t.n}}
	}
	fields := []any{}
	for _, f := range t.fields {
		fields = append(fields, []any{f.name, lw.vir(f.t)})
	}
	return E{"record": fields}
}

func (lw *lowerer) zero(t *T) E {
	switch t.k {
	case kUnit:
		return E{"unit": true}
	case kBool:
		return no
	case kInt:
		return bv(0, t)
	case kFloat:
		return num(0)
	case kString:
		return lw.str("")
	case kText:
		return lw.written("")
	case kError:
		return lw.err("nil")
	case kFunc:
		return E{"variant": "nil", "value": E{"unit": true}, "type": lw.vir(t)}
	case kSlice:
		return lw.array(t)
	case kArray:
		items := make([]E, t.n)
		for i := range items {
			items[i] = lw.zero(t.of)
		}
		return lw.array(t, items...)
	}
	fields := []any{}
	for _, f := range t.fields {
		fields = append(fields, []any{f.name, lw.zero(f.t)})
	}
	return E{"record": fields}
}

// small refuses values so large that Go may have no room for them.
func (b *body) small(t *T, at ast.Node) *T {
	if t.size() > valueMost {
		b.refuse(at, "a value of more than %d KB is not supported, because it may not fit in memory", valueMost>>10)
	}
	return t
}

// size is how many bytes a value takes at most. Go may put the fields of a struct closer together.
func (t *T) size() int {
	switch t.k {
	case kSlice:
		return 24
	case kString, kText, kError:
		return 16
	case kInt:
		return t.bits / 8
	case kBool:
		return 1
	case kArray:
		return t.n * t.of.size()
	case kStruct:
		all := 0
		for _, f := range t.fields {
			all += (f.t.size() + 7) / 8 * 8
		}
		return all
	}
	return 8
}

// typ is the type that the translator works with. It refuses whatever has no exact counterpart.
func (b *body) typ(t types.Type, at ast.Node) *T { return b.conv(t, at, 0) }

func (b *body) conv(t types.Type, at ast.Node, depth int) *T {
	t = types.Unalias(t)
	if p, ok := t.(*types.TypeParam); ok {
		if t = types.Unalias(b.info.real(p)); t == p {
			b.refuse(at, "the type `%s` is not known here", p)
		}
	}
	if types.Identical(t, types.Universe.Lookup("error").Type()) {
		return tError
	}
	if types.TypeString(t, nil) == "strings.Builder" {
		b.refuse(at, onlyBuilder)
	}
	if depth > 10 {
		b.refuse(at, "types that contain themselves are not supported yet")
	}
	switch u := under(t).(type) {
	case *types.Basic:
		switch info := u.Info(); {
		case info&types.IsBoolean != 0:
			return tBool
		case u.Kind() == types.Uintptr:
			b.refuse(at, "`uintptr` is not supported")
		case info&types.IsUntyped != 0 && info&types.IsNumeric != 0:
			b.refuse(at, "the type of this number is not known")
		case info&types.IsInteger != 0:
			if u.Kind() == types.Int || u.Kind() == types.Uint {
				b.en.notes[u.Name()+" has 64 bits"] = true
			}
			return &T{k: kInt, bits: int(b.sizes.Sizeof(u)) * 8, signed: info&types.IsUnsigned == 0}
		case u.Kind() == types.Float64:
			return tFloat
		case u.Kind() == types.Float32:
			b.refuse(at, "`float32` is not supported yet. Use `float64`")
		case info&types.IsString != 0:
			if b.texts {
				return tText
			}
			return tString
		}
	case *types.Slice:
		return &T{k: kSlice, of: b.conv(u.Elem(), at, depth+1)}
	case *types.Array:
		if u.Len() > arrayMost {
			b.refuse(at, "an array of more than %d items is not supported yet", arrayMost)
		}
		return b.small(&T{k: kArray, n: int(u.Len()), of: b.conv(u.Elem(), at, depth+1)}, at)
	case *types.Struct:
		if u.NumFields() == 0 {
			b.refuse(at, "a struct without fields is not supported yet")
		}
		out := &T{k: kStruct}
		for i := range u.NumFields() {
			f := u.Field(i)
			if f.Name() == "_" {
				b.refuse(at, "a struct with a field called `_` is not supported")
			}
			out.fields = append(out.fields, field{f.Name(), b.conv(f.Type(), at, depth+1)})
		}
		return b.small(out, at)
	case *types.Tuple:
		switch u.Len() {
		case 0:
			return tUnit
		case 1:
			return b.conv(u.At(0).Type(), at, depth)
		}
		out := &T{k: kTuple}
		for i := range u.Len() {
			out.fields = append(out.fields, field{strconv.Itoa(i), b.conv(u.At(i).Type(), at, depth+1)})
		}
		return out
	case *types.Pointer:
		b.refuse(at, "pointers are not supported yet")
	case *types.Map:
		b.refuse(at, "maps are not supported yet")
	case *types.Chan:
		b.refuse(at, "channels are not supported")
	case *types.Signature:
		return b.funcType(u, at, depth)
	case *types.Interface:
		b.refuse(at, "interfaces are not supported yet, except `error`")
	}
	b.refuse(at, "the type `%s` is not supported", t)
	return nil
}
