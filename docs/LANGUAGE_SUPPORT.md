# What holdsup supports in each language

If holdsup can't handle something, it says so, names the line, and answers `UNKNOWN`. A line that no allowed input can reach doesn't matter.

| Language | Contracts go in | You need | Best answer |
|---|---|---|---|
| TypeScript, JavaScript | `*.proof.ts`, `*.proof.js` | Node.js 22.15 or newer | `PROVEN` |
| Python | `*_proof.py` | Python 3.10 or newer | `PROVEN` |
| Go | `*holdsup_test.go` | Go | `PROVEN` |
| C | `*.proof.c` | CBMC 6.11.0, gcc and clang | `PROVEN` |
| C++ | `*.proof.cpp`, `.cc`, `.cxx`, `.C`, `.c++` | CBMC 6.11.0, clang++ | `PROVEN` |
| Java | `*Proof.java` | JBMC (comes with CBMC), a JDK | `PROVEN` |
| Rust | `*_proof.rs` | Kani 0.68.0 | `PROVEN` |
| Ruby, Lua, Julia, R, OCaml, Dart | `*_proof.rb`, `.lua`, `.jl`, `.R`, `.ml`, `.dart` | the language itself | `TESTED` |
| PHP, Perl, C#, Kotlin, Swift, Scala, Zig | `*.proof.php`, `.pl`, `.cs`, `.kt`, `.swift`, `.scala`, `.zig` | the language itself | `TESTED` |
| Elixir | `*_proof.exs` | Elixir | `TESTED` |
| Haskell | `*Proof.hs` | GHC | `TESTED` |

`holdsup doctor --all` shows which of these tools it finds. Each language has a working example in [`examples/`](../examples).

## In every language

- Contracts are about functions that take values and return a value. Functions that read files, the network, the clock or random numbers are
  out of reach.
- Inputs are whole numbers, floating-point numbers, booleans, and lists of them. TypeScript, JavaScript, Python and Go also take records
  and a few other shapes.
- Floating-point numbers have a second zero, `-0`, which `Math.round(-0.3)` gives, for example. A range of whole numbers such as `int(0, 50)` in
  TypeScript or `Whole(0, 50)` in Go leaves it out, and the answer says so. A range of any numbers has both zeros.
- Lists have a length limit, which the contract sets and the answer names. Loops are followed for a limited number of rounds. If that isn't enough
  for every allowed input, the answer is `BOUNDED`.
- Functions whose last digits differ between machines, such as `sin` and `pow`, are refused.

## TypeScript and JavaScript

**Works:** `number` with real rounding, `bigint`, `string`, booleans, unions of texts, arrays, tuples and objects; `if`, `switch`, all loops, `throw`; default values, also in patterns such as
`const { n = 4 } = o`; overloads; functions inside functions, also when they use variables from outside; generic functions; known functions as values, by name or inline;
`null` and `undefined`, with `?.`, `??` and their assignments; spread of arrays, tuples and objects, also as
`...(c ? { n } : {})`, `...(c && { n })` and `...(o ?? {})`; `every`, `some`, `reduce`, `map`, `filter`, `forEach`, `concat`,
`includes`, `indexOf`, `find`, `findIndex`, `at`, `slice`, `Array.isArray`, `for (const [i, x] of xs.entries())` and most of `Math`, also under names such as `const { max } = Math`. `any`, `unknown` and parameters without a type take the type of what they are given, and in JavaScript the
contract's ranges say what that is.
Unions of objects that a field tells apart, as in `{ kind: "disc"; r: number } | { kind: "rect"; w: number; h: number }`, and results of different shapes; `switch (s.kind)`, `if (s.ok)`
and `"r" in s` narrow them. `sort` and `toSorted` with a function that compares, on a copy such as `[...xs]`, or as a statement of its own for a copy in a variable, or in a `return` in which nothing else reads that variable, such as `return out.reverse().join("")`; and `reverse` and `toReversed` in the same way. `push` and `splice` on an array that the function made, such as a copy. `+flag` and
`Number(flag)`. `["a", on && "b"].filter(Boolean)`, with the `filter` right behind the array. `Record<"x" | "y", T>`. `var` where it does the same as `let`: declared once, and only used after that, in the same block. `default` anywhere in a `switch`. The numbers and texts of an `enum` or `const enum` that is declared once, if its values are written down as plain numbers and texts, or worked out from those without `**`, and which the project only reads by name; a range for one is `oneOf(Mode.Air, Mode.Sea)`, or `int(1, 3)` for numbers. `TABLE[key]`, where `key` is one of a few known texts, also for a
`const TABLE = { ... }` outside of the function, if the project only reads plain values from it. If the table is exported, it also needs `as const` or `Object.freeze`, because other files could write to it.
If there is a `.d.ts` next to a `.js` file, the `.js` is read.

**Texts:** `texts({ max: 20 })` is every string with a `.length` of up to 20. JavaScript counts UTF-16 units, and so does holdsup: a character above U+FFFF, such as `"😀"`, has the length 2, and half of one by itself
(a lone surrogate) is a string too, and among the inputs. `texts({ max: 20, min: 1, first: " ", last: "~" })` only has the units from the first to the last one. Every report says which: "a text of 0 to 20 UTF-16 units of any kind, also halves of characters (one above U+FFFF counts as 2)".
What works on all of them, in the code and in rules: `length`, `===`, `<`, `<=`, `>`, `>=`, `switch`, `s[i]`, `at`, `charAt`, `charCodeAt`, `codePointAt`, `slice`, `substring`, `indexOf` and `includes` and `startsWith` (also from a place on), `lastIndexOf`, `endsWith`,
`+`, templates, `concat`, `repeat`, `padStart`, `padEnd`, `trim`, `trimStart`, `trimEnd` with exactly JavaScript's white space, `replace` and `replaceAll` with texts (`$&` and `$$` in the replacement mean what they do in JavaScript), `split` at a text that is written out,
`join`, `for (const c of s)`, `[...s]` and `Array.from(s)`, which go by characters and not by units, `sort((a, b) => (a < b ? -1 : a > b ? 1 : 0))` of a list of texts, and `String.fromCharCode` of numbers up to 65535.
`toUpperCase` and `toLowerCase` only for ASCII: what happens to other letters depends on the version of Unicode, and can change the length. If an allowed input gets there with another letter, the result is `UNKNOWN`. `last: "\x7f"` in the range says that there is none.
`Number(s)`, `+s` and `.map(Number)` work for digits with a sign, a point and white space around them, and give `NaN` for what is no number. What starts like `1e5`, `0x1f` or `Infinity` is `UNKNOWN`, and so are more digits than fit into 2 ** 53. `parseInt(s, 10)` works up to 2 ** 53.
A number becomes a text in `` `${n}%` ``, `"" + n`, `String(n)`, `n.toString()`, `n.toFixed(2)` and `[h, m].join(":")` if it is whole and up to 2 ** 53; bigints of up to 16 digits, booleans, `null` and `undefined` too. A number with a fraction is `UNKNOWN`, also with `toFixed`: JavaScript writes as few digits as
it takes to tell it from its neighbours. If a text can get longer than 128 units, or a list that the code makes longer than 32 items, as with `split`, the result is `BOUNDED`.
**Not yet:** regular expressions, `localeCompare`, `normalize`, `parseFloat`, `parseInt` with another base, `String.fromCodePoint`, `split` at an unknown text or with a limit, `` $` `` and `$'` or an unknown `$` in a replacement, a function as the replacement, `replaceAll` of an empty text, a text with half a character that is written out in the code, and `TABLE[s]` for any text `s`.

**Parameters that are taken apart**, such as `[...xs]: number[]` or `{ a, b }: P`, have no name of their own. In `inputs` and in the rules, give them any name you like, in their place.

**Optional fields:** `n?: number` lets a field be missing, or be there with `undefined` in it. Where that makes a difference, the answer is `UNKNOWN`: in `"n" in o`, and in `{ n: 5, ...o }`.
`exactOptionalPropertyTypes` in `tsconfig.json` rules out the second, and then both can be proven. The inputs of the contract follow the setting: without it, a field of `optional(...)` is there with
`undefined` in it, and with it, the field is not there.

**Doesn't yet:** classes, `try`, `async`, `Map`, `Set`, dates, regular expressions, `flat`, `flatMap`, labels, recursion, rest parameters, `...rest` of a tuple in a pattern, `arguments`, `sort` of a parameter or without a function, `for...in` and
`Object.keys`, unions of objects that no field tells apart, functions that return a function, a value that is always `undefined` in a list, and `**` or `Math.pow` outside of the cases with an exact result. `x ** 2` works for whole numbers with a result up to 2 ** 53. Other powers, such as `x ** 3` and `10 ** n`, are left to the C library of the computer by newer versions of Node.js, so write `x * x * x`.

**Contracts:** each is a call of `contract` at the top level of the proof file, also as `h.contract` or through a barrel of the project. Anything else that could declare one, such as a helper
function, a loop, another name, a timer or `import("holdsup")`, is an error at its line, also in the files that a proof file loads.

**Which files:** imports lead where TypeScript and Node.js both say, with `tsconfig.json` and the default `exports` conditions. If the two disagree, the answer is
`ERROR`, and if a package has another `tsconfig.json` that disagrees, it is `UNKNOWN`. If `tsconfig.json` only has `references`, the config that includes the file counts.
With `"target": "es5"`, or without a `target` before TypeScript 6, tsc makes a loop over a text go through its UTF-16 units, so holdsup refuses such a loop unless `downlevelIteration` is set.
A proof follows `paths`, as bundlers and tsx do. Plain Node.js doesn't: if a name is also a package in `node_modules`, a built-in module such as `util`, or one of the `#names` in
`package.json`, the result lists that as an assumption. So it does if there are two files for one name, such as `a.js` or `a.mts` next to `a.ts`, or `a.ts` next to `a/index.ts`, and one of Vite, Vitest, Jest and esbuild
would load the other one, or if there is one for React Native, such as `a.native.ts`, `a.ios.ts`, `a.android.ts` or `a.web.ts`. The same goes for `package.json`, where Vite, webpack, esbuild and others don't ask for the same things as Node.js: if `imports` or
`exports` has another file for a condition such as `browser`, `production` or `development`, if the `browser` or `react-native` field puts one file in the place of another, or if `module` or `browser` names another file than `main`, then the result says `what runs is src/rate.ts, and not
src/rate.browser.ts, which tools with the condition `browser` load`. A proof is never about that other file. **Not seen:** an alias or a plugin in the settings of a bundler, such as `resolve.alias` in `vite.config.ts`. A file in which TypeScript finds a syntax error is `UNKNOWN`, and so is one with `<!--` in its code, which older JavaScript takes for a comment.

**Built-ins:** a proof means those of Node.js. If a file that the proof loads replaces one that the proof uses, the result is `UNKNOWN` and names the place, or an `ERROR` if holdsup only notices when it runs the code. No search can find all other code that does, so every result names the built-ins that the proof uses, as in
`nobody replaces the built-ins of JavaScript: Array.prototype.map, Math.round`. That goes for the rules, helpers and constants too, and for what the code uses without a name: `Array.prototype[Symbol.iterator]` and the `next` of what it makes for a loop over an array, and `Object.prototype` where
something can be missing, `Object.freeze` for a table that it makes fixed, and methods that the project calls on a table which the proof reads. holdsup also searches the other files of the package that the proof file is in, or of the repository if there is no `package.json`, for code such as
`Array.prototype.at = ...`, `Object.defineProperty(Math, ...)` or `globalThis.isNaN = ...`. If that replaces a built-in that the proof uses, the answer is
`UNKNOWN` and names the place. The way out is to remove it if Node.js has the built-in anyway, or to only replace it where it is missing. holdsup understands these checks: `if (!Array.prototype.at)`, `"at" in Array.prototype`, `hasOwnProperty`, `typeof X !== "function"`, `X === undefined`,
an early `return`, `||`, `&&`, `??` and `?:`, `||=` and `??=`. Then the result only names the place as an assumption, and also if the place is in a file that only tests load, going by the names that test runners look for (`a.test.ts`, `a.spec.ts`, `a_test.ts`, `__tests__`, `__mocks__`, `cypress`, `jest.setup.ts`) or by an import of a test runner, if it is a mock such as `vi.spyOn`,
or if holdsup can't tell for sure which built-in it is, as in a loop over several objects. A folder called `test`, `spec` or `e2e` says nothing by itself. A check in a variable or in a function of its own is not understood. holdsup starts with the folders of the proof files and with what those files load, then looks at the rest for
at most 1.5 seconds, and says so if that wasn't enough. **Not seen:** installed packages with polyfills, such as `core-js`, and code that hides what it changes.

**What other code could change:** in the same way, a result names the tables and objects outside of the function that it read, and the functions and constants that came through an `export`, unless a `package.json` with `"type": "module"` or the ending `.mts` says
that the file is an ES module, whose exports nothing can change: `nobody changes these while the program runs: RATES (shop.ts)`. Such writes are searched for in the files that the proof loads, and make the answer `UNKNOWN`. A flat table in `Object.freeze` can't change, so it isn't named.

**Files that import each other:** which of them runs first depends on where the program starts. A `const` that one of them uses while it loads may have no value then, so
that is `UNKNOWN`. Functions that are only called later are fine, and so are imports of only types, if the file itself shows that: `import type`, or a name that it only uses as a type.
`export { Order } from "./shop"` does not, because tools that compile file by file, such as esbuild and Vitest, keep it: write `export type`. Code that changes what another file
exports makes that `UNKNOWN`. If code only hands on all of it, as `() => import("./shop")` or `Object.values(all)` do, the result lists as an assumption that nothing replaces it.
Reading `require.cache` or `module.children` is `UNKNOWN` as well. holdsup only sees this in files that the proof loads.

**Test runners:** paths in `checkContracts` count from the project that the test file belongs to, wherever the runner was started: in Vitest the root of the project, in Jest its
`rootDir`, in `node:test` the nearest folder with a `package.json` that has a name. If a helper function makes the call, the file that uses the helper counts, also with `--test-isolation=none` and in a test file that imports others. The names of the tests say which files were checked. Call `checkContracts` at the top of a test file or in a
`describe`. A call in a hook, a test or a timer comes too late to add tests, so it makes the run fail. In `node:test`, so does a `process.exit()` before all contracts were checked, or while a rule is not fine. `--test-rerun-failures` shows all of them again. The same goes for a file that imports `checkContracts` and never calls it, unless it exports a function that does. With `--test-isolation=none`, that goes for a file that imports such a function from another file of the project too. If the check can't be done, because of a wrong contract, a missing engine or a wrong path for example, that is a failing test
of its own, `holdsup can check the contracts`. In a `describe.skip`, Vitest and Jest
list the rules as skipped, and `node:test` fails. In a group or a test that is marked `todo`, `node:test` reports a broken rule and
still passes, as it does for every test there. A test file that the runner doesn't collect does nothing, so look for the names once.

One more test, `what this test file loads is the code that the contracts are about`, compares the files with what the runner would load, so an alias, `moduleNameMapper`, `automock`, a mock in the test file or another condition makes it fail. It looks twice, before and after the tests of the file, so it also sees `vi.doMock`, `jest.doMock` and `mock.module()` of `node:test`.
It also looks at the files that this test file has loaded, however indirectly, for a second version of the code: a compiled one (by its source map, by the same path in another folder as in `dist/shop.js` and `src/shop.ts`, or in a folder that `package.json` or `outDir` names), one that comes by the package's own name, or one behind an alias.
That has to have the same functions and constants as the source has now, so an old `dist` fails. Code that was made smaller, or by a tool that writes it in another way than `tsc` and esbuild do, can't be compared without a source map that has the code in it (`inlineSources`), and fails too.
It is only about this test file: a file with other tests that never calls `checkContracts` isn't looked at. In `node:test` and Vitest, holdsup sees every file that was loaded. Jest doesn't tell, so there it goes by the text of the files and by what `require` has loaded, and an `import()` of a computed name in an ES module isn't seen.
A bundle in which no exported function has kept its name, and that has no source map, can't be told from other code, and isn't noticed either.

The library doesn't take the options that leave out contracts or change what passes (`--changed`, `--base`, `--language`, `--accept`), and fails if the engine left out a file. What the engine only warns of, such as proof files in a folder that a build tool made, is printed with `console.warn`; Vitest leaves that out if
an AI agent runs it, unless there is a `--reporter`. A link to a folder outside of the project with proof files in it is an error, because nobody may be checking them: name the link in the paths, or in `skip` if the tests of that package do. `check()` from `holdsup/testing` throws if a rule isn't fine, so that a result that nobody looks at can't pass. `results()` gives them all without an error. For both, paths count from the nearest folder with a named `package.json` above the file that calls them.
**Not seen:** what a plugin or transform changes inside a file, a mock that is gone again when the tests are over (`jest.dontMock`, `mock.reset()`, `t.mock.module()`), `jest.unstable_mockModule`, mocks in Jest of files that it can't `require`, other test files with mocks of their own, and functions that the test file replaces itself, with `vi.spyOn`, `jest.spyOn` or `require("./rate").rate = ...`. A project that replaces
a built-in or adds to one, or changes how Node.js loads files, gets an `ERROR`.

## Python

**Works:** `int` of any size, `float`, `bool`, `str`, lists, tuples, named tuples, dataclasses with plain methods and properties, and `None`;
dicts, sets and lists at module level that never change, also as `key=TABLE.get`; `.get` on a dict with a few known texts; `Color.RED.value` of an `Enum` with plain values or `auto()`, also with
`str` or `int` and `@unique`; `sum`, `min`, `max`, `sorted` and `len` of a set of whole numbers; `append`, `extend`, `insert`, `sort`,
`reverse`, `clear`, and `pop` of the first or the last item where Python works that out first, as in `xs.pop() + 1`, on lists that the
function made; known functions as values, also from `operator`; `& | ^` with a written-out
mask, or up to 64 bits; `if`, `for`, `while`, `raise`, comprehensions and generators inside `sum`, `min`, `max`, `all`, `any` and `sorted`; slices; functions inside
functions and lambdas, also as `key=`, with plain constants as defaults, and lambdas that an `if` chooses; `zip`, `enumerate`, `map`, `filter`, `next`, `divmod`, `pow` with whole numbers and a written-out power; the digits of a whole
number, as `for c in str(n)` or `len(str(n))`, and `int` of a text; `n in
range(a, b)` and `len(range(a, b))` without a loop; `:=` as the first thing that the condition of an `if` or a `while` works out, also in a comprehension; `bisect`,
`islice`, `groupby` without a key; and the exact parts of `math`, with `gcd`, `isqrt`, and `prod` of whole numbers.

**Texts:** `texts(max=20)` is every text up to that length, with every character that Python has, also halves of characters (lone surrogates). `texts(max=20, first=" ", last="~")` only
has the characters from the first to the last one. Every report says which: "a text of 0 to 20 characters, each from U+0020 to U+007E". A text is the list of its code points, so `"😀"` has the length 1.
What works on all of them: `len`, `==`, `<`, `in`, indices, slices (backwards only as `[::-1]`), `for`, `+`, `*`, `str`, `ord`, `chr`, `sorted`, `strip`, `lstrip`, `rstrip`, `startswith`, `endswith`, `find`, `rfind`, `index`, `rindex`, `count`,
`replace`, `split`, `rsplit`, `partition`, `rpartition`, `join`, `removeprefix`, `removesuffix`, `ljust`, `rjust`, `center`, `zfill`, `isspace`, `isascii`, f-strings and `.format` with `<`, `>`, `^`, `=`, a sign, `0`, a width, `,`, and `d`, `x`, `b`, `o` for whole numbers, and `hex`, `bin` and `oct`.
Only for ASCII: `upper`, `lower`, `casefold`, `swapcase`, `capitalize`, `title`, `isdigit`, `isdecimal`, `isnumeric`, `isalpha`, `isalnum`, `isupper`, `islower` and `int`. For other letters, the result depends on tables that
change with the version of Python, and it can have another length. If an allowed input gets there, the result is `UNKNOWN`.
Texts that get longer than 128 characters, and lists with more than 64 parts, are only `BOUNDED`. Whole numbers with more than 16 digits don't become a text.
**Not yet:** regular expressions, `%`, the text of a `float`, a list or an object, formats that are worked out, `repr` of an unknown text, `splitlines`, `encode`, `translate`, `replace` of an empty text, `split` at an unknown separator, and own classes that extend `str`.

**Doesn't yet:** `:=` elsewhere, dicts and sets that change, a tuple of any length as a value, members of an `Enum`
themselves, other classes, `try`, files, `Fraction`, `Decimal`, `deque`, recursion, `*args`, decorators, and generators of your own.

**Proof files:** `contract` has to be called directly, at the top level of a file, and be imported from holdsup: by its name, `as` another one, as `holdsup.contract` or
with `import *`. In a loop, a function, an `if` or a `try`, under a second name such as `c = contract`, or through a function of your own, it is an error at that line, and
so is a proof file without any contract. `from shop import *` is read, also if `__all__` is a plain list. For packages that aren't in the project it is not.

**In tests:** paths count from the project of the test file: the nearest folder above it with a `pyproject.toml`, `setup.py`, `setup.cfg`, `pytest.ini` or `tox.ini`. If a folder between that one and the test file has the same path too, it is an error. Without such a file, or if
another thread starts the check, they count from the folder where the tests were started. For a helper function, its own file counts. `test_contracts = check_contracts("src")` at the top level of a test file, or in a `Test` class with `staticmethod`, gives one test for each rule. Inside a
test or a fixture, and without pytest, `check_contracts` checks everything right there, and raises an `AssertionError` if a rule fails. A result that pytest never collects,
such as one in a list, stops the run with an error, except when single tests are chosen with `file::test`. `check("src")` only returns the results. One that is not fine
raises an `AssertionError` as soon as it is used as true or false, so `assert all(check("src"))` works, and `any`, `filter` or an `if` can't hide it. In the end, the run
also fails if there was such a result that nobody accepted: with `accept`, or by saying what its verdict is, as in `assert r.verdict == "BROKEN"`, also within `all(...)`,
or in `assertEqual`. Reading `ok` or `message` is not enough, and neither is any other comparison, such as `r.verdict != "BROKEN"`, `if r.verdict == "BROKEN"` or
`ICONS[r.verdict]`. With pytest-xdist, every worker loads a file with `RESULTS = check("src")` at its top, so accept with `accept` there, or call `check` in a test. What
runs in another process, as with `ProcessPoolExecutor`, can't make the tests fail: look at what it returns or raises. If only some of the tests run, a result of `check` that none of them read is only a warning, because another test may look at it. That holds for pytest, also in threads and fixtures, and for tests of a `TestCase`. In plain unittest, `check` raises right away outside
of a test. In a program that is neither, there is only a `RuntimeWarning` if nobody looks. Two `ContractTests` with the same name in one file, or a class in front of it
with its own `test_contracts`, are an error, because one of them would never run. `options` can't have `--changed`, `--base` or `--language`: tests that leave out contracts
promise nothing about those. If something replaced `builtins.__import__`, nobody can say what an import gives, so that is an error.

**Which files:** the folder of the proof file, the project and its `src/` come first, and then what is installed. If the code itself imports a name from the folder of the proof file, and there is another module of this name, a program that starts elsewhere loads that one. So in a package, such an import is refused, and elsewhere the assumptions name both files. With `holdsup.testing`, the code runs in the Python that
runs the tests, and if the tests import a module from another file than the one that was read, such as an old installed copy, the result is an `ERROR` that names both. That
goes for every module of the project that the proof loads. What the contracts use is also compared with what the tests have at that moment, so a `conftest.py` that replaced
a value is an error. That looks at every module that was loaded from such a file, under any name, also if pytest rewrote its asserts, and compares built-ins and the parts
of the library that a proof uses with those of a Python that was just started. A module with a class of its own can't be compared, so it is an error. Not seen: a module that the tests can't find yet when `check_contracts` is called, a finder in `sys.meta_path` that is added later, and a path or a value that changes after that, as with
`monkeypatch.setattr`. The command `holdsup check` knows nothing about the tests, and uses `.venv` in the project if there is one. If something replaces a
function, a default, a constant, a class or a part of the library when it is imported, and holdsup didn't find where, the result is an `ERROR`. The same goes for byte code in `__pycache__` that is
older than the source, if the Python of the tests would run it, and for an import hook of the tests that changes the code of a file that a contract uses. pytest's own,
which rewrites `assert`, is fine: holdsup does the same to the file, and compares that.

**One name for two variables:** from 3.12 on, Python itself can take the loop variable of a comprehension for another variable of the same name, as in
`sorted([x for x in xs], key=lambda y: abs(y - x))` inside an inner function. Such code is refused with every Python, because it can run in another one than the proof did.

**What changes a value:** a proof is about the values and functions as they are written in the files. holdsup looks for code of the project that changes something that a
contract uses, and says `UNKNOWN` with the file and the line if it finds some. It can't find everything, because Python has ways that no search sees. That is why every
proof names what it counts on. Code counts at any time, also while the files are loaded: `settings.RATE = int(os.environ.get("RATE", 3))` in a `config.py` can give
another value tomorrow, and it can depend on which file comes first. A constant with such a value where it is defined is refused as well. It looks in the nearest folder
above the proof file that has a `pyproject.toml`, `setup.py`, `setup.cfg`, `pytest.ini` or `tox.ini` and holds everything that the proof loads, or else in the whole git
repository, with `.wsgi` files, scripts for Python or `uv run` that have no ending or `.cgi`, submodules, other repositories in it, and single files that git ignores. In
a repository with several projects, code of the others is not looked at, and the proof says so if it was started in one of them. The search stops after 2 seconds or a
large amount of code.

For a module, a class, a list, a dict or a set, only what certainly leaves it alone is fine: reading an attribute or an item with a constant name, calling it, comparing
it with a plain value, going through it, and passing it to a function of Python that is known to only look, such as `len`, `sorted` or `isinstance`. That has to be
Python's own, and not just have its name. Functions of the project are followed. Everything else counts as a change: `settings.RATE = ...`, `Line.total = ...`,
`f.__defaults__ = ...`, `math.floor = ...`, `mock.patch("shop.RATE", 5)`, `setattr`, `vars`, `__dict__`, `globals()`, `locals()` or `sys.modules` with a name that isn't
clear, storing it in an object or a dict, and passing it to code that nobody can read. If it isn't clear which object gets a new value, the name decides: `x.RATE = 5`
counts for every `RATE`, and `x.__code__ = ...` for every function that the project does more with than to call it, import it or read its name. Not found are, for
example, what installed packages do, a text for `exec` that is put together, and objects that somebody gets from `gc`. So every proof names what it uses, with the
function itself, and in every file that has a name for it: "assuming nobody replaces or changes these while the program runs: RATE, f, round (shop/price.py) and RATE
(shop/rates.py)". The functions of Python that a proof uses are in that list as well, because `shop.price.round = ...` replaces one for that file. If the search left
something out, the proof says so, too: "holdsup looked for code that replaces something, but not in data". That is for files that this Python can't read, such as those
written for a newer one, for folders that git ignores, `build` and `dist` next to a `pyproject.toml` unless git has them, links out of the project, and a search that
stopped. Installed code, such as `site-packages`, `node_modules` and virtual environments, is never searched, and not named each time.

A proof about a `record` is about exactly that class: a subclass can have other methods. A parameter that the contract leaves out has its default value. The proof says both.
It names every class of the inputs and of the rules with its module, and so does the lock: two classes can have the same name.

**Error messages:** what Python runs to make the message of a `raise` or a failed `assert` is checked as well: calls, properties, and an own `__str__`, `__repr__`,
`__format__` or `__getitem__`. If one can't be read, the result is `UNKNOWN` when an allowed input gets there. Nothing of the project runs for the text of numbers,
booleans, `None`, texts, functions, classes and dicts of constants, and for lists, tuples, dicts, dataclasses and named tuples only what the values in them have.


## Go

**Works:** integers of every size with their real overflow, `float64`, booleans, `error` as a result, structs, arrays, slices with `append`,
`for` and `range` loops, `switch`, several results (also passed on, as in `add(two(n))`), `len` of strings, constants from C, methods with a value receiver, generic functions and methods, panics such as an index out of range or a
division by zero, and `math/bits` except for `Div` and `Rem` of 64 bits. A contract can also name a method that a struct has from an embedded one. Its input is then
the outer struct. What is new in the language up to Go 1.27 is supported, such as the promoted fields in `Account{ID: 1}`, or refused.
holdsup needs Go 1.24 or newer. If `go.mod` asks for a newer Go than the installed one, Go gets that by itself, and holdsup reads and runs the code with the same one.
Go before 1.27 can skip an array of a generic type if only its length counts, as in `len(rows[i])`, and doesn't notice a bad index there. That is `UNKNOWN` with such a Go.

- **Any string as an input:** `holdsup.Texts{Max: 20}` is every string of up to 20 bytes. As in Go, a length counts bytes: `"é"` has the length 2 and `"😀"` has 4. Broken characters are among them, such as `"\xff"` or half an `é`, because
  Go strings can have them. If yours can't, say so in `Requires`, with `utf8.ValidString(s)`. `holdsup.Texts{Max: 20, Min: 1, First: ' ', Last: '~'}` only has the characters from the first to the last one. Both have to be ASCII,
  because any other character is several bytes. Every report says which: "a text of 0 to 20 bytes of any kind, also broken characters (one above U+007F counts as 2 to 4)". It also works for the fields of a struct and the items of a slice.
- **Texts:** `strconv.Itoa`, `strconv.FormatInt` and `FormatUint` with base 10 or 16, `FormatBool`, and `fmt.Sprintf` with a constant format of `%d`, `%x`, `%s`, `%v`, `%t`, `%c` and `%%`, also with
  a width and one of the flags `-`, `0` and `+`, as in `%02d` and `%-8s`, for whole numbers of up to 16 digits, strings and booleans. `fmt.Sprint`, `+`, `+=`, `==`, `<`, `switch`, `len`, `s[i]`, `s[i:j]`,
  `range`, and conversions from and to `[]byte` and `[]rune`, also with `append(bs, s...)`. `min` and `max`. From `strings`: `HasPrefix`, `HasSuffix`, `TrimPrefix`, `TrimSuffix`, `TrimSpace`, `Contains`, `Index`, `Cut`, `Fields`, `Repeat`, `Join`,
  and with a second text that is written out in place, `LastIndex`, `IndexByte`, `ContainsRune`, `IndexRune`, `ContainsAny`, `IndexAny`, `Count`, `Split`, `ReplaceAll`, `Trim`, `TrimLeft` and `TrimRight`, the last three and `...Any` with ASCII there.
  `strconv.Atoi`, and `ParseInt` and `ParseUint` with base 10, but not `ParseInt` for 1 bit. `utf8.RuneCountInString`, `ValidString`, `DecodeRuneInString`, `DecodeLastRuneInString`, `RuneStart`, `RuneLen` and `ValidRune`, and `unicode.IsSpace`. Maps of constants with a string as the key.
  Only for ASCII: `strings.ToUpper`, `ToLower` and `EqualFold`, and `unicode.IsLetter`, `IsDigit`, `IsNumber`, `IsUpper`, `IsLower`, `ToUpper` and `ToLower`. What happens to other letters depends on the version of Unicode.
  If an allowed input gets there with one, the result is `UNKNOWN`. `Last: '\x7f'` in the range says that there is none. A `strings.Builder` in a variable of the function, with its own methods as statements and
  `fmt.Fprintf(&b, ...)`. The same works in rules. If a text can get longer than 128 bytes, or a list of parts longer than 64, the result is `BOUNDED`.
- **Functions as values:** a function literal, or a function of the project by its name, in a variable, a parameter of a helper, a result, or a list, struct or map, as in `f := half; if big { f = double }` or
  `var rules = map[string]func(int) int{...}`. Calling one that is `nil` counts as a panic. A literal can read the variables around it, but not change them. If one is more than called where it stands or
  through a variable that never gets another function, the variables that it reads can't change either, and it can't call another function value from around it.
- **Lists, structs and maps of constants**, such as a package-level `var rates = map[string]int{"eu": 5}`, if nothing in the program changes them, takes their address or
  gives their slices or maps a second name. Calling a method with a value receiver on an item, as in `tiers[i].Rate()`, is fine. A map can be read with `m[k]`, `v, ok := m[k]` and `len`, and can have up to 256 entries.
- **`cmp` and `slices`:** holdsup reads Go's own source of them, so what works is what it could also read in your code: `slices.Contains`, `Index`, `Equal`, `Compare`, `Max`,
  `Min`, `IsSorted`, `ContainsFunc`, `IndexFunc`, `BinarySearch` (for lists of a few items), `cmp.Compare`, `cmp.Less` and `cmp.Or`, for numbers, and `slices.Clone`. Others that write into a slice, such as `slices.SortFunc`, don't.

**Doesn't yet:** pointers, other maps, channels, goroutines, `defer`, interfaces other than `error`, methods and functions of libraries as values, contracts for a function that takes or gives one, recursion, `float32`, `uintptr`,
labels, `cap`, a type declared inside a generic function as a type argument, functions in a file with `import "C"`, and the rest of `strings`, `strconv` and `fmt`, such as `strings.Map`, `strconv.Quote`, `strconv.ParseFloat`, `%q`, and all that writes a type with methods.
Floats aren't written into texts, also not with `%.2f`: work in whole cents, as in `fmt.Sprintf("%d.%02d", cents/100, cents%100)`. A `switch` with more than about 900 cases is refused. A map or list works for more.

Strings are bytes, as in Go: `len("é")` is 2, and cutting one in half gives what Go gives. `range`, `[]rune(s)` and a width in `%5s` go by characters, and each byte that belongs to none counts as one, as U+FFFD.
`string(r)` of a number that is no character gives U+FFFD too.

`holdsup.Whole(0, 50)` never gives -0. `holdsup.Float(0, 50)` does.

On arm64, ppc64le, riscv64, loong64 and s390x, and with `GOAMD64=v3`, Go can round `x*y + z` and `x/8 + z` once instead of twice. For these builds, a product or quotient of floats is `UNKNOWN`
unless a conversion stands around it, as in `float64(x*y) + z`. `1/x` and `x/3` need none: Go only makes a product of `x / y` if `y` is always the same power of two, which it can also find out after
it has put a function into its caller. For all other builds, the result lists as an assumption that Go doesn't do this.

Shifting a signed number right by 2^63 or more is `UNKNOWN`, because the compiler of Go 1.27.4 can get it wrong if it knows the count.

A `make` that asks for more than 16 MB or 1,048,576 items is `UNKNOWN`, because there may be no room for it, and a type with values of more than 512 KB is not supported. **Not seen:** holdsup doesn't add up
all that a function asks for, so a proof assumes that there is enough memory for many smaller slices.

Go leaves open whether an index out of range comes before or after a function call in the same statement. That matters if the call may never end and the contract allows the
panic. Then the result is `UNKNOWN`, and it helps to give the call's result a name first.

A slice that the function changes can't have a second name. Reading its items, `len`, copying it with `append(ys, xs...)` or `copy`, passing it to a function that
returns no slice, and returning it are fine, also for a part such as `xs[1:]`. So are `xs = xs[:0]`, `xs = append(xs[:i], xs[i+1:]...)`, a loop over a part of it that doesn't change it, and
`rows = append(rows, row)` if nothing changes that `row` afterwards: because it is a new one in each round, or gets `nil` or a new slice in the next statement. The same goes for
`prev = cur` with a new `cur` in each round, if nothing uses `cur` after that. A slice that another function returns counts as new if that function made it itself and returns no second one, so `xs = append(digits(n), 1)` and `xs = evens(xs)` work.
`prev, cur = cur, prev` works for two slices that the function made itself. To change a parameter, start with `xs = slices.Clone(xs)`, outside of any `if` or loop.
`append(xs[:i], y)` can write over items before the rest of the statement reads them. So the rest can't name `xs`, or call a function literal that reads a slice. `xs == nil` is only known for a slice that has items. For an empty one, use `len`.

An error in a package-level variable, such as `ErrNotFound`, counts as fixed if no code that is read assigns to it. That includes the package's test files, assembly
and `go:linkname`. If other packages could change it, by assigning to it or with `go:linkname`, the result lists that as an assumption.

A proof file can't declare what would change the meaning of the package's own code: a name such as `max`, or a method for one of its types. A test file can, and `go test`
then runs something else than your program does. Functions that use such a name are `UNKNOWN`, and the reason names the file.

What is proven holds for one way to build the code. Each result lists it as an assumption, such as `the code is built for linux/amd64, with the tags a,b`. If a package that the function uses
has files of any kind or `#cgo` lines that depend on them, that also names tags that are not set, as in `without the tag prod`, and cgo, `-race`, `GOAMD64` and the like, `GOEXPERIMENT` and the version of Go: a release with `CGO_ENABLED=0` can have other code. To check
another build, set the same variables for `holdsup check`. For code from other modules, the result names their versions or replacements, or the copy in `vendor/`.

A module is checked with its own `go.mod`. Another module that uses it can build it with other versions, and then the proof says nothing about that. With `holdsuptest`, a module below the test's own
fails if the test's module builds it with other versions.

Constants from C are read with the headers as they are now. Go itself keeps what it once made of them, and doesn't notice a change in a header outside of the package's folder. If a test was built with
an old one, it fails, and `go clean -cache` helps. **Not seen:** a header of the system that has changed, for a module that Go has downloaded.

A file next to a proof file, or anywhere under the folder that `holdsuptest.Check` gets, must have a name that ends with `holdsup_test.go` if it has contracts. Any other
name is an error. Go itself never looks at files whose names start with `.` or `_`, and neither does holdsup.

`holdsup check` builds the code as `go build` does, with your `GOFLAGS` and `go.work`. Flags in `GOFLAGS` that it doesn't know, `-overlay`, and most of `-gcflags` are an error.
With `holdsuptest`, the test passes on what Go wrote into it: tags, `-race`, `-msan`, `-asan`, `GOARCH` and the like. Then holdsup lets Go build the test once more, without running it, and
compares the build IDs. If they differ, the test was built from other code or with other settings than those holdsup reads, and it fails. That includes a test from `go test -c` that is
older than the code, or has no code next to it. It takes less than a second if Go still has the parts in its cache. `go test` has to be given packages, not files. Put `-modfile` and
`-coverpkg` into `GOFLAGS`.

The environment and the folder are those from the start of the test, whatever `TestMain` or the `init` of a package changes. If an `init` has changed the folder before holdsup could look, the test fails. **Not seen:**
outside of Linux, an `init` in a package that needs `syscall`, but not `os`, and changes the environment.

An ID only covers what is in the test program. A test can also check packages that it doesn't import. For those, it looks at the flags and the folder of the `go test` that started it, refuses
`-overlay`, `-modfile` and `-toolexec`, and uses the `go.work` above that folder. **Not seen:** these four for such packages, on Windows or in a program made by `go test -c` that is started by itself, and a program for
`-toolexec` that changes the code but gives the same version as Go's own tools.

A test only counts if Go runs it and waits for it. holdsup can't see these from inside:

- A test file with the build tag `holdsup`, copied from a proof file. `go test` then says `no test files`, or runs only the others. `holdsup check` names such a file if it is
  next to a proof file or in a folder above
- `go holdsuptest.Check(t, …)`: the test can end before the check does
- A helper that calls `Check`, but that no `Test…` function calls, and a call in a benchmark or in a fuzz test without a seed, which `go test` doesn't run by itself

To be sure, look for the names of the rules in `go test -v`, or run `holdsup check` in CI.

`holdsuptest.Check(t, "./...")` fails if there are contracts behind a link that leads out of the module, because it does not check those: name the folder of the link in a call of its own before that one, in the same test, and the others in theirs. It checks all packages below, also in a folder such as `build/`, which holdsup leaves out elsewhere, and in modules of their own, which `go test ./...` leaves
out. Folders that Go never looks into are left out: `testdata`, `vendor`, and names that start with `.` or `_`. `...` has to follow a `/` or stand alone,
because `./sub...` also means `subway` in Go.

## Rust

[Kani](https://github.com/model-checking/kani) does the proof. holdsup adds the contracts, confirms each failing input on your code as Cargo normally builds it, and
checks that Kani saw the same code as that build. Both have to consist of the same crates with the same features, and your version of Rust has to read every
function that the proof gets to in the same way as the newer one that Kani comes with. For each condition in your code, the real program also runs with an
input that Kani picks for it, so that a line that Kani misreads shows up.

A proof counts for one build. `holdsup check` is for what `cargo build` makes, with your profile, flags and variables, and `holdsup::check` for the running
tests: holdsup gives their Cargo command to Cargo once more, without compiling anything, and reads how each crate was built. If Cargo doesn't confirm that
it built this program, the answer is an error. The code is also compared with a release build. Your own packages and their build scripts are compiled again for each check.
If a file was replaced by one with an older date, or a link now leads to another one, or a macro reads a file that changed, Cargo goes on with the old build, and
that is an error too. `touch` the file then.

If the tests or another part of your workspace give a crate other features, everything that uses it is compiled with that crate too, and compared. It counts if the proof
gets to a function that differs, or to one that uses a name that now stands for something else. Other constants, `const fn` and types always count, because
nothing shows who used them. A `use` with `*` that is another one there counts as well.

The two versions of Rust are compared step by step: the same calculations and calls, in the same order, with the same operands, and the same branches. These
things can't be compared that way: what `println!` and `format!` do with their text, code with `#[macro_use] extern crate std`, whether something still has to be
dropped, and the lines that a contract consists of. For them, only what they call counts. What `#[derive]` makes for `Debug`, `Eq` and `PartialOrd` is not compared at all.

**Works:** whole numbers of every size, with overflow as a failure, `f32` and `f64` with `+`, `-`, `*` and `/`, `Option`, `Result`, structs, enums, traits, closures, iterators,
`Vec` and slices, in the library of a crate. Also `VecDeque`, `BinaryHeap`, `format!`, parsing numbers and UTF-8, for short inputs. A crate in
edition 2015 needs the line `#[cfg(feature = "holdsup")] extern crate holdsup;`.

**Usually too much for Kani in 60 seconds, so `UNKNOWN`:** the `sort` of the standard library, `HashMap` and `BTreeMap`.

**Refused, because Kani 0.68 skips it or gets it wrong:** `%`, `sqrt`, `powi`, `sin` and the like on floats, `<`, `<=`, `>` and `>=` between two `bool`s, threads, files, the clock,
inline assembly, `catch_unwind`, C's `abort` and `memcmp` if your code calls them itself, taking items without a size, such as `()`, out of a `Vec` with `into_iter` (`iter` works), and a struct of your own whose last field is a `dyn Trait`. `Box<dyn Trait>`, `Rc<dyn Trait>` and `&dyn Trait` work. Also any function of the standard library that asks whether calculations are checked for overflow, because Kani always answers no. `pow` does that
in newer versions, so holdsup has its own for whole numbers.

**Refused, because the code could tell Kani from the real run:** `cfg(kani)` in any form, in crates from elsewhere only if the proof can get to what differs, code that differs in a release build other than through
`debug_assert!` or when the whole workspace is built, a dependency that is another one for Kani, addresses in memory, any `union`, the program's arguments,
printing a type with its own `Display`, `#[global_allocator]`, `global_asm!`, a function for the linker with a name that the platform uses too, such as
`floor`, the order, the hash or the text of a `TypeId`, and an `impl` in a proof file, other than what `#[derive]` makes for a type from there. For addresses, holdsup follows every function that Kani gets to: all count as looking at an address, unless a short list says
that the result doesn't depend on it. The other things are on lists of what is refused, and we can't prove that those are complete. A macro or build script
that looks for holdsup itself is not noticed.

**Refused, because holdsup can't compare it:** options for the compiler that it doesn't know, such as `-Cllvm-args`, code that reads a variable with a name
like a secret (`TOKEN`, `KEY` and so on) while it is compiled, `asinh` and `acosh`, `{:?}` and `escape_debug` for text, `is_alphabetic`, `to_uppercase` and the like if your Rust knows another version of Unicode than Kani's 17 (Rust 1.100 does, and the functions with `ascii` in their names work), a function that is other code in a release build
of your tests, and a macro of your own around `contract!`. Also a crate of your workspace with a build script or macros, if another part of the workspace asks for
more of its features. A nightly Cargo that leaves the metadata out of libraries, and a `target` for another platform, are errors. `holdsup::check` reads Cargo's own notes about
how it built the tests, because nothing that Cargo promises has the `RUSTFLAGS`. This works with Cargo 1.93 and 1.100, which keep them in different places. A Cargo with other
notes is refused and named, and `holdsup check` still works then.

**Assumed, and named with each proof:** every `static` and `thread_local!` still has its first value when the function is called, every request for memory
succeeds, a `Vec` that is an input has no spare capacity, and the standard library does the same in your version of Rust and in Kani's. Also, if you have
them: build scripts and macros don't use the variables that look like secrets, and make the same code wherever Cargo puts its results, a program around the compiler, such as `sccache`, only calls it, `println!` can write its
text, `unsafe` functions of the standard library are called as their documentation says, crates from elsewhere do the same with the features that other parts of your
workspace ask for, and a `.cargo/config.toml` in the folder of a member doesn't change the build. In a unit test, the proof is about the crate without `cfg(test)`.

## C and C++

[CBMC](https://github.com/diffblue/cbmc) does the proof. holdsup adds the contracts, confirms each failing input on your compiled code, and checks
the proof against it. Overflow of signed numbers, bad memory access and division by zero count as failures.

CBMC reads some code differently from compilers, without a word. So holdsup lists what the code of a contract is made of, with clang's own view
of it, and lets through only what is on a list of kinds of statements, operators, conversions, types, spellings and library functions.
Everything on the list was compared with gcc and clang, nearly all by random programs and the rest by programs written by hand. Anything else is
`UNKNOWN`, with its line. That is why C also needs clang, even if you use gcc.

**Works in C:** integers of all sizes, `float` and `double`, pointers, arrays, structs, enums, function pointers, strings, loops, recursion, `goto`,
`malloc`, and a `union` of whole numbers, through its members.

**Works in C++:** the same without `union`, and classes, methods, references, `constexpr`, `enum class` and namespaces. That is C++ that looks much like C.

**From the C library:** `malloc`, `calloc`, `realloc`, `free`, `memcpy`, `memmove`, `memset`, `memcmp`, `strlen`, `strcmp`, `strncmp`, `strcpy`,
`strncpy`, `strcat`, in C also `strchr` and `strrchr` (if you name a standard before C23), `abs`, `labs`, `llabs`, `exit`, `abort` and `assert`.
From `math.h`: `fabs`, `floor`, `ceil`, `trunc`, `round`, `rint`, `nearbyint`, `copysign`, `fmin` and `fmax`, also with an `f` at the end,
`isnan` and `isinf`. `isfinite` and `signbit` are refused. `x - x == 0` says the same as `isfinite(x)`.

**Refused in C, among others:**

- bit-fields, `long double`, `_Complex`, `__int128`, `volatile`, `restrict`, arrays with a length that is only known while the code runs
- attributes and pragmas that change what code means, such as `packed` or `aligned`, and inline assembly, also in the system's headers
- pointers as numbers, and a pointer to one type as one to another type, other than to look at the single bytes of whole numbers
- a pointer into an array that is part of a struct or of another array, as in `sum(s.items, 3)` or `strlen(p.name)`. `s.items[i]` works. CBMC doesn't
  notice when such a pointer goes on into what comes next. For `&s.x`, only if the code also counts through a list of that type with a pointer
- arithmetic with an enum (convert it with `(int)` first), and enum variables that hold a value without a name
- code whose result depends on which side of an operator, or which argument, comes first
- numbers and texts in unusual spellings, such as `100'000`, `0x1p3`, `'ab'`, `"\123"` and `u8"a"`
- the rest of `math.h`, functions whose source is missing, and functions of your own with a name from the C library
- `[0 ... 3] = 1` in a list of values, `p = (struct pair){p.b, p.a}`, and `sizeof` or `__typeof__` of a condition or of `? :`
- `static` or a calculation in the size of a parameter, as in `int f(int a[static 3])` or `int f(int n, int a[n + 1])`
- in a contract itself, an index that is not a number for an array that a pointer leads to, as in `order->items[i]`. Do that in a function of your own
- `memcpy`, `memmove` and `memset` with a length that is no multiple of the size of the items, if it is only known while the code runs
- `malloc`, `calloc` and `realloc` with more than about 2^51 bytes, as in `malloc((size_t)(have - used))` if that can be negative. CBMC would always
  say NULL, but compilers may leave out memory that nobody uses, and then the call counts as successful. Also these three in the contract itself
- a cast that adds or removes a `const` in the middle of a type, such as `(const int **)&p`, and `memcpy` or `memset` over a struct with a `const` member
- a `union` with a struct that has gaps or items of different sizes, and `const` or `pure` as an attribute of a function that allocates memory
- `18446744073709551615` without a `u` at the end: gcc and clang give it different types
- one past the end of an array that is part of something, such as `&m[0][3]` for a row of 3 or `&s.a[2]`. For a whole variable, `&xs[n]` works
- a file that is another program when a compiler reads it alone, or with `-O2`, `-Os` or another `-std`, or when an option such as `-mavx2` or
  `-ffast-math` defines something that an `#if` in it asks for. Write the option that you use into the proof file, as in `// holdsup: -std=gnu23`
  or `// holdsup: -D__AVX2__=1`. holdsup doesn't read your build files
- a file that asks for `CONTRACT` in an `#if`, and code that uses a name, or the first value of a variable, that only the proof file has. A function that
  the proof file defines instead of the real one is fine, and is named as an assumption

**Also refused in C++:** templates, inheritance, exceptions, `auto`, `new`, lambdas, your own destructors and copy constructors, the containers
of the standard library, a `? :` in a contract whose last side would be converted, such as `ok ? 0.5 : 0`, arithmetic with an enum of the type
`unsigned` or `long`, `sizeof` of an enum with a type of its own, `&grid[i][j]` where `grid` is a parameter, and variables outside of functions
whose first value depends on other variables. `S s = {1, 2}` where `S` has methods, because CBMC crashes: set the members one by one. `decltype`
with more than a name or a member, a reference to a value without a variable, such as `const int &r = x + 1`, and `==` between objects of two
classes, if no standard is named. `(ok ? a : list[i]) += 1` and other places where `? :` chooses what to change or to refer to, if there is
more than names on its sides: use `if`. Values, as in `x = ok ? a : f(x)`, are fine. A name that is declared again further down, in a namespace closer to the code that uses it: CBMC would take
that one, and compilers take the one that they have already seen.

**Assumed, and listed with each proof:** arrays, structs, heap memory and variables whose address is used are not read before they are set, and
the compiler has no options that change arithmetic or types, such as `-ffast-math` or `-funsigned-char`. No array at the end of a struct is used
for more items than it says, as before C99, which gcc and clang allow without `-fstrict-flex-arrays`: that counts as a failure. The standards for
which the code was compared are gnu11, gnu17 and gnu23, or gnu++17, gnu++20 and gnu++23. An older compiler may have another name for the last
one, such as gnu2x, or not know it, and then the assumption says so. No other code has changed the global and `static` variables that the code
uses, which are named. If the code compares pointers to `char`, that no two of them lead to texts such as `"abc"`. If an `#if` asks for `NDEBUG` or another name that
nothing defines, that it stays undefined. If a contract returns early, or has a rule inside an `if`, that this is on purpose.

C code also runs a second time, built with clang's MemorySanitizer, which notices memory that is read before it was written. On Debian and Ubuntu
that is a package of its own, such as `libclang-rt-18-dev` for clang 18, and elsewhere `compiler-rt`. Without it, each proof says so, and `holdsup doctor` too.
There is no such run for C++.

A pointer whose memory is gone, by `free`, `realloc` or the end of a block or function, can't be compared with anything, not even with `NULL`:
new memory can have the same address. The same is true for a pointer just past the end of one variable and the start of another one. Both are
`UNKNOWN`. `free(p); p = NULL;` is fine, and so are lists and `p != end`.

A contract can't use a macro that has the name of a function, variable or type of the program, or of a word of the language such as `return`,
because other files can mean something else by it. For a function `fee` with a macro `fee(n)`, write `(fee)(n)` to check the function. Also, no macro may
change what a header of the system says that is included after it.

A pointer that moves by a number without a sign above `LONG_MAX`, such as `p + (size_t)-1`, counts as a failure, even if it ends inside of the
array again. The prover can't always tell such an offset from a cast: `(long)n` with such an `n` is `UNKNOWN` in a function that also uses `n` to
move a pointer.

## Java

JBMC does the proof, in the same way. holdsup reads the bytecode of everything that a contract can reach, and accepts only instructions and methods of the
library for which JBMC's answers were compared with the JVM's. What JBMC works out too late or wrongly, such as `count + next()`, `x >> 33` or `return a / b`
in a `try`, is first written in simpler steps that mean the same. For every call that depends on the class of the object, holdsup works out which
method Java runs and which one JBMC takes, and they have to be the same. Then it asks JBMC for an input for both sides of every branch, and runs your
code with each of them. JBMC and the JVM have to get to the same places, or nothing is claimed.

**Works:** whole numbers, `char`, `boolean`, `double`, `float` and arrays of them, also with `clone()` and `Arrays.copyOf`; classes, records, interfaces and
generics, also `Comparable`, `Comparator` and what is in `java.util.function`, if a class of yours implements it; enums; exceptions, also your own, with a
message such as `"bad " + x` if `x` is a number; loops, recursion and every form of `switch`. From the library: `max`, `min`, `abs`, `signum`, `round`, `floorDiv`,
`floorMod`, `addExact`, `subtractExact`, `negateExact`, `incrementExact`, `decrementExact`, `toIntExact`, and `multiplyExact` for `int` (all from `Math`);
`isNaN` and `isInfinite` of `Double`; and the methods of `Integer` and `Long` about comparing and bits.

**Refused, because JBMC skips it or gets it wrong:**

- other strings, lambdas, boxed values, arrays of objects and of arrays, `synchronized`, `volatile`
- `%` on doubles
- static initialisers that do more than set their own fields to numbers, to arrays of them, or to new objects with a simple constructor. A table such as
  `int[][] GRID = {{1, 2}, {3, 4}}` or a lambda is fine there, and only code that reads it is refused
- a `try` in which only `xs.length` can fail
- classes in which JBMC would take another method than Java, or a field with the same name in two classes above. The message says what to rename
- `finalize`, and exceptions with their own `fillInStackTrace`
- code that uses a class of which there are two that differ. From a test, holdsup looks for them in the class path of the tests. On the command line, it looks in all
  source sets of your build, also in Kotlin, Groovy and Scala, and in jars that aren't made by it. Which of the two runs depends on the order of a class path
- a class in a jar with other constants or methods for each version of Java, if your sources use it and holdsup has to compile them
- two rules with one name in a contract, also in the two halves of an `if`. Say it in one rule: `ensures("...", x < 0 ? r == -1 : r == 0)`
- a project in a folder with a `:` in its name, or with a `;` on Windows, because Java separates paths with it
- on the command line: code for Lombok, Manifold or AspectJ, and jars with an annotation processor. They change the code while your build compiles it, and holdsup
  compiles without them. From a test it works, because there the compiled classes are what is proven

holdsup doesn't read your build files. If the code uses another module or a jar, name it at the top of the proof file, seen from its folder, as in
`// holdsup: -sourcepath ../../../../core/src/main/java` or `// holdsup: -cp ../lib/money.jar`. Without that it is an error, never a pass.

**From a test**, `Contracts.check` hands over the Java and the class path that your tests run with. Then a proof is about the class files in there, whatever compiler or
tool made them. Only what isn't in there is compiled from source. What an agent changes while the program runs, as for test coverage, is not checked.

**On the command line**, holdsup doesn't know your build. It compiles your code with `--release 17`, without its `module-info.java`, and runs it with the `java` from
`JAVA_HOME`, or else from `PATH`. The proof says that it assumes that your build doesn't change the code, and has no other class with the same name.

In both cases the proof names the version of Java, because a jar can have other classes for each one.

A proof that reads a static field assumes that no other code changed it, or an object or array in it, and says so.

If a contract can end before one of its rules, as with an early `return`, the proof of that rule says so and gives an example.

## Languages that can only be tested

holdsup runs your function on edge cases and random inputs, and makes a failing input smaller. It is a quick way to find mistakes, but it
proves nothing, and holdsup says `TESTED`. The gate treats any edit to such a proof file as a changed contract, because it can't
read the rules. If a rule takes its limit from another file, the gate only shows a `REVIEW` line when the project changes, so
[write limits as numbers](CI.md#what-it-cant-see).

Each call may take 5 seconds, or longer with `--timeout`. If one takes longer, the answer is `UNKNOWN`.

Two rules of one contract can't have the same name. In PHP, Lua, C#, Kotlin, Dart and Scala the first of them would vanish, so holdsup looks for
the names in the text of the proof file. It doesn't notice names that are put together while the file runs, or that a loop adds.

If an input can't be made, for example because a function of yours in a range fails, the answer is `ERROR`. Haskell only makes an input when the
code uses it, so there such a failure counts as one of the code.

The code runs with few environment variables, so secrets stay out of it. If your code reads one, such as `SHOP_REGION`, it runs as
if that one wasn't set.

## Operating systems

Version f8876e2, on GitHub's machines (Ubuntu 24.04, macOS 15, Windows Server 2025) and in containers on our own Linux. **both**: the
language's test suites passed there, and so did its library in a project's own tests. **suites**: only the suites passed, and the list below says why.

| Language | Linux x64 | Linux arm64 | macOS, Apple silicon | Windows x64 |
|---|---|---|---|---|
| TypeScript, JavaScript, C#, Elixir, Julia, Perl, PHP, Ruby, Scala, Zig | both | both | both | both |
| Haskell, Kotlin, Lua | both | both | both | suites |
| Swift | both | both | suites | both |
| Python | both | both | suites | suites |
| R | both | both | suites | suites |
| Dart | both | suites | suites | suites |
| OCaml | both | suites | suites | suites |
| Java | both | both | both | suites |
| Go | both | open | open | open |
| Rust | both, open on Ubuntu | open | open | open, and there it can only test. Kani has no version for Windows, so holdsup runs the real code and says `TESTED`, or `BROKEN` with an input. Proofs work in WSL |
| C, C++ | both, C open on Ubuntu | C++ both, C open | not available. Running the code needs an option of the GNU linker (`--wrap`) that Apple's doesn't have. Use a Linux container | not available. Running the code needs `fork` and the sanitizers of a Unix system. Use WSL |

Macs with Intel: no results for this version yet. What is open:

- **Go:** everything in the suites that needs Go 1.27 fails if Go downloads that version by itself. The rest of the suites passed on every system. The library's test didn't finish.
- **Java on Windows:** the suites passed, but not the example with its code in `src/main/java`, or a jar file with a `+` in its path.
- **Rust:** its suites passed on Linux x64, but several of the other tests fail on every one of GitHub's machines.
- **C on Ubuntu 24.04**, which has GCC 13: six rules or files of the suites give another answer than with our newer GCC, on x64 and on arm64.
- **OCaml on arm64:** with a path of more than 80 characters, holdsup says that contracts belong in files called `*_proof.ml`, although they are.
- **C#, Haskell, Kotlin and Scala:** a project in a folder with a `;` in its name on Windows, or with a `:` elsewhere, can't be checked, and holdsup says so. .NET, GHC and
  Java separate paths with it, so your own programs don't run there either.
- **Python on macOS:** three tests with whole projects fail, too.
- **The libraries of Dart, Kotlin, Lua, Python and R, and those of Java and OCaml on Windows and Swift on macOS:** as far as we know, only our tests were wrong there.

- **Alpine and other systems with musl:** Z3's own builds need glibc. Install the system's package (`apk add z3`) and set `HOLDSUP_Z3=/usr/bin/z3`. The suites of Python, Lua, PHP, Ruby and Perl and the first ones of TypeScript were run on Alpine: Z3 is older
  there, and one rule in TypeScript and one in Python came out `UNKNOWN` instead of `PROVEN`.
  Kani has no version for musl.
- **JBMC, for Java:** on macOS it comes from Homebrew (`brew install cbmc`), on Windows with CBMC's installer.
- **Windows on ARM:** Z3 and cvc5 have builds for it and the release makes a package, but nobody has tried it, and GitHub's machines don't test it in `ci.yml`.
- Contract ids and `holdsup.lock` are the same on every system. A lock from Linux passes the gate on Windows, also if Git changed the line ends.
- The memory limit for the code under test works in another way on each system: [the protocol](../protocol/PROTOCOL.md) says how.
