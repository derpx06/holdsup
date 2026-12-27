# VIR: the shared format

VIR is the small typed language that every native frontend produces and the core proves. It is sent as JSON.
This page is the definition. If the code and this page disagree, one of them has a bug.

Two programs give VIR its meaning in practice: the interpreter (`crates/vir-interp`) and the symbolic executor
(`crates/engine`). Tests compare both with each other and with the real language.

## Principles

1. **Refuse, never guess.** A frontend that meets something it can't translate exactly emits a *refusal*, and every contract
   that depends on it is `UNKNOWN`.
2. **The operator says the semantics.** There is no generic `+`. There is `f64.add`, `int.add` and `bv.add`. A frontend picks the
   one that matches its language, so the core knows nothing about languages.
3. **Values, not references.** Arrays and records are values. A frontend refuses any program where two names could refer to the
   same mutable object.

## Module

A field that isn't listed here is an error, and not ignored.

```json
{
  "vir": 1,
  "language": "typescript",
  "frontend": "holdsup-ts 0.1.0",
  "functions": [Function],
  "contracts": [Contract],
  "refusals": [Refusal]
}
```

A `Refusal` is `{"function": "name", "file": "...", "line": 1, "reason": "..."}`. A function with a refusal has no body, and any
contract that reaches it is `UNKNOWN` with that file, line and reason.

## Types

| JSON | Values |
|---|---|
| `"bool"` | true, false |
| `"int"` | every mathematical integer |
| `"f64"` | every IEEE-754 binary64 value, including NaN, both infinities and `-0` |
| `{"bv": {"bits": 64, "signed": true}}` | fixed-width integers, 8 to 64 bits |
| `"unit"` | one value: `undefined`, `None`, no result. `{"unit": "null"}` or `{"unit": "undefined"}` if the language has both. It changes nothing in a proof, but the gate compares it |
| `{"record": [["x", T], ...]}` | named fields, in order. A tuple is a record with fields `0`, `1`, ... |
| `{"array": {"elem": T, "max": 8}}` | a length from 0 to `max`, then that many elements |
| `{"option": T}` | absent, or present with a `T`. `"absent": "null"`, `"undefined"` or `"missing"` (there is no such field) can be next to it, if the language has more than one. It changes nothing in a proof, but the gate compares it |
| `{"union": [["circle", T], ...]}` | one named variant with its value |

Two NaNs are the same VIR value. VIR has no way to observe NaN payload bits.

## Function

```json
{"name": "f", "file": "src/price.ts", "line": 3,
 "params": [["price", "f64"]], "result": "f64", "body": [Statement]}
```

Execution starts with the parameters bound. It ends in exactly one of three ways: **return** with a value, **fail** with a kind
and message, or **not finishing**. Reaching the end of the body returns `unit`, and is invalid if the result type isn't `unit`.

## Statements

| JSON | Meaning |
|---|---|
| `{"let": "x", "type": T, "value": E}` | declare a local. Names are unique within a function |
| `{"set": "x", "value": E}` | assign a local or parameter |
| `{"set_index": "xs", "index": E, "value": E}` | replace one element. Index out of range fails with `index` |
| `{"push": "xs", "value": E}` | append. Going past `max` is a *capacity limit*, see below |
| `{"set_field": "r", "field": "x", "value": E}` | replace one field of a record local |
| `{"if": E, "then": [...], "else": [...]}` | branch |
| `{"while": E, "body": [...], "step": [...]}` | loop. `step` runs after the body and after `continue`, but not after `break` |
| `{"break": true}`, `{"continue": true}` | innermost loop |
| `{"return": E}` | return |
| `{"assert": E, "msg": "..."}` | fail with `assert` if false |
| `{"fail": "throw", "msg": "..."}` | fail with this kind |
| `{"eval": E}` | evaluate and discard. It can still fail |
| `{"gap": "why"}` | the frontend can't say what the real program does from here, see below |

Every statement may carry `"line"`.

**Capacity limit.** `push` beyond `max` is a limit of the model, not of the real program. The interpreter stops with
`capacity`, and the engine treats it like a loop limit: if it can be reached, the best verdict is `BOUNDED`.

**Gap.** A gap marks something the frontend can't translate exactly, at the point where it would run. If any allowed input can
get there, no rule that depends on it is proven, and the verdict is `UNKNOWN` with the reason given. If none can, it costs nothing.

## Expressions

An expression is a JSON object with exactly one head key. Evaluation is **left to right**, and every operand is evaluated
exactly once, except for the lazy forms.

| JSON | Meaning |
|---|---|
| `{"bool": true}` | literal |
| `{"int": "123"}` | integer literal, as a decimal string |
| `{"f64": "0x3ff0000000000000"}` | float literal, as its 64 bits |
| `{"bv": "255", "bits": 8, "signed": false}` | fixed-width literal, as its decimal value |
| `{"unit": true}` | the unit value |
| `{"var": "x"}` | read a variable |
| `{"op": "f64.add", "args": [E, ...]}` | operator from the tables below |
| `{"and": [E, E]}`, `{"or": [E, E]}` | **lazy** boolean operators |
| `{"cond": [C, A, B]}` | **lazy** choice |
| `{"call": "f", "args": [...]}` | call another VIR function. A failure in `f` is a failure here |
| `{"record": [["x", E], ...]}` | build a record |
| `{"field": "x", "of": E}` | read a field |
| `{"array": [E, ...], "elem": T, "max": 8}` | build an array |
| `{"index": E, "of": E}` | read an element. The array is evaluated before the index. Out of range fails with `index`. The index is an `int` |
| `{"len": E}` | length, as an `int` |
| `{"none": T}`, `{"some": E}` | build an option |
| `{"is_some": E}`, `{"unwrap": E}` | test an option, or read it. Reading an absent one fails with `absent` |
| `{"variant": "circle", "value": E, "type": T}` | build a union |
| `{"is": "circle", "of": E}`, `{"as": "circle", "of": E}` | test or read a variant. Reading the wrong one fails with `variant` |
| `{"let_in": "x", "value": E, "in": E}` | name a value for use inside the last expression. The name is unique within the function |
| `{"gap": "why", "type": T}` | a gap where a value was needed |

### Operators on `bool`

`bool.not`, `bool.eq`.

### Operators on `int`

`int.add`, `int.sub`, `int.mul`, `int.neg`, `int.eq`, `int.lt`, `int.le`.

| Operator | Meaning | Fails |
|---|---|---|
| `int.floordiv`, `int.floormod` | quotient rounds down, remainder has the divisor's sign (Python) | `divide_by_zero` |
| `int.truncdiv`, `int.truncmod` | quotient rounds towards zero, remainder has the dividend's sign | `divide_by_zero` |
| `int.to_f64` | nearest double, ties to even | `overflow` if beyond the largest finite double |

### Operators on `f64`

All rounding is to nearest, ties to even.

| Operator | Meaning |
|---|---|
| `f64.add`, `f64.sub`, `f64.mul`, `f64.div` | IEEE-754. Dividing by zero gives an infinity or NaN and never fails |
| `f64.rem` | C `fmod`, which is JavaScript's `%`: exact, with the dividend's sign, including `-0` |
| `f64.neg`, `f64.abs`, `f64.sqrt` | IEEE-754 |
| `f64.eq`, `f64.lt`, `f64.le` | IEEE-754 comparison. False if either side is NaN, and `-0` equals `0` |
| `f64.same` | same value: NaN is the same as NaN, and `-0` differs from `0` (`Object.is`) |
| `f64.floor`, `f64.ceil`, `f64.trunc` | round to a whole number, keeping `-0`, NaN and infinities as JavaScript does |
| `f64.js_round` | JavaScript's `Math.round`: ties go towards positive infinity, and results in `[-0.5, -0]` are `-0` |
| `f64.js_min`, `f64.js_max` | `Math.min` and `Math.max`: NaN if either is NaN, and `-0` is less than `0` |
| `f64.is_nan`, `f64.is_finite`, `f64.is_whole` | tests. `is_whole` is false for NaN and infinities |
| `f64.to_int` | exact integer value. Fails with `not_whole` unless `is_whole` |
| `f64.to_int32`, `f64.to_uint32` | JavaScript's ToInt32 and ToUint32, giving a 32-bit `bv`. NaN and infinities give 0 |

### Operators on `bv`

Both operands have the same width and sign.

| Operator | Meaning | Fails |
|---|---|---|
| `bv.add`, `bv.sub`, `bv.mul`, `bv.neg` | wrap around | |
| `bv.div`, `bv.rem` | truncate towards zero. The smallest value divided by `-1` wraps | `divide_by_zero` |
| `bv.and`, `bv.or`, `bv.xor`, `bv.not` | bitwise | |
| `bv.shl`, `bv.shr` | the count is an unsigned `bv` of the same width. Counts at or above the width give 0, or -1 when shifting a negative signed value right | |
| `bv.eq`, `bv.lt`, `bv.le` | compare, honouring the sign | |
| `bv.cast` | with `"bits"` and `"signed"`: keep the low bits, or extend by the source's sign | |
| `bv.to_int` | the mathematical value | |
| `bv.to_f64` | nearest double, ties to even | |

## Failure kinds

`throw`, `assert`, `divide_by_zero`, `index`, `absent`, `variant`, `overflow`, `not_whole`. All are observable program behaviour. `capacity` and the loop
limit are limits of the model and never count as a bug.

## Contract

```json
{"id": "src/price.ts#applyDiscount", "function": "applyDiscount",
 "label": "applyDiscount", "target": "src/price.ts#applyDiscount",
 "file": "src/price.proof.ts", "line": 4,
 "inputs": [["price", Domain], ["off", Domain]],
 "requires": [Rule], "ensures": [Rule],
 "may_fail": Rule or null,
 "unroll": 16, "timeout_ms": 10000, "trusted": ["int has 64 bits"], "here": ["the code is built for linux/amd64"]}
```

- `here` is optional. It has assumptions that come from the code or the computer and not from the contract, such as the helpers that
  nobody may replace, or the system. They are reported like `trusted`, but they aren't in `holdsup.lock`: a person approves contracts there,
  not a new name for a helper, and a lock from a Mac must also hold in CI on Linux.

- A `Rule` is `{"name": "never negative", "function": "contract$0$ensures$0", "text": "result >= 0"}`. The function is ordinary VIR
  that returns `bool`. `requires` and `may_fail` take the inputs. `ensures` takes the result, then the inputs.
  `text` is the part to show people. A rule that is refused, or that reaches a `gap`, also has `source`: its whole code, and that of every
  function, class and constant of the project that it reaches by name, or of their whole file where that can't be followed. The gate
  compares it. If a rule, or the `inputs` of a contract, takes a constant, a table or a class from another file of the project, there is also `uses`, a list of their names, and
  `own`: the code of the rule and of everything in its own file that it reaches. A function from another file that takes such a value, also from its own file, has its code in `reads`. Rules are translated even if the function under test is refused.
- `proof` is optional. A contract with a rule that has `source` also has the text of its proof file, without comments. The gate
  compares it in place of the file on disk, so that a comment beside such a rule needs no new approval.
- `target` names the function under test by its own name and file, such as `src/price.ts#applyDiscount`, whatever the proof file
  calls it. The gate uses it to notice a proof that was pointed at another function.
- `inputs` are in the order of the function's parameters. Each has a name of its own, without `.`, `[`, `?`, `!` or `#`, which the core uses for the parts of an input.
- An input is **allowed** if it is in every domain and every `requires` returns true.

| Domain | Values | VIR type |
|---|---|---|
| `{"f64_whole": ["0", "100"]}` | whole doubles in the range, never `-0` | `f64` |
| `{"f64_range": ["0x..", "0x.."]}` | finite doubles in the range, bounds as bits | `f64` |
| `{"f64_any": true}` | every double | `f64` |
| `{"int_range": ["0", null]}` | integers, either end may be open | `int` |
| `{"bv_range": ["0", "255"], "bits": 8, "signed": false}` | fixed-width integers in the range | `bv` |
| `{"bool_any": true}` | both | `bool` |
| `{"unit_any": true}` | the unit value. A union of these is a set of names, written in JSON as the plain name | `unit` |
| `{"array_of": Domain, "min": 0, "max": 8}` | arrays with a length in the range. With `"text": true`, they are texts, see below | `array` |
| `{"record_of": [["x", Domain], ...]}` | records | `record` |
| `{"option_of": Domain}` | absent or present. `"absent": "null"`, `"undefined"` or `"missing"` can be next to it: the word that messages use | `option` |
| `{"union_of": [["circle", Domain], ...]}` | any variant | `union` |

### Texts

A text is an array of whole numbers, one for each character. `"text": true` next to `array_of` says so, and next to `elem` in the type of
an array:

```json
{"array_of": {"int_range": ["32", "126"]}, "min": 0, "max": 12, "text": true}
{"array": {"elem": "int", "max": 128, "text": true}}
```

Reports then show `"Ada"` instead of `[65, 100, 97]`, with everything as a number that could make one text look like
another, such as `\u200b`. It changes nothing in a proof, in the inputs that are tried, in a replay or in the JSON for `input`.
But it says what the function gets or gives back, and a function can treat a text in another way than the list of its numbers. So for the gate,
a mark that is new, gone or another one in a range or a result is a changed contract. The elements have to be whole numbers (`int_range`, or `int` in a type). The value says what one of
them is, and with that, what a length counts:

| Value | One number is | Shown as numbers |
|---|---|---|
| `true` | a code point, from 0 to 0x10FFFF, also a lone surrogate (Python) | `\u200b`, `\ud83d`, `\U0001e900` |
| `"utf-16"` | a UTF-16 code unit, up to 0xFFFF. Two that belong together are shown as their character, and a half by itself as a number (JavaScript) | `\u200b`, `\ud83d`, `\ud83a\udd00` |
| `"utf-8"` | a byte, up to 0xFF. Bytes that make a character are shown as that, and any other byte as a number | `\u200b`, `\xff`, `\U0001e900` |

Anything else is an error. Two different texts are never shown alike. A list with a number that is no such unit is shown as a list.

The range that a user writes for texts is a length and the characters: `texts(max=12, min=0, first=" ", last="~")` in Python, and
`texts({ max: 12, min: 0, first: " ", last: "~" })` in TypeScript. `max` has to be given. Without `first` and `last`, every character is allowed. Other languages should use the same names.

## What a contract claims

For every allowed input, the function:

1. finishes;
2. doesn't fail, unless `may_fail` returns true for that input;
3. if it returns, makes every `ensures` rule return true.

A rule that itself fails counts as returning false.

`PROVEN` means this claim holds, no execution reaches a loop or capacity limit, at least one allowed input exists, and everything
in `trusted` is true. The report lists it as it is, behind "assuming". If a loop or capacity limit is reachable and nothing else is wrong,
the verdict is `BOUNDED`.

**Array bounds in the contract are part of the claim.** An input with `"max": 8` says nothing about arrays of length 9. The report
states the bound as an assumption.

## Version 1 refuses

Async and concurrency, reflection, `eval`, dynamic imports, files, network, clock, randomness, recursion, aliased mutable objects,
and regular expressions.
