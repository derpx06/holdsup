# Changes

The format is [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions follow [Semantic Versioning](https://semver.org).

A new version can turn a `PROVEN` into an `UNKNOWN`, when holdsup turns out to have been too sure. That is a fix, and it is listed here.

## 0.1.0 - 2026-12-29

The first version: contracts in files of their own, for 23 languages. Eight of them can be proven. `check`, `explain`, `strength`, `lock`, `gate`, `replay`, `init`,
`doctor` and `mcp`, a library for the usual test tools of each language, and a skill for AI agents.

### Added

- `holdsup review`, also as a tool over MCP: what each contract allows and what the code then returns, so that a person can see a rule that says the
  wrong thing. Python, TypeScript, JavaScript and Go.

### Changed since the code was first published

- Go programs import `github.com/derpx06/holdsup/frontends/go`, so that `go get` works. In proof files, replace `import "holdsup"`.
- The packages on PyPI and npm check every language, not only their own.
- `holdsup init` writes the test file that runs the contracts, once the project has the library.
- A test that holdsup writes for a broken rule in TypeScript or JavaScript is now called `*.repro.mjs`, so that no test runner takes it up on its own.
- `holdsup doctor` lists the tools also when a proof file is misnamed, and no longer says that its own files are missing after an install from npm or PyPI.
- A Go contract declared by a helper outside the proof files is now reported. `holdsup check` passed it over without a word.
- The test file that `holdsup init` writes checks the whole project, not only `src`, and is one that Jest 29 can run in a package of modules.
- The folder that `tsconfig.json` names in `outDir` is left out, with a note, unless git has files of it.
- A Go contract declared in a package that uses C is reported too.

### Security

- In Ruby, Lua and Perl, a helper in one proof file's folder could stand in for one of the same name in another, so a broken contract passed.
  Each proof file now has a process of its own.
- A rule that changes the result now gives an error, not a wrong verdict for the next rule.
- The GitHub workflow no longer approves a weakened contract by itself when the environment `contract-changes` was never set up. Approval
  needs the repository variable `HOLDSUP_APPROVAL` set to `on`.
- The workflow gives the installed program to root, so that checked code can't swap the solver without asking to be root.
- `strength` called a rule STRONG that a function returning 0, or one of its inputs, would pass. It now plants those bugs too, and also
  changes `//` and `%`.
- `holdsup gate` let a rule that calls code get weaker without approval, such as `f(n) == 1` becoming `f(n) >= 1`. The same happened with a function from
  another file that a rule uses, such as `is_ok` in `is_ok(f(n))`. Both need approval now.
- `holdsup.lock` has a new format for this (`"holdsup_lock": 2`). Older locks can still be read. With one, `gate` asks for approval once where a
  rule can't be read, also if nothing changed, and where a rule that calls other functions, or one of these, changes, also if only the function under test
  was refactored. Other rules where nothing changed don't ask. After `holdsup lock` and that approval, it is as before. An older holdsup can't read a new lock, and says so.
- `holdsup gate` let a rule that can't be read get weaker when the change was in a method of a class in another file, such as `c.cap()` in Python. The
  methods of the classes that the proof loads are compared now, where a rule can reach them.
- Python: in a package with a module of the same name as one of Python's own, such as `shop/bisect.py`, code that uses `bisect` is `UNKNOWN`: a test
  takes Python's, and a program that starts in that folder takes the file.
- `holdsup gate` let a rule about a value from the code get weaker without approval, such as `RATES[kind] <= 20` becoming `<= 100` in Python, TypeScript, JavaScript and
  Go: with the value of today, both were true. That needs approval now. So does a rule about the only texts that a function returns today, such as
  `result in ("ok", "error")` becoming `result != "x"`. With an older lock, `gate` asks once for each rule that is written in another way.
- C and C++: an index past either end of an array was `PROVEN` to be fine in `table[i](x)`, in the rows of a table and in members of a struct. Each index into an array of known length is checked at both ends now.
- C and C++: `malloc`, `calloc` and `realloc` with a size that the prover has no room for are `UNKNOWN`, and don't count as "always NULL".
- C: NULL with a length of 0 for `memcmp`, `strncmp`, `strncpy` and the like is reported.
- C and C++: casts such as `(const int **)&p`, and `memcpy` or `memset` over a struct with a `const` member, are refused.
- C++: members that are references or `mutable` count when the order of evaluation is checked.
- C: refused now are `const` or `pure` functions that make memory, unions with a struct that has gaps, and decimal numbers without `u` that are too large for a `long`.
- C: pointers to pointers to functions that take functions are checked when they are compared.
- C and C++: `holdsup gate` didn't notice that a contract got weaker through a macro such as `#define return return 1 ||`, a rule in an included file, a method, a header
  with `spec` in its name, or a function that returns `unsigned` now. It compares each contract with the approved files after the preprocessor now, and such a change
  needs approval. Before, a limit in another file only got a `REVIEW` line.
- In the other languages, `holdsup gate` left out files that look like tests or texts, such as `fee_spec.rb`, although a limit came from there. It only does that now if
  no other code names them. It also shows a new kind of result, such as `UInt`, and a common function that comes from another file now.
- `holdsup gate` let a change through that edits `holdsup.lock` by hand. The next change could then weaken the contract itself. Each entry has to be as it was approved,
  or as the contracts make it now.
- `gate` and `check` show letters that nobody can see, or that turn the text around, as numbers. Before, `"\u202eba"` in a rule could look like `"ab"`.
- Rules about texts, such as `result.startsWith("-")`, are now translated in another way. With an older lock, `gate` can't always tell that such a rule is
  the same as before, and then asks for approval once, although nothing changed.
- TypeScript and JavaScript: if a file of the project replaces an error such as `RangeError`, a proof that uses it is now `UNKNOWN`, as with any other
  built-in. Before, it was `PROVEN` and only assumed that nobody does this. The same with `String.prototype[Symbol.replace]` for a proof that uses `replace`,
  and with a method of a value whose type is `any`, or is wrong because of a cast.
- TypeScript and JavaScript: `[...t]` of a tuple where a tuple is wanted, as in `({ ...p, pos: [...p.pos] })`, stopped the whole run with exit code 3. It is read
  now. If the reader ever runs out of stack again, only the contracts that need that function are lost.
- C and C++: a pointer that moves by a number above `LONG_MAX`, such as `p + (size_t)-1` or `p[n]`, was `PROVEN` if it ended inside of the array again.
  That is undefined behaviour, and now it counts as a failure. Proofs of code that also casts such a number can become `UNKNOWN`.
- C and C++: comparing a pointer whose memory is gone was `PROVEN` to be false, such as `q == p` after `q = realloc(p, n)`, or the address of a local variable
  of a call that is over. New memory can have the same address. That is `UNKNOWN` now, and so is `a + 2 == b` for the end of one array and the start of another.
- C and C++: if a macro has the name of the function under test, or of something else that a contract uses, the contract was about the macro, and other
  files can get the function. That is `UNKNOWN` now, and so is a contract that uses a word such as `return` that a macro changes.
- C and C++: an overflow of `-` in a contract itself, such as `ENSURES("ok", low - r != 5)`, was ignored. It counts as a failure of the contract now.
- C: if the second run of the real code, with clang's MemorySanitizer, doesn't work, each proof and `holdsup doctor` say so, with the package to install.
- Rust: a function from a library that is also used by a macro could be `PROVEN`, although the whole workspace builds that library with other features
  and so with other code. That is `UNKNOWN` now, or found.
- `holdsup gate` asks for approval if a range, a condition or a rule about errors no longer takes its value from the code, or starts to, even if both say the
  same today. It also asks if a function in another file that a rule calls is written anew and takes values from the code.
- `holdsup/node` stops with an error in Vitest, Jest and Mocha. There, a broken rule didn't fail the tests.
- Go library: a folder behind a link that leads out of the module is fine if an earlier `holdsuptest.Check` of the same test program checked it. Links of a build tool's cache back to the project are no longer named as not checked.
- Go: `holdsup gate` asks for approval if a rule, or a function that it calls, is written anew and takes a number from a type of the code, such as `len(Table{})`.
- Ruby and Perl: `holdsup gate` shows a line if a changed file can give a method or a sign of a rule another meaning while it runs, for example with `define_method`,
  `attr_reader`, `Struct`, `method_missing`, `*{"main::abs"} = ...` or `use overload`.
- Python, with pytest-xdist: a broken rule that only the end of a fixture checked didn't fail the tests.
- `holdsup gate` asks for approval if a rule now compares the result with the checked function itself instead of a copy of its own.
- `holdsup gate` stops a change that gives the lock an older or unknown version, or makes it a link.
- C and C++: `holdsup gate` notices changes in functions that write to a variable of a rule, in `true` and `false` constants, in `#pragma pack`, and in which
  function of the same name is checked.
- Ruby and Perl: `holdsup gate` shows new meanings through `alias`, `define_method`, `*CORE::GLOBAL::`, `use overload` and `use subs`.
- Names and paths with line breaks can't imitate lines of holdsup or GitHub commands any more.
- TypeScript, Python: a true rule that asks whether the result is the same object as an input could be `BROKEN`, and is `UNKNOWN` now.
- Rust: taking items without a size, such as `()`, out of a very long `Vec` could give a wrong `PROVEN`, and is refused now. Proofs name the build scripts and
  macros that they rely on. `cdylib` and `staticlib` crates, edition 2015, workspaces with `default-members`, lists of `Box<dyn Trait>`, and
  `#[derive(Clone, Copy)]` in proof files work now.
- Python library: paths in `check_contracts`, `check` and `ContractTests` count from the project of the test file now, wherever the tests are started. With several
  projects in a repository, the contracts of another one could be checked instead. A path that counted from elsewhere has to be changed.
- Python library: with a pytest plugin that runs failed tests again, a result of `check` that nobody had accepted could be forgotten.
- A link out of the project with contracts behind it is also named if there are more than 5000 other files, behind a second link, in a folder called `deps` or
  `vendor`, and if it leads to a folder around the project.
- Python library: a comparison of verdicts within another one in the same `assert` no longer accepts broken rules, and an engine that doesn't say which files it
  read is an error.
- TypeScript library: a `package.json` that starts with a byte order mark, or can't be read, no longer makes paths count from the package above.
- Go library: contracts behind a link out of the module were left out without a word, and are an error now.
- TypeScript library: paths in `check` and `results` from `holdsup/testing` count from the package of the file that calls them, as in `checkContracts`.
- TypeScript library: `process.exit()` in a test or a hook with Node's test runner or Jest, and the option `--test-rerun-failures` of Node, could hide a broken rule.
- Python: with two modules of one name in a project, a proof could be about another file than the one that the program loads. Such an import is refused now, or
  named in the assumptions.
- Python: `holdsup check` now notices, as the library does, if an installed package replaces a built-in or a part of `math` while Python starts.
- TypeScript: with `"target": "es5"`, tsc makes a loop over a text go through its UTF-16 units, so an emoji counts as two. A proof said one. Such a loop is
  `UNKNOWN` now, unless `downlevelIteration` is set.
- Go: before Go 1.22, all rounds of a loop share one variable. holdsup always took the loops of today, so a proof about a function literal that keeps such a
  variable could be wrong in a module with an older version. Such code is `UNKNOWN` now, with a hint.
- Java: if a class works out a static field from one of its parent, such as `static int twice = rate * 2`, a proof could have the wrong value of `twice` after a change of
  `rate`. Code that uses such a class is `UNKNOWN` now.
- Python: a rule about `max` or `min` could be `PROVEN` although it is wrong for a list of one item that has no order: `max([None])` is `None`, and holdsup took it
  for an error.
- All languages: before random inputs, holdsup now tries the ones at the edge: a list with one item of each kind, what is absent and what is there, both ends of each
  range. Comparing the real code on these would have shown the mistake with `max`.

### Added

- Rules about any text up to a length, and not only about texts from a list, in Python, TypeScript, JavaScript and Go. Each language counts as it does
  itself: characters in Python, UTF-16 units in JavaScript, and bytes in Go, also broken ones.

### Fixed

- `holdsup gate` no longer asks for approval when a function that a rule calls is only written another way: a docstring, type hints or brackets in Python, or a left-out `;` in TypeScript and JavaScript.
- Python: a package with its own `logging.py`, or another name of Python's own, was an error where a file of it imports Python's `logging`.
- `holdsup strength` planted mistakes in what stands for `trim`, `upper` and the like, and reported them as holes in the contract.
- `holdsup gate` asked for approval after a new comment in a proof file that has a rule it can't read, in Python, TypeScript and JavaScript.
- Rust: a derived `==` was called other code with some newer versions of Rust, so nothing about it could be proven.
- Go on Windows: in a folder with a `[` in its name, old copies of holdsup's own program were never removed.
- TypeScript: `s.charAt()` without a number, behind a cast, crashed the check.
- Go: code with `fmt.Sprintf("%+v", n)` of a whole number was `UNKNOWN`, because holdsup expected a plus sign that Go doesn't write.
- The setting in the README that makes `vitest --watch` check contracts again after a change didn't work on Windows. Use the new one there.
- `holdsup compare` counted a function that a frontend had translated wrongly as one that can't be read. It is an error now.
