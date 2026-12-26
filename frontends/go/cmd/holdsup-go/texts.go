package main

import (
	"fmt"
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"math/big"
	"slices"
	"strconv"
	"strings"
	"unicode/utf8"
)

// Functions that make a text, or take any at all. A text is a list of its bytes there, and otherwise only one of the strings that somebody
// wrote down, which is far easier to prove. So each contract is read without texts first, and again with them if something needs that.
//
// The limits and most of the functions are those of frontends/typescript/src/texts.js. A text that gets longer than its limit meets the
// capacity limit of `push`, so it is never cut off. Each round of a loop does 8 bytes, so that 16 rounds are enough for all of them.

const (
	textMost   = 128 // bytes
	digitsMost = 16
)

var (
	tByte = &T{k: kInt, bits: 8}
	tRune = &T{k: kInt, bits: 32, signed: true}
)

const (
	onlyASCII  = "holdsup only knows what this does with ASCII here, because the other letters depend on the version of Unicode, and some of them can get here. For a string without them, the range is `holdsup.Texts{Max: 20, Last: '\\x7f'}`"
	needsTexts = "building a string is not supported here"
)

// wantTexts stops the translation of a contract that is read without texts.
func (b *body) wantTexts(at ast.Node) {
	if !b.texts {
		b.refuse(at, needsTexts)
	}
}

func (r *refusal) wantsTexts() bool { return r != nil && r.why == needsTexts }

// written is a text that is known.
func (lw *lowerer) written(s string) E {
	items := make([]E, len(s))
	for i := range items {
		items[i] = integer(int(s[i]))
	}
	return E{"array": items, "elem": "int", "max": textMost}
}

// spelled gives the text that an expression is, if that is known.
func spelled(e E) (string, bool) {
	items, ok := e["array"].([]E)
	if !ok || e["elem"] != "int" {
		return "", false
	}
	out := make([]byte, len(items))
	for i, x := range items {
		n, err := strconv.ParseUint(fmt.Sprint(x["int"]), 10, 8)
		if err != nil {
			return "", false
		}
		out[i] = byte(n)
	}
	return string(out), true
}

// all is `a && b && ...`, as a tree, because the core only reads JSON up to some depth.
func all(es []E) E {
	switch len(es) {
	case 0:
		return yes
	case 1:
		return es[0]
	}
	return and(all(es[:len(es)/2]), all(es[len(es)/2:]))
}

func add(a, b E) E { return op("int.add", a, b) }
func sub(a, b E) E { return op("int.sub", a, b) }
func lt(a, b E) E  { return op("int.lt", a, b) }
func le(a, b E) E  { return op("int.le", a, b) }
func at(xs, i E) E { return E{"index": i, "of": xs} }

// here says whether the known text `s` stands in `xs` from i on.
func here(xs E, s string, i E) E {
	tests := []E{and(le(integer(0), i), le(add(i, integer(len(s))), E{"len": xs}))}
	for k := range len(s) {
		tests = append(tests, op("int.eq", at(xs, add(i, integer(k))), integer(int(s[k]))))
	}
	return and(tests[0], all(tests[1:]))
}

// between says whether a byte is one from lo to hi.
func between(c E, lo, hi byte) E { return and(le(integer(int(lo)), c), le(c, integer(int(hi)))) }

func when(test E, do ...E) E { return E{"if": test, "then": do, "else": []E{}} }

// each is `for i := 0; i < end; i++ { do(i) }`. The core knows each i then, and so when the loop surely ends.
func each(end E, do func(i E) []E) []E {
	i := variable("i")
	body := []E{}
	for k := range 8 {
		i := i
		if k > 0 {
			i = add(i, integer(k))
		}
		body = append(body, when(lt(i, end), do(i)...))
	}
	return []E{{"let": "i", "type": "int", "value": integer(0)}, {"while": lt(i, end), "body": body, "step": []E{{"set": "i", "value": add(i, integer(8))}}}}
}

// within is n, which is surely from 0 to `most`. Written like this, the core knows that, too.
func within(n, most E) E {
	float := func(e E) E { return op("int.to_f64", e) }
	return op("f64.to_int", op("f64.js_max", num(0), op("f64.js_min", float(n), float(most))))
}

// text calls one of the functions below. As with other helpers, each line has its own. `s` is a text that the function is made for.
func (lw *lowerer) text(at ast.Node, what, s string, args ...E) E {
	file, line := lw.place(at.Pos())
	key := fmt.Sprintf("%s %q %s %d", what, s, file, line)
	name, ok := lw.helpers[key]
	if !ok {
		name = fmt.Sprintf("%s$%d", what, len(lw.helpers))
		lw.helpers[key] = name
		params, result, code := lw.textFunction(at, what, s)
		inLine(line, code)
		lw.functions = append(lw.functions, E{"name": name, "file": file, "line": line, "params": params, "result": result, "body": code})
	}
	out := E{"call": name, "args": args}
	if what != "part" {
		out["sure"] = true // It can't panic.
	}
	return out
}

func (lw *lowerer) textFunction(from ast.Node, what, s string) (params []any, result any, code []E) {
	text, count, truth := lw.vir(tText), "int", "bool"
	xs, ys, n, lo, hi, i, out := variable("xs"), variable("ys"), variable("n"), variable("lo"), variable("hi"), variable("i"), variable("out")
	take := func(names ...any) {
		for i := 0; i < len(names); i += 2 {
			params = append(params, []any{names[i], names[i+1]})
		}
	}
	size := E{"len": xs}
	let := func(name string, t any, from E) E { return E{"let": name, "type": t, "value": from} }
	set := func(name string, e E) E { return E{"set": name, "value": e} }
	begin := func(t any, from E) E { return E{"let": "out", "type": t, "value": from} }
	push := func(e E) []E { return []E{{"push": "out", "value": e}} }
	done := E{"return": out}
	answer := func(e E) []E { return []E{{"return": e}} }
	inner := func(what string, args ...E) E {
		e := lw.text(from, what, "", args...)
		delete(e, "sure") // which is only for the code around it
		return e
	}
	// units is each, but only for the bytes where something starts. `wide` says how many bytes it has, and they are left out after that.
	units := func(wide func(i E) E, do func(i, wide E) []E) []E {
		rest := variable("rest")
		return append([]E{let("rest", count, integer(1))}, each(size, func(i E) []E {
			first := append([]E{set("rest", wide(i))}, do(i, rest)...)
			return []E{set("rest", sub(rest, integer(1))), when(le(rest, integer(0)), first...)}
		})...)
	}
	letters := func(do func(i, wide E) []E) []E {
		return units(func(i E) E { return inner("width", xs, i) }, do)
	}
	known := func(i E) E { return cond(here(xs, s, i), integer(len(s)), integer(1)) }
	list := &T{k: kSlice, of: tText}
	result = text
	switch what {
	case "digits":
		// A whole number in base 10 or 16, with a `-` in front of a negative one.
		take("n", count)
		base, _ := new(big.Int).SetString(s, 10)
		m := variable("m")
		power := func(k int) E {
			return E{"int": new(big.Int).Exp(base, big.NewInt(int64(k)), nil).String()}
		}
		digit := func(d E) E {
			if s == "10" {
				return add(integer('0'), d)
			}
			return cond(lt(d, integer(10)), add(integer('0'), d), add(integer('a'-10), d))
		}
		write := func(k int, items ...E) []E {
			for i := range k {
				d := m
				if i < k-1 {
					d = op("int.floordiv", d, power(k-1-i))
				}
				if i > 0 {
					d = op("int.floormod", d, power(1))
				}
				items = append(items, digit(d))
			}
			return answer(E{"array": items, "elem": "int", "max": textMost})
		}
		negative := lt(n, integer(0))
		code = []E{{"let": "m", "type": count, "value": cond(negative, op("int.neg", n), n)}}
		for k := 1; k <= digitsMost; k++ {
			code = append(code, when(lt(m, power(k)), E{"if": negative, "then": write(k, integer('-')), "else": write(k)}))
		}
		code = append(code, E{"gap": fmt.Sprintf("a whole number with more than %d digits is not written out yet", digitsMost)})
	case "concat":
		take("xs", text, "ys", text)
		code = append(append([]E{begin(text, xs)}, each(E{"len": ys}, func(i E) []E { return push(at(ys, i)) })...), done)
	case "append":
		// xs + s
		take("xs", text)
		code = []E{begin(text, xs)}
		for k := range len(s) {
			code = append(code, push(integer(int(s[k])))...)
		}
		code = append(code, done)
	case "part":
		// xs[lo:hi]. The capacity of a string is its length.
		take("xs", text, "lo", count, "hi", count)
		code = []E{{"if": and(and(le(integer(0), lo), le(lo, hi)), le(hi, size)), "then": []E{}, "else": []E{{"fail": "index", "msg": "slice bounds out of range"}}}, begin(text, lw.written(""))}
		code = append(append(code, each(within(sub(hi, lo), size), func(i E) []E { return push(at(xs, add(lo, i))) })...), done)
	case "filler":
		// What `xs` needs to be `n` bytes long: `ys` as often as it fits, and the start of it.
		take("xs", text, "n", count, "ys", text)
		code = []E{begin(text, lw.written("")), when(op("int.eq", E{"len": ys}, integer(0)), done)}
		code = append(append(code, each(sub(n, size), func(i E) []E { return push(at(ys, op("int.floormod", i, E{"len": ys}))) })...), done)
	case "stands":
		// Whether `ys` stands in `xs` from n on.
		take("xs", text, "ys", text, "n", count)
		result = truth
		code = []E{{"if": and(le(integer(0), n), le(add(n, E{"len": ys}), size)), "then": []E{}, "else": answer(no)}}
		code = append(append(code, each(E{"len": ys}, func(i E) []E {
			return []E{{"if": op("int.eq", at(xs, add(n, i)), at(ys, i)), "then": []E{}, "else": answer(no)}}
		})...), answer(yes)...)
	case "is":
		take("xs", text)
		result = truth
		code = answer(and(op("int.eq", size, integer(len(s))), here(xs, s, integer(0))))
	case "starts":
		take("xs", text)
		result = truth
		code = answer(here(xs, s, integer(0)))
	case "ends":
		take("xs", text)
		result = truth
		code = answer(here(xs, s, sub(size, integer(len(s)))))
	case "find":
		// The first place where `s` stands in `xs`, or -1. It can stand at the end, if it is empty.
		take("xs", text)
		result = count
		code = append(each(sub(add(size, integer(1)), integer(len(s))), func(i E) []E { return []E{when(here(xs, s, i), answer(i)...)} }), answer(integer(-1))...)
	case "before":
		// xs < ys
		take("xs", text, "ys", text)
		result = truth
		code = append(each(cond(lt(size, E{"len": ys}), size, E{"len": ys}), func(i E) []E {
			return []E{when(lt(at(xs, i), at(ys, i)), answer(yes)...), when(lt(at(ys, i), at(xs, i)), answer(no)...)}
		}), answer(lt(size, E{"len": ys}))...)
	case "ascii":
		// `xs`, if that has nothing but ASCII in it.
		take("xs", text)
		code = append(each(size, func(i E) []E { return []E{when(lt(integer(127), at(xs, i)), E{"gap": onlyASCII})} }), answer(xs)...)
	case "lower", "upper", "swap":
		// Each byte becomes another one, or stays. `swap` puts the second byte of `s` where the first one is.
		take("xs", text)
		code = append(append([]E{begin(text, xs)}, each(size, func(i E) []E {
			c := at(xs, i)
			test, to := no, c
			switch what {
			case "lower":
				test, to = between(c, 'A', 'Z'), add(c, integer(32))
			case "upper":
				test, to = between(c, 'a', 'z'), sub(c, integer(32))
			case "swap":
				test, to = op("int.eq", c, integer(int(s[0]))), integer(int(s[1]))
			}
			return []E{when(test, E{"set_index": "out", "index": i, "value": to})}
		})...), done)
	case "replace":
		// `ys` instead of each `s`, which isn't empty.
		take("xs", text, "ys", text)
		body := []E{}
		for range 8 {
			body = append(body, when(lt(i, size), E{"if": here(xs, s, i),
				"then": []E{{"set": "out", "value": inner("concat", out, ys)}, {"set": "i", "value": add(i, integer(len(s)))}},
				"else": append(push(at(xs, i)), E{"set": "i", "value": add(i, integer(1))})}))
		}
		code = []E{begin(text, lw.written("")), {"let": "i", "type": count, "value": integer(0)}, {"while": lt(i, size), "body": body, "step": []E{}}, done}
	case "trim":
		// Without the bytes of `s` at both ends, or at the start only, or at the end only.
		take("xs", text, "start", truth, "end", truth)
		// The first byte that stays, and the place behind the last one.
		code = []E{{"let": "lo", "type": count, "value": size}, {"let": "hi", "type": count, "value": integer(0)}}
		code = append(code, each(size, func(i E) []E {
			return []E{when(not(oneOfThese(at(xs, i), s)), when(lt(i, lo), E{"set": "lo", "value": i}), E{"set": "hi", "value": add(i, integer(1))})}
		})...)
		if s == "" {
			// Without white space, as Go sees it.
			code = append(code[:2], units(func(i E) E { return inner("space", xs, i) }, func(i, wide E) []E {
				return []E{when(le(wide, integer(0)), when(lt(i, lo), E{"set": "lo", "value": i}), E{"set": "hi", "value": add(i, integer(1))})}
			})...)
		}
		code = append(code, when(not(variable("start")), E{"set": "lo", "value": integer(0)}), when(not(variable("end")), E{"set": "hi", "value": size}))
		code = append(code, answer(cond(lt(lo, hi), inner("part", xs, lo, hi), lw.written("")))...)
	case "join":
		texts := &T{k: kSlice, of: tText}
		take("xs", lw.vir(texts), "ys", text)
		code = append(append([]E{begin(text, lw.written(""))}, each(size, func(i E) []E {
			return []E{when(lt(integer(0), i), E{"set": "out", "value": inner("concat", out, ys)}), {"set": "out", "value": inner("concat", out, at(xs, i))}}
		})...), done)
	case "findLast":
		take("xs", text)
		result = count
		code = append([]E{let("n", count, integer(-1))}, each(sub(add(size, integer(1)), integer(len(s))), func(i E) []E { return []E{when(here(xs, s, i), set("n", i))} })...)
		code = append(code, answer(n)...)
	case "search":
		// The same for a text that isn't known.
		take("xs", text, "ys", text)
		result = count
		code = append(each(sub(add(size, integer(1)), E{"len": ys}), func(i E) []E { return []E{when(inner("stands", xs, ys, i), answer(i)...)} }), answer(integer(-1))...)
	case "findAny":
		// The first byte that is one of those in `s`, or -1.
		take("xs", text)
		result = count
		code = append(each(size, func(i E) []E { return []E{when(oneOfThese(at(xs, i), s), answer(i)...)} }), answer(integer(-1))...)
	case "count":
		// How often `s` stands in `xs`, which isn't empty.
		take("xs", text)
		result = count
		code = append([]E{let("n", count, integer(0))}, units(known, func(i, _ E) []E {
			return []E{when(here(xs, s, i), set("n", add(n, integer(1))))}
		})...)
		code = append(code, answer(n)...)
	case "split", "fields":
		// What stands between each `s`, which isn't empty, or between white space.
		take("xs", text)
		result = lw.vir(list)
		word := variable("word")
		cut := []E{{"push": "out", "value": word}, set("word", lw.written(""))}
		add := func(i E) E { return E{"push": "word", "value": at(xs, i)} }
		code = []E{begin(result, lw.array(list)), let("word", text, lw.written(""))}
		if what == "split" {
			code = append(append(code, units(known, func(i, _ E) []E {
				return []E{{"if": here(xs, s, i), "then": cut, "else": []E{add(i)}}}
			})...), cut[0], done)
			break
		}
		some := lt(integer(0), E{"len": word})
		code = append(code, units(func(i E) E { return inner("space", xs, i) }, func(i, wide E) []E {
			return []E{{"if": lt(integer(0), wide), "then": []E{when(some, cut...)}, "else": []E{add(i)}}}
		})...)
		code = append(code, when(some, cut...), done)
	case "width":
		// How many bytes the character at i has. A byte that is not part of one counts as one, and `rune` gives U+FFFD for it.
		take("xs", text, "i", count)
		result = count
		c, next := at(xs, i), at(xs, add(i, integer(1)))
		more := func(n int) E {
			tests := []E{lt(add(i, integer(n)), size)}
			for k := 1; k <= n; k++ {
				tests = append(tests, between(at(xs, add(i, integer(k))), 0x80, 0xBF))
			}
			return and(tests[0], all(tests[1:]))
		}
		// The second byte has narrower limits after four of the first ones: no longer form than needed, no surrogates, and nothing above U+10FFFF.
		limits := func(first, lo, hi byte) E {
			return or(not(op("int.eq", c, integer(int(first)))), between(next, lo, hi))
		}
		code = []E{
			when(lt(c, integer(0xC2)), answer(integer(1))...),
			when(lt(c, integer(0xE0)), answer(cond(more(1), integer(2), integer(1)))...),
			when(lt(c, integer(0xF0)), answer(cond(and(more(2), and(limits(0xE0, 0xA0, 0xBF), limits(0xED, 0x80, 0x9F))), integer(3), integer(1)))...),
			when(lt(c, integer(0xF5)), answer(cond(and(more(3), and(limits(0xF0, 0x90, 0xBF), limits(0xF4, 0x80, 0x8F))), integer(4), integer(1)))...),
			{"return": integer(1)},
		}
	case "rune":
		// The character at i, which has so many bytes.
		take("xs", text, "i", count, "wide", count)
		result = count
		wide := variable("wide")
		code = []E{when(op("int.eq", wide, integer(1)), answer(cond(lt(at(xs, i), integer(0x80)), at(xs, i), integer(utf8.RuneError)))...)}
		for k, first := range []int{0xC0, 0xE0, 0xF0} {
			value := sub(at(xs, i), integer(first))
			for j := range k + 1 {
				value = add(op("int.mul", value, integer(64)), sub(at(xs, add(i, integer(j+1))), integer(0x80)))
			}
			code = append(code, when(op("int.eq", wide, integer(k+2)), answer(value)...))
		}
		code = append(code, answer(integer(utf8.RuneError))...)
	case "space":
		// How many bytes the white space at i has, or 0. Its characters are those of unicode.IsSpace.
		take("xs", text, "i", count)
		result = count
		code = []E{when(lt(at(xs, i), integer(0x80)), answer(cond(oneOfThese(at(xs, i), "\t\n\v\f\r "), integer(1), integer(0)))...)}
		for _, r := range wideSpaces {
			code = append(code, when(here(xs, string(r), i), answer(integer(utf8.RuneLen(r)))...))
		}
		code = append(code, answer(integer(0))...)
	case "runeCount", "valid":
		take("xs", text)
		if what == "valid" {
			result = truth
			code = letters(func(i, wide E) []E {
				return []E{when(and(op("int.eq", wide, integer(1)), le(integer(0x80), at(xs, i))), answer(no)...)}
			})
			code = append(code, answer(yes)...)
			break
		}
		result = count
		code = append([]E{let("n", count, integer(0))}, letters(func(_, _ E) []E { return []E{set("n", add(n, integer(1)))} })...)
		code = append(code, answer(n)...)
	case "bytes":
		take("xs", text)
		t := &T{k: kSlice, of: tByte}
		result = lw.vir(t)
		code = append(append([]E{begin(result, lw.array(t))}, each(size, func(i E) []E { return push(fromInt(at(xs, i), tByte)) })...), done)
	case "runes":
		take("xs", text)
		t := &T{k: kSlice, of: tRune}
		result = lw.vir(t)
		code = append(append([]E{begin(result, lw.array(t))}, letters(func(i, wide E) []E { return push(fromInt(inner("rune", xs, i, wide), tRune)) })...), done)
	case "ofBytes":
		take("xs", lw.vir(&T{k: kSlice, of: tByte}))
		code = append(append([]E{begin(text, lw.written(""))}, each(size, func(i E) []E { return push(op("bv.to_int", at(xs, i))) })...), done)
	case "ofRunes":
		take("xs", lw.vir(&T{k: kSlice, of: tRune}))
		code = append(append([]E{begin(text, lw.written(""))}, each(size, func(i E) []E {
			return encoded(op("bv.to_int", at(xs, i)), func(bytes ...E) (out []E) {
				for _, c := range bytes {
					out = append(out, push(c)...)
				}
				return
			})
		})...), done)
	case "character":
		take("n", count)
		code = encoded(n, func(bytes ...E) []E { return answer(E{"array": bytes, "elem": "int", "max": textMost}) })
	case "parse":
		// A whole number in base 10, as strconv.ParseInt and ParseUint read it. `s` is how many bits it can have, with a `-` if it can be negative.
		take("xs", text)
		digits, signed := strings.CutPrefix(s, "-")
		bits, _ := strconv.Atoi(digits)
		t := &T{k: kInt, bits: 64, signed: signed}
		result = lw.vir(orError(t))
		gives := func(v E, err string) []E {
			return answer(E{"record": []any{[]any{"0", v}, []any{"1", lw.err(err)}}})
		}
		power := func(n int) *big.Int { return new(big.Int).Lsh(big.NewInt(1), uint(n)) }
		number := func(n *big.Int) E { return E{"int": n.String()} }
		total, minus, sign := variable("total"), variable("minus"), variable("sign")
		most := new(big.Int).Sub(power(bits), big.NewInt(1))
		tooLarge := func(n *big.Int) []E { return gives(bigBv(n.String(), t), "error") }
		var large []E
		if signed {
			large = []E{{"if": minus, "then": tooLarge(new(big.Int).Neg(power(bits - 1))), "else": tooLarge(new(big.Int).Sub(power(bits-1), big.NewInt(1)))}}
		} else {
			large = tooLarge(most)
		}
		is := func(c byte) E {
			return and(E{"bool": signed}, and(lt(integer(0), size), op("int.eq", at(xs, integer(0)), integer(int(c)))))
		}
		code = []E{let("total", count, integer(0)), let("minus", truth, is('-')), let("sign", truth, or(minus, is('+')))}
		code = append(code, when(le(size, cond(sign, integer(1), integer(0))), gives(bv(0, t), "error")...))
		// A number that is too large counts before what comes behind it.
		code = append(code, each(size, func(i E) []E {
			c := at(xs, i)
			return []E{when(not(and(sign, op("int.eq", i, integer(0)))),
				when(not(between(c, '0', '9')), gives(bv(0, t), "error")...),
				set("total", add(op("int.mul", total, integer(10)), sub(c, integer('0')))),
				when(lt(number(most), total), large...))}
		})...)
		if signed {
			code = append(code, when(lt(cond(minus, number(power(bits-1)), sub(number(power(bits-1)), integer(1))), total), large...), when(minus, set("total", op("int.neg", total))))
		}
		code = append(code, gives(fromWhole(total, t), "nil")...)
	default:
		panic("no function for texts is called " + what)
	}
	return params, result, code
}

// wideSpaces are the characters of unicode.IsSpace above ASCII.
var wideSpaces = []rune("\u0085\u00a0\u1680\u2000\u2001\u2002\u2003\u2004\u2005\u2006\u2007\u2008\u2009\u200a\u2028\u2029\u202f\u205f\u3000")

// oneOfThese says whether a number is one of the characters of a text.
func oneOfThese(c E, s string) E {
	tests := no
	for _, r := range s {
		tests = or(tests, op("int.eq", c, integer(int(r))))
	}
	return tests
}

// encoded gives the bytes of a character to `use`. Whatever is none becomes U+FFFD.
func encoded(n E, use func(bytes ...E) []E) []E {
	digit := func(k int) E {
		return add(integer(0x80), op("int.floormod", op("int.floordiv", n, integer(1<<(6*k))), integer(64)))
	}
	first := func(mark, k int) E { return add(integer(mark), op("int.floordiv", n, integer(1<<(6*k)))) }
	wrong := or(or(lt(n, integer(0)), lt(integer(utf8.MaxRune), n)), and(le(integer(0xD800), n), le(n, integer(0xDFFF))))
	choice := func(test E, then, otherwise []E) []E { return []E{{"if": test, "then": then, "else": otherwise}} }
	return choice(wrong, use(integer(0xEF), integer(0xBF), integer(0xBD)),
		choice(lt(n, integer(0x80)), use(n),
			choice(lt(n, integer(0x800)), use(first(0xC0, 1), digit(0)),
				choice(lt(n, integer(0x10000)), use(first(0xE0, 2), digit(1), digit(0)),
					use(first(0xF0, 3), digit(2), digit(1), digit(0))))))
}

// orError is the type of the results of strconv.Atoi and the like.
func orError(t *T) *T { return &T{k: kTuple, fields: []field{{"0", t}, {"1", tError}}} }

// fromWhole is any `int` that fits as a Go integer of 64 bits.
func fromWhole(n E, t *T) E {
	half := integer(1 << 32)
	upper, lower := op("f64.to_int32", op("int.to_f64", op("int.floordiv", n, half))), op("f64.to_uint32", op("int.to_f64", op("int.floormod", n, half)))
	whole := op("bv.add", op("bv.mul", cast(upper, t), bv(1<<32, t)), cast(lower, t)) // The solver can take these for whole numbers, unlike shifts.
	return cond(and(le(integer(-1<<31), n), lt(n, integer(1<<31))), fromInt(n, t), whole)
}

// The rest is about Go code.

// asText gives a value that Go can only have as a text.
func asText(e E) value { return value{e: e, t: tText} }

func asInt(n E, t *T) value { return value{e: fromInt(n, t), t: t, n: n} }

// fromInt is a small `int` as a Go integer.
func fromInt(n E, t *T) E { return cast(op("f64.to_int32", op("int.to_f64", n)), t) }

// glue is x + y.
func (b *body) glue(at ast.Node, x, y E) E {
	s, known := spelled(x)
	t, end := spelled(y)
	switch {
	case known && end && len(s)+len(t) <= textMost:
		return b.written(s + t)
	case known && s == "":
		return y
	case end && t == "":
		return x
	case end:
		return b.text(at, "append", t, x)
	}
	return b.text(at, "concat", "", x, y)
}

func (b *body) sameText(at ast.Node, x, y E) E {
	if s, ok := spelled(y); ok {
		return b.text(at, "is", s, x)
	}
	if s, ok := spelled(x); ok {
		return b.text(at, "is", s, y)
	}
	return b.share(x, func(x E) E {
		return b.share(y, func(y E) E {
			return and(op("int.eq", E{"len": x}, E{"len": y}), b.text(at, "stands", "", x, y, integer(0)))
		})
	})
}

// starts says whether x starts with y, or ends with it.
func (b *body) starts(at ast.Node, x, y E, end bool) E {
	if s, ok := spelled(y); ok && end {
		return b.text(at, "ends", s, x)
	} else if ok {
		return b.text(at, "starts", s, x)
	}
	if !end {
		return b.text(at, "stands", "", x, y, integer(0))
	}
	return b.share(x, func(x E) E {
		return b.share(y, func(y E) E { return b.text(at, "stands", "", x, y, sub(E{"len": x}, E{"len": y})) })
	})
}

// ascii is a text that must not have other characters in it.
func (b *body) ascii(at ast.Node, x E) E {
	if s, ok := spelled(x); ok && strings.IndexFunc(s, func(r rune) bool { return r >= utf8.RuneSelf }) < 0 {
		return x
	}
	return b.text(at, "ascii", "", x)
}

// pad makes a text at least n characters long, with `by` in front of it or behind it.
func (b *body) pad(at ast.Node, x E, n int, by string, behind bool) E {
	return b.share(x, func(x E) E {
		// How many bytes that is.
		size := add(integer(n), sub(E{"len": x}, b.text(at, "runeCount", "", x)))
		more := b.text(at, "filler", "", x, size, b.written(by))
		if behind {
			return b.glue(at, x, more)
		}
		return b.glue(at, more, x)
	})
}

func (b *body) digits(at ast.Node, n E, base string) E { return b.text(at, "digits", base, n) }

// shown is what `%v` makes of a value.
func (b *body) shown(at ast.Expr, v value) E {
	b.printable(at, v)
	switch v.t.k {
	case kText:
		return v.e
	case kInt:
		return b.digits(at, v.int(), "10")
	case kBool:
		return cond(v.e, b.written("true"), b.written("false"))
	}
	b.refuse(at, "writing a `%s` into a string is not supported yet", b.info.TypeOf(at))
	return nil
}

// printable refuses a value whose type can say how it is printed.
func (b *body) printable(at ast.Expr, v value) {
	if !b.methodless(at) {
		b.refuse(at, "`%s` has methods, which can print it in another way. Call the one that you mean, as in `%s.String()`, or convert it to a plain type", b.info.TypeOf(at), types.ExprString(at))
	}
}

// format is fmt.Sprintf(format, args...). Whatever Go would write as an error, such as `%!d(string=x)`, is refused.
func (b *body) format(e *ast.CallExpr, args []ast.Expr, values []value) E {
	first := args[0]
	tv := b.info.About(first).Value
	if tv == nil {
		b.refuse(first, "a format is only supported if it is a constant")
	}
	format := constant.StringVal(tv)
	out := b.written("")
	add := func(x E) { out = b.glue(e, out, x) }
	next := 1
	for format != "" {
		plain, rest, some := strings.Cut(format, "%")
		if plain != "" {
			add(b.constant(constant.MakeString(plain), tText, first).e)
		}
		if !some {
			break
		}
		n := strings.IndexFunc(rest, func(r rune) bool { return !strings.ContainsRune("+-# 0123456789.*[]", r) })
		if n < 0 {
			b.refuse(first, "this format ends in the middle of a verb")
		}
		verb, how := rest[n], rest[:n]
		format = rest[n+1:]
		if verb == '%' && how == "" {
			add(b.written("%"))
			continue
		}
		whole := "%" + how + string(verb)
		if next >= len(args) {
			b.refuse(e, "there is no value for `%s`", whole)
		}
		at, v := args[next], values[next]
		next++
		b.printable(at, v)
		behind, zeros, plus := false, false, false
		switch {
		case strings.HasPrefix(how, "-"):
			behind, how = true, how[1:]
		case strings.HasPrefix(how, "0"):
			zeros, how = true, how[1:]
		case strings.HasPrefix(how, "+"):
			// For `%+v`, Go takes the flag as a wish for the names of fields, and no number gets a sign.
			plus, how = verb != 'v', how[1:]
		}
		width := 0
		if how != "" {
			w, err := strconv.ParseUint(how, 10, 16)
			if err != nil || how[0] == '0' || w > textMost {
				b.refuse(first, "`%s` is not supported yet. A verb can have one of the flags `-`, `0` and `+`, and a width up to %d", whole, textMost)
			}
			width = int(w)
		}
		var text E
		kind := v.t.k
		switch {
		case (verb == 'd' || verb == 'v' || verb == 'x') && kind == kInt:
			base := "10"
			if verb == 'x' {
				base = "16"
			}
			if zeros || plus {
				// The sign comes before the zeros.
				text = b.share(v.int(), func(n E) E {
					sign := ""
					if plus {
						sign = "+"
					}
					fill := func(n E, sign string, width int) E {
						x := b.digits(at, n, base)
						if zeros && width > 0 {
							x = b.pad(at, x, width, "0", false)
						}
						return b.glue(at, b.written(sign), x)
					}
					return cond(lt(n, integer(0)), fill(op("int.neg", n), "-", width-1), fill(n, sign, width))
				})
			} else {
				text = b.digits(at, v.int(), base)
			}
		case (verb == 's' || verb == 'v') && kind == kText && !zeros && !plus:
			text = v.e
		case (verb == 't' || verb == 'v') && kind == kBool && !zeros && !plus:
			text = b.shown(at, v)
		case verb == 'c' && kind == kInt && !zeros && !plus:
			text = b.character(at, v)
		case kind == kFloat:
			b.refuse(first, "`%s` for a `float64` is not supported, because its rounding isn't modelled. Work in whole cents or the like, and write `%%d.%%02d`", whole)
		default:
			b.refuse(first, "`%s` is not supported yet for a `%s`. Whole numbers can have `%%d`, `%%x`, `%%c` and `%%v`, strings `%%s` and `%%v`, booleans `%%t` and `%%v`", whole, b.info.TypeOf(at))
		}
		if width > 0 && !zeros {
			text = b.pad(at, text, width, " ", behind)
		}
		add(text)
	}
	if next < len(args) {
		b.refuse(args[next], "the format has no place for this value")
	}
	return out
}

// ofUTF8 are the functions of that package that stand for a whole loop here. The others are read from their source.
var ofUTF8 = map[string]bool{"unicode/utf8.RuneCountInString": true, "unicode/utf8.ValidString": true, "unicode/utf8.DecodeRuneInString": true}

// texts translates the functions of strings, strconv and fmt that make or read a text.
func (b *body) textLibrary(e *ast.CallExpr, name string) (value, bool) {
	if id, method := b.writesTo(e); method == "String" || method == "Len" {
		b.look(id)
		b.settle(e.Fun)
		is := variable(b.vars[b.info.ObjectOf(id)].name)
		if method == "String" {
			return asText(is), true
		}
		return asInt(E{"len": is}, tGoInt), true
	} else if method != "" {
		b.refuse(e, "`%s` is only supported as a statement of its own", method)
	}
	short, _ := strings.CutPrefix(name, "strings.")
	switch name {
	case "strconv.Itoa", "strconv.FormatInt", "strconv.FormatUint", "strconv.FormatBool", "fmt.Sprintf", "fmt.Sprint",
		"strings.HasPrefix", "strings.HasSuffix", "strings.Contains", "strings.Index", "strings.LastIndex", "strings.IndexByte", "strings.TrimPrefix", "strings.TrimSuffix",
		"strings.Repeat", "strings.Join", "strings.ReplaceAll", "strings.ToLower", "strings.ToUpper", "strings.TrimSpace",
		"strings.Trim", "strings.TrimLeft", "strings.TrimRight", "strings.ContainsAny", "strings.IndexAny", "strings.ContainsRune", "strings.IndexRune",
		"strings.Count", "strings.Split", "strings.Fields", "strings.Cut", "strings.EqualFold", "strconv.Atoi", "strconv.ParseInt", "strconv.ParseUint":
	default:
		if !ofUTF8[name] {
			return value{}, false
		}
	}
	b.wantTexts(e)
	args := b.values(e, e.Args)
	truth := func(e E) (value, bool) { return value{e: e, t: tBool}, true }
	known := func(i int) string {
		s, ok := spelled(args[i].e)
		if !ok {
			b.refuse(e.Args[i], "`%s` is only supported with a text that is written out here", name)
		}
		return s
	}
	// Go works them all out before it calls the function, and here some are needed twice.
	all := func(use func(xs []E) E) E {
		xs := make([]E, len(args))
		var from func(i int) E
		from = func(i int) E {
			if i == len(xs) {
				return use(xs)
			}
			if _, ok := spelled(args[i].e); ok {
				xs[i] = args[i].e
				return from(i + 1)
			}
			v := args[i].e
			if args[i].t.k == kInt {
				v = args[i].int()
			}
			return b.share(v, func(x E) E { xs[i] = x; return from(i + 1) })
		}
		return from(0)
	}
	switch name {
	case "strconv.Itoa":
		return asText(b.digits(e, args[0].int(), "10")), true
	case "strconv.FormatInt", "strconv.FormatUint":
		base := ""
		if v := b.info.About(e.Args[1]).Value; v != nil {
			base = v.ExactString()
		}
		if base != "10" && base != "16" {
			b.refuse(e.Args[1], "`%s` is only supported with base 10 or 16, written out", name)
		}
		return asText(b.digits(e, args[0].int(), base)), true
	case "strconv.FormatBool":
		return asText(b.shown(e.Args[0], args[0])), true
	case "fmt.Sprintf":
		return asText(b.format(e, e.Args, args)), true
	case "fmt.Sprint":
		return asText(b.sprint(e, e.Args, args)), true
	case "strconv.Atoi":
		return value{e: b.text(e, "parse", "-64", args[0].e), t: orError(tGoInt)}, true
	case "strconv.ParseInt", "strconv.ParseUint":
		base, bits := b.info.About(e.Args[1]).Value, b.info.About(e.Args[2]).Value
		if base == nil || base.ExactString() != "10" || bits == nil || constant.Sign(bits) < 0 || constant.Compare(constant.MakeInt64(64), token.LSS, bits) {
			b.refuse(e, "`%s` is only supported with base 10 and up to 64 bits, both written out", name)
		}
		t, size := tGoInt, bits.ExactString()
		if size == "0" {
			size = "64"
		}
		if name == "strconv.ParseUint" {
			t = &T{k: kInt, bits: 64}
		} else {
			if size == "1" {
				b.refuse(e, "`%s` is not supported for a number with 1 bit. Go accepts every negative number there, also `-5`", name)
			}
			size = "-" + size
		}
		return value{e: b.text(e, "parse", size, args[0].e), t: orError(t)}, true
	case "unicode/utf8.RuneCountInString":
		return asInt(b.text(e, "runeCount", "", args[0].e), tGoInt), true
	case "unicode/utf8.ValidString":
		return truth(b.text(e, "valid", "", args[0].e))
	case "unicode/utf8.DecodeRuneInString":
		return value{t: &T{k: kTuple, fields: []field{{"0", tRune}, {"1", tGoInt}}}, e: all(func(x []E) E {
			pair := func(r, size E) E {
				return E{"record": []any{[]any{"0", fromInt(r, tRune)}, []any{"1", fromInt(size, tGoInt)}}}
			}
			return cond(op("int.eq", E{"len": x[0]}, integer(0)), pair(integer(utf8.RuneError), integer(0)), b.share(b.text(e, "width", "", x[0], integer(0)), func(wide E) E {
				return pair(b.text(e, "rune", "", x[0], integer(0), wide), wide)
			}))
		})}, true
	}
	// place gives the first place of the second text in the first one, or -1.
	place := func(xs, ys E) E {
		if s, ok := spelled(ys); ok {
			return b.text(e, "find", s, xs)
		}
		return b.text(e, "search", "", xs, ys)
	}
	ascii := func(i int) string {
		s := known(i)
		if strings.IndexFunc(s, func(r rune) bool { return r >= utf8.RuneSelf }) >= 0 {
			b.refuse(e.Args[i], "`%s` is only supported for ASCII characters", name)
		}
		return s
	}
	switch short {
	case "HasPrefix", "HasSuffix":
		return truth(b.starts(e, args[0].e, args[1].e, short == "HasSuffix"))
	case "Contains":
		return truth(le(integer(0), place(args[0].e, args[1].e)))
	case "Index":
		return asInt(place(args[0].e, args[1].e), tGoInt), true
	case "LastIndex":
		return asInt(b.text(e, "findLast", known(1), args[0].e), tGoInt), true
	case "ContainsAny":
		return truth(le(integer(0), b.text(e, "findAny", ascii(1), args[0].e)))
	case "IndexAny":
		return asInt(b.text(e, "findAny", ascii(1), args[0].e), tGoInt), true
	case "ContainsRune", "IndexRune":
		v := b.info.About(e.Args[1]).Value
		if v == nil {
			b.refuse(e.Args[1], "`%s` is only supported with a character that is written out here", name)
		}
		// U+FFFD also stands for any broken byte there.
		r, _ := constant.Int64Val(constant.ToInt(v))
		if !utf8.ValidRune(rune(r)) || r == utf8.RuneError {
			b.refuse(e.Args[1], "`%s` is only supported for a valid character other than U+FFFD. `utf8.ValidString` finds broken ones", name)
		}
		at := b.text(e, "find", string(rune(r)), args[0].e)
		if short == "ContainsRune" {
			return truth(le(integer(0), at))
		}
		return asInt(at, tGoInt), true
	case "Count", "Split":
		s := known(1)
		if s == "" {
			b.refuse(e.Args[1], "`%s` is not supported for an empty text", name)
		}
		if short == "Count" {
			return asInt(b.text(e, "count", s, args[0].e), tGoInt), true
		}
		return value{e: b.text(e, "split", s, args[0].e), t: &T{k: kSlice, of: tText}}, true
	case "Fields":
		return value{e: b.text(e, "fields", "", args[0].e), t: &T{k: kSlice, of: tText}}, true
	case "Cut":
		return value{t: &T{k: kTuple, fields: []field{{"0", tText}, {"1", tText}, {"2", tBool}}}, e: all(func(x []E) E {
			return b.share(place(x[0], x[1]), func(i E) E {
				size, cut := E{"len": x[0]}, E{"len": x[1]}
				if s, ok := spelled(x[1]); ok {
					cut = integer(len(s))
				}
				part := func(lo, hi E) E {
					e := b.text(e, "part", "", x[0], lo, hi)
					e["sure"] = true
					return e
				}
				three := func(before, after, found E) E {
					return E{"record": []any{[]any{"0", before}, []any{"1", after}, []any{"2", found}}}
				}
				return cond(lt(i, integer(0)), three(x[0], b.written(""), no), three(part(integer(0), i), part(add(i, cut), size), yes))
			})
		})}, true
	case "EqualFold":
		lower := func(i int) E { return b.text(e, "lower", "", b.ascii(e, args[i].e)) }
		return truth(b.sameText(e, lower(0), lower(1)))
	case "IndexByte":
		v := b.info.About(e.Args[1]).Value
		if v == nil {
			b.refuse(e.Args[1], "`%s` is only supported with a byte that is written out here", name)
		}
		n, _ := constant.Uint64Val(constant.ToInt(v))
		return asInt(b.text(e, "find", string([]byte{byte(n)}), args[0].e), tGoInt), true
	case "TrimPrefix", "TrimSuffix":
		end := short == "TrimSuffix"
		return asText(all(func(x []E) E {
			size, cut := E{"len": x[0]}, E{"len": x[1]}
			if s, ok := spelled(x[1]); ok {
				cut = integer(len(s))
			}
			lo, hi := cut, size
			if end {
				lo, hi = integer(0), sub(size, cut)
			}
			part := b.text(e, "part", "", x[0], lo, hi)
			part["sure"] = true
			return cond(b.starts(e, x[0], x[1], end), part, x[0])
		})), true
	case "Repeat":
		return asText(all(func(x []E) E {
			return cond(lt(x[1], integer(0)), b.stop(tText), b.text(e, "filler", "", b.written(""), op("int.mul", x[1], E{"len": x[0]}), x[0]))
		})), true
	case "Join":
		if args[0].t.k != kSlice {
			b.refuse(e.Args[0], "`nil` is not supported here")
		}
		return asText(b.text(e, "join", "", args[0].e, args[1].e)), true
	case "ReplaceAll":
		s := known(1)
		if s == "" {
			b.refuse(e.Args[1], "`strings.ReplaceAll` is not supported for an empty text")
		}
		return asText(all(func(x []E) E {
			if by, ok := spelled(x[2]); ok && len(s) == 1 && len(by) == 1 {
				return b.text(e, "swap", s+by, x[0])
			}
			return b.text(e, "replace", s, x[0], x[2])
		})), true
	case "ToLower", "ToUpper":
		return asText(b.text(e, strings.ToLower(short[2:]), "", b.ascii(e, args[0].e))), true
	case "TrimSpace":
		return asText(b.text(e, "trim", "", args[0].e, yes, yes)), true
	}
	if known(1) == "" {
		return args[0], true
	}
	return asText(b.text(e, "trim", ascii(1), args[0].e, E{"bool": short != "TrimRight"}, E{"bool": short != "TrimLeft"})), true
}

// unicode translates the functions of that package. holdsup knows all white space, and the letters and digits of ASCII.
func (b *body) unicode(e *ast.CallExpr, name string) value {
	if !slices.Contains([]string{"IsSpace", "IsDigit", "IsNumber", "IsLetter", "IsUpper", "IsLower", "ToUpper", "ToLower"}, name) {
		b.refuse(e, "`unicode.%s` is not supported", name)
	}
	to := strings.HasPrefix(name, "To")
	t := tBool
	if to {
		t = tRune
	}
	return value{t: t, e: b.share(b.expr(e.Args[0]).int(), func(c E) E {
		upper, lower, digit := between(c, 'A', 'Z'), between(c, 'a', 'z'), between(c, '0', '9')
		var is E
		switch name {
		case "IsSpace":
			return oneOfThese(c, "\t\n\v\f\r "+string(wideSpaces))
		case "IsDigit", "IsNumber":
			is = digit
		case "IsLetter":
			is = or(upper, lower)
		case "IsUpper":
			is = upper
		case "IsLower":
			is = lower
		case "ToUpper":
			is = cond(lower, sub(c, integer(32)), c)
		case "ToLower":
			is = cond(upper, add(c, integer(32)), c)
		}
		if to {
			is = fromInt(is, t)
		}
		return cond(lt(c, integer(utf8.RuneSelf)), is, E{"gap": onlyASCII, "type": b.vir(t)})
	})}
}

// builder says whether a variable is a strings.Builder. It becomes the text that it has so far. Go refuses to write to a copy of one, so
// nothing but its methods and fmt.Fprintf may use it.
func builder(obj types.Object) bool {
	v, ok := obj.(*types.Var)
	return ok && types.TypeString(types.Unalias(v.Type()), nil) == "strings.Builder"
}

const onlyBuilder = "a `strings.Builder` is only supported as a variable of this function, for its own methods and `fmt.Fprintf(&name, ...)`"

// writesTo gives the strings.Builder that a call uses, as the variable before the dot, or behind `&` in fmt.Fprintf.
func (b *body) writesTo(e *ast.CallExpr) (id *ast.Ident, method string) {
	name := b.calledName(e)
	if short, ok := strings.CutPrefix(name, "(*strings.Builder)."); ok {
		if sel, is := ast.Unparen(e.Fun).(*ast.SelectorExpr); is {
			id, _ = ast.Unparen(sel.X).(*ast.Ident)
		}
		method = short
	} else if name == "fmt.Fprintf" || name == "fmt.Fprint" {
		if to, ok := ast.Unparen(e.Args[0]).(*ast.UnaryExpr); ok {
			id, _ = ast.Unparen(to.X).(*ast.Ident)
		}
		method = name
	} else {
		return nil, ""
	}
	if obj := b.info.ObjectOf(id); id == nil || !builder(obj) || b.vars[obj].name == "" {
		b.refuse(e, onlyBuilder)
	}
	return id, method
}

// writes translates a statement that writes to a strings.Builder.
func (b *body) writes(e *ast.CallExpr, id *ast.Ident, method string) []E {
	if b.outer[b.info.ObjectOf(id)] {
		b.refuse(id, "a function literal that changes `%s`, a variable around it, is not supported yet", id.Name)
	}
	b.lookAtName(e.Fun)
	b.look(e)
	to := b.vars[b.info.ObjectOf(id)].name
	args := e.Args
	if method == "fmt.Fprintf" || method == "fmt.Fprint" {
		b.settle(args[0])
		args = args[1:]
	} else {
		b.settle(e.Fun)
	}
	set := func(x E) []E { return []E{{"set": to, "value": x}} }
	add := func(x E) []E { return set(b.glue(e, variable(to), x)) }
	switch method {
	case "Reset":
		return set(b.written(""))
	case "Grow":
		if v := b.info.About(args[0]).Value; v == nil || constant.Sign(v) < 0 {
			b.refuse(args[0], "`Grow` is only supported with a constant that isn't negative")
		}
		b.settle(args[0])
		return []E{}
	case "String", "Len":
		return []E{}
	}
	values := b.values(e, args)
	switch method {
	case "WriteString":
		return add(values[0].e)
	case "WriteByte":
		return []E{{"push": to, "value": values[0].int()}}
	case "WriteRune":
		return add(b.character(args[0], values[0]))
	case "fmt.Fprintf":
		return add(b.format(e, args, values))
	case "fmt.Fprint":
		return add(b.sprint(e, args, values))
	}
	b.refuse(e, onlyBuilder)
	return nil
}

func (b *body) values(e *ast.CallExpr, args []ast.Expr) []value {
	if e.Ellipsis.IsValid() {
		b.refuse(e, "passing on a list of arguments is not supported here")
	}
	out := make([]value, len(args))
	for i, a := range args {
		out[i] = b.expr(a)
	}
	return out
}

// character is string(rune).
func (b *body) character(at ast.Expr, r value) E {
	if v := b.info.About(at).Value; v != nil {
		n, exact := constant.Int64Val(constant.ToInt(v))
		if !exact || n < 0 || n > utf8.MaxRune {
			n = utf8.RuneError
		}
		return b.written(string(rune(n)))
	}
	return b.text(at, "character", "", r.int())
}

// sprint is fmt.Sprint. A space only stands between two values that aren't strings.
func (b *body) sprint(e *ast.CallExpr, args []ast.Expr, values []value) E {
	out := b.written("")
	for i, v := range values {
		if i > 0 && values[i-1].t.k != kText && v.t.k != kText {
			out = b.glue(e, out, b.written(" "))
		}
		out = b.glue(e, out, b.shown(args[i], v))
	}
	return out
}
