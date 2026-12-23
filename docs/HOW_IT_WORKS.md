# How it works, on one example

This follows `applyDiscount` from the [README](../README.md) through every step. `holdsup check --debug` shows the same for your own code, and
keeps the solver's questions in `.holdsup/debug/`.

```ts
export function applyDiscount(price: number, off: number): number {
  return price - off;
}
```

## 1. The frontend translates the code

A separate program for each language reads your code and writes it down in a small common language, [VIR](VIR.md). It uses the language's
own compiler to know the types. This is the function's body, without the line numbers:

```json
{"return": {"op": "f64.sub", "args": [{"var": "price$0"}, {"var": "off$1"}]}},
{"gap": "the function can end without returning a value"}
```

A JavaScript `number` is a 64-bit float, so that is what the subtraction is. A `gap` marks a place that has no translation. Here nothing can
reach it. If an allowed input could, the answer would be `UNKNOWN`.

The rules are translated in the same way. `result >= 0` becomes `{"op": "f64.le", "args": [0, result]}`.

## 2. The engine asks for a way to break the rule

It runs the function with symbols instead of numbers, and asks the [Z3](https://github.com/Z3Prover/z3) solver: *is there an allowed input for which
the rule is false?* It asks in two forms at the same time and takes the first answer. For "never above the price":

```lisp
; Exact numbers. The inputs are small whole numbers, so nothing is rounded.
(declare-const t1 Int)
(assert (<= 0 t1 1000000))
(declare-const t2 Int)
(assert (<= 0 t2 1000000))
(define-fun t8 () Bool (<= (- t1 t2) t1))
(assert (not t8))
(check-sat)
```

```lisp
; The same, bit by bit, as the processor does it.
(declare-const t1b (_ BitVec 21))
(assert (and (bvsle (_ bv0 21) t1b) (bvsle t1b (_ bv1000000 21))))
(define-fun t1 () (_ FloatingPoint 11 53) ((_ to_fp 11 53) RNE t1b))
(declare-const t2b (_ BitVec 21))
(assert (and (bvsle (_ bv0 21) t2b) (bvsle t2b (_ bv1000000 21))))
(define-fun t2 () (_ FloatingPoint 11 53) ((_ to_fp 11 53) RNE t2b))
(define-fun t3 () (_ FloatingPoint 11 53) (fp.sub RNE t1 t2))
(define-fun t8 () Bool (fp.leq t3 t1))
(define-fun t9 () Bool (not t8))
(assert t9)
(check-sat)
```

The answer is `unsat`: there is no such input. Before that counts as `PROVEN`, the real function has to run and return what the model says:

- on 40 allowed inputs,
- on inputs next to every number in the code, because `if (x === 7654321)` is never met by chance,
- on at least one input for each way that the code can take: each side of a branch, of a comparison and of a choice such as `max(0, x)`, and
  each place where the code can fail. If none of the inputs so far got there, the solver looks for one.

If they ever differ, holdsup has read the code wrongly, and nothing is proven. If the solver finds no input for one of these ways in time, the
result lists that as an assumption.

## 3. A failing input is tried for real

For "never negative" there is such an input. holdsup makes it as small as it can, and then calls your real function in Node.js with
`price: 0, off: 1`. It returned `-1`, and `-1 >= 0` is false, so the rule is `BROKEN`. If the real function had met the rule, the answer
would be `UNKNOWN`, with a note that holdsup itself has a mistake.

You can repeat that at any time:

```console
$ holdsup replay discount.proof.ts#applyDiscount/never-negative '{"price":0,"off":1}'
The rule is broken for this input. The function returned -1
```

Programs can write both to its standard input instead, as a JSON list, so that no shell has to understand the quotes:
`holdsup replay -` reads `["ID", INPUT]`.

A test that does this is written to `.holdsup/repro/`, for you to copy.
