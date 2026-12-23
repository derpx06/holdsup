# holdsup for TypeScript and JavaScript

Write down what a function promises. holdsup proves it for every input you allow, or shows you one that breaks it.

```ts
// price.proof.ts, next to price.ts
import { contract, int } from "holdsup";
import { applyDiscount } from "./price";

contract(applyDiscount, {
  inputs: { price: int(0, 1_000_000), off: int(0, 100) },
  ensures: {
    "never negative": (result) => result >= 0,
    "never above the price": (result, { price }) => result <= price,
  },
});
```

```ts
// contracts.test.ts: every rule becomes a test
import { checkContracts } from "holdsup/vitest"; // or "holdsup/jest", or "holdsup/node"

checkContracts("src");
```

Paths count from the project that the test file belongs to: the root of the Vitest project, `rootDir` in Jest, and the nearest `package.json` with a name for `node:test`.
Call `checkContracts` at the top of a test file, or in a `describe`.

Vitest and Jest don't know which files a contract is about, so `vitest --watch`, `vitest --changed` and `vitest related` skip the contracts when
only your code changes. For Vitest, name the folders in `vitest.config.ts`:

```ts
import { configDefaults, defineConfig } from "vitest/config";

export default defineConfig({
  test: { forceRerunTriggers: [...configDefaults.forceRerunTriggers, `${import.meta.dirname}/src/**`] },
});
```

Jest has no such setting: use `jest --watchAll` instead of `--watch`, and don't rely on `--onlyChanged` or `--findRelatedTests`.

One test compares the files that holdsup read with those that your test runner would load. It fails if an alias, a mock or an `exports` condition leads the tests to other code.
If the check itself can't be done, because of a wrong contract or a missing engine for example, the test `holdsup can check the contracts` fails and says why.

Only a proof passes. The command `npx holdsup check` shows the same without a test runner, and `npx holdsup strength` shows which mistakes your
contracts would miss.

- **Ranges:** `int`, `number`, `bigint`, `boolean`, `oneOf`, `array`, `tuple`, `object`, `union`, `optional`, `nullable`.
- **`requires`** says what callers promise, and **`mayThrow`** for which inputs the function may throw.
- Code that holdsup can't read is `UNKNOWN`. Move the logic that matters into a function of its own.
