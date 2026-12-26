# C and C++

Proven with CBMC. CBMC and clang have to be on `PATH`, clang also if the project uses gcc. The names of proof files end with `.proof.c` or `.proof.cpp`.
On Debian and Ubuntu, C code also needs clang's runtime library, such as `libclang-rt-18-dev`. `holdsup doctor` says if it is missing.

```c
// price.proof.c
#include <holdsup.h>
#include "price.c"

CONTRACT(apply_discount) {
  INT(int, price, 0, 1000000);
  INT(int, off, 0, 100);
  REQUIRES("it fits", off <= price); // what callers promise
  CALL(result, apply_discount(price, off));
  ENSURES("never negative", result >= 0);
  ENSURES("never above the price", result <= price);
}
```

- The order is always: inputs, `REQUIRES`, `CALL` (or `CALL_VOID`), `ENSURES`
- `INT(type, x, lo, hi)`, `BOOL(x)`, `DOUBLE(x, lo, hi)`, `ANY_DOUBLE(x)`, `INTS(type, xs, n, max, lo, hi)`, `DOUBLES(xs, n, max, lo, hi)`
- "never fails" covers undefined behaviour: overflow, reading outside of an array, use after free
- Instead of including the code: a line `// holdsup: ../src/price.c -I../include` in the proof file
- `CONTRACT(name, UNROLL(40), SECONDS(120))` follows loops for 40 rounds, and takes up to 120 seconds
- Write `ENSURES` and `REQUIRES` directly in the contract, not in a function that it calls. Give each rule of a contract its own name
- In C++, proofs work for plain code. Most of the standard library is `UNKNOWN`
- Only code that the prover reads like a compiler is let through. Otherwise the answer is `UNKNOWN` with the line and what to write instead. Common ones:
  arithmetic with an enum (use `(int)e`), `a[i] = next() + next()` (use variables), `sum(s.items, 3)` (use `s.items[i]`), bit-fields, `packed`, casts between pointer types,
  `long double`, `100'000`, `p = (struct pair){p.b, p.a}` (use a variable first), and in C++ contracts `ok ? 0.5 : 0` (write `0.0`)
- "never fails" also covers `order->items[3]` where `items` has 3 items, even if the struct goes on after them. In a contract itself, use such an index only
  with a number, or call a function
- After `free(p)` or `q = realloc(p, n)`, don't compare `p` or test it for `NULL`: that is `UNKNOWN`. Set `p = NULL` or `p = q` first
- If a macro has the name of the function under test, write `CALL(r, (fee)(n))` for the function
- In C++, a name that is declared again further down, in a namespace closer to the code, is `UNKNOWN`. Move that one up, or write `::name`
- In C++, `(ok ? a : f(x)) += 1` and `change(ok ? a : list[i])` are `UNKNOWN`. Use `if` to choose what to change
- If an `#if` makes another program of the code with other options, name yours: `// holdsup: -std=gnu23`, `// holdsup: -U__AVX2__`

```c
// contracts_test.c, for ctest: add the program with add_test, WORKING_DIRECTORY is the project's folder
#include <holdsup_test.h>

int main(void) {
  const char *paths[] = {"src", NULL};
  return holdsup_check_contracts(paths, NULL);
}
```
