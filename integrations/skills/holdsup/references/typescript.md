# TypeScript and JavaScript

The names of proof files end with `.proof.ts`, `.proof.js` and so on.

```ts
// price.proof.ts
import { contract, int, number, bigint, boolean, oneOf, array, tuple, object, union, optional, nullable } from "holdsup";
import { applyDiscount, total } from "./price";

contract(applyDiscount, {
  inputs: { price: int(0, 1_000_000), off: int(0, 100) }, // a range for every parameter, in the same order
  requires: { "it fits": ({ price, off }) => off <= price }, // what callers promise
  ensures: {
    // the result, then the inputs
    "never negative": (result) => result >= 0,
    "never above the price": (result, { price }) => result <= price,
  },
  mayThrow: ({ price }) => price === 0, // leave out if it must never throw
});

contract(total, {
  inputs: { prices: array(int(0, 1000), { max: 8 }) },
  ensures: { "never negative": (result) => result >= 0 },
});
```

- Call `contract` directly at the top level of the proof file. In a loop, a helper function or a condition, it is an error
- `int(min, max)`: whole numbers. `number(min, max)`: with fractions. `number()`: also NaN and infinities
- One of several shapes: `union(object({ kind: oneOf("disc"), r: int(0, 9) }), object({ kind: oneOf("rect"), w: int(0, 9), h: int(0, 9) }))`. A field has to tell them apart. For `ok: true`, write `oneOf(true)`. Results call that value `the boolean true`, to tell it from the text `"true"`
- Texts that are made from whole numbers and known texts work, in the code and in rules: `` r === `${n}%` ``, `r.length`, `r.startsWith("-")`, `r.endsWith("%")`, `r.includes(":")`. A number with a fraction can't be written out yet, so round it first, as in `` `${Math.round(x)}%` ``. `active && "on"` in a list of texts works if `.filter(Boolean)` is right behind the list; anywhere else, write `active ? "on" : ""`. An input text is `oneOf("a", "b")`; there is no range for any text
- A parameter that is taken apart, such as `{ a, b }: P` or `[...xs]: number[]`, takes any name in `inputs`: `inputs: { p: object({ a: ..., b: ... }) }`
- Give functions that return different shapes a declared return type
- Numbers round as in real JavaScript, so `0.1 + 0.2 === 0.3` is false here too. Keep money in whole cents

```ts
// contracts.test.ts
import { checkContracts } from "holdsup/vitest"; // or "holdsup/jest" (with require), or "holdsup/node"

checkContracts("src");
```

Paths count from the project of the test file, not from the folder where the runner starts: in a monorepo, each package has a test file of its own. Call `checkContracts` at the top of the file or in a `describe`,
never in a hook, a test or a timer. A failing test `holdsup can check the contracts` means that nothing was checked, and says why.

If the answer is `UNKNOWN` because files import each other, move the constant to a file that imports neither. If something changes or hands on what a file exports
(`import * as m` given to a function, `require("./m").f = ...`), import what is needed by its name. Export types with `export type`.

If a table such as `const RATES = { ... }` is "a shared object, which could change", the message names the place that does more than read a plain value from it. An exported table needs `as const`. Sort a copy: `[...xs].sort((a, b) => a - b)`.

If a field "can be missing here, or be there and be undefined", the code tells the two apart, as `"n" in o` and `{ n: 5, ...o }` do. Write `o.n ?? 5` or `o.n !== undefined`, or turn on `exactOptionalPropertyTypes`
in `tsconfig.json` if the project agrees with it.

One more test, `what this test file loads is the code that the contracts are about`, fails if the test file gets other code than holdsup read: through an alias, `moduleNameMapper`,
a mock, an `exports` condition, or an old build such as `dist/shop.js`. Build again, fix the settings, or call `checkContracts` in a test file without mocks. It says nothing about other test files. It can't see what a plugin or transform changes inside a file, a mock that is
undone before the tests are over, `jest.unstable_mockModule`, a function that the test file replaces (`vi.spyOn`, `jest.spyOn`), or a mock in Jest of a file that Jest can't `require`.

`checkContracts` doesn't take `--changed`, `--base`, `--language` or `--accept` in `options`. "is a link out of the project" means that proof files behind a link aren't checked: add the link to the paths, or to `skip` only if the tests of that package check them, as in `checkContracts("src", { skip: ["src/shared"] })`.
Inside a test, `check("src")` from `holdsup/testing` throws if a rule isn't fine. Only use `results("src")`, which doesn't, if the test looks at every `ok`.

The code may not change built-ins such as `Array.prototype` or `Math`, not even by adding to them. Such a proof file makes all others in the same run an `ERROR`, which names it. For the code that a proof doesn't load, the result says "nobody replaces the built-ins of
JavaScript" and "nobody changes these while the program runs", with names. If the project does either, tell the user, because then the proof is not about that program.
`UNKNOWN` with "this replaces the built-in `Math.round`" names code of the project that does. Ask the user before you change it: remove it, or put it behind a check such as `if (!Math.round)`.

To let functions that holdsup can't read run on many inputs instead, in a call of its own:
`checkContracts("src/text.proof.ts", { accept: ["TESTED"], options: ["--try"] })`. Name the other proof files or folders in the first call, so that it leaves this one out. This runs the function for real, so only for code without side effects.
