# holdsup for TypeScript and JavaScript

Write down what a function promises. holdsup proves it for every input you allow, or shows you one that breaks it.

```sh
npm install --save-dev holdsup
npx holdsup init      # writes the test file that runs your contracts
```

Node.js 22.15 or newer. Nothing else has to be installed: the engine comes with the package.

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
  test: { forceRerunTriggers: [...configDefaults.forceRerunTriggers, `${import.meta.dirname.replaceAll("\\", "/")}/src/**`] },
});
```

Jest has no such setting: use `jest --watchAll` instead of `--watch`, and don't rely on `--onlyChanged` or `--findRelatedTests`. `node --test --watch` only runs
a test file again when that file or something that it imports changes, and shows the old result until then. So let the test file import your code too, or start the tests again.

One test compares the files that holdsup read with those that this test file loads. It fails if an alias, a mock or an `exports` condition leads to other code, or if the test file loads compiled code, such as `dist/shop.js`, that isn't made from
the source as it is now. Put `checkContracts` into the test files that use the code, because other test files aren't looked at.
If the check itself can't be done, because of a wrong contract or a missing engine for example, the test `holdsup can check the contracts` fails and says why.

Links to folders outside of the project aren't followed. If there are proof files behind one, that is an error: name the link in the paths, or say that its own package checks them with `checkContracts("src", { skip: ["src/shared"] })`.

To check contracts inside a test of your own, use `check("src")` from `holdsup/testing`, which throws if a rule is neither proven nor accepted. `results("src")` gives every result without an error, for code that looks at `ok`, `verdict` and `message` itself.

Only a proof passes. The command `npx holdsup check` shows the same without a test runner, and `npx holdsup strength` shows which mistakes your
contracts would miss.

- **Ranges:** `int`, `number`, `bigint`, `boolean`, `oneOf`, `texts`, `array`, `tuple`, `object`, `union`, `optional`, `nullable`.
- **`requires`** says what callers promise, and **`mayThrow`** for which inputs the function may throw.
- A parameter that is taken apart, such as `{ a, b }: P`, takes any name in `inputs`.
- Code that holdsup can't read is `UNKNOWN`. Move the logic that matters into a function of its own.
